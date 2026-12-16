#!/usr/bin/env bash
# The shortcut tests must always run in their own X server.
set -euo pipefail
if [[ ${LOOK_HAND_TEST_BUS:-} != "1" ]]; then
    exec dbus-run-session -- env LOOK_HAND_TEST_BUS=1 bash "$0" "$@"
fi
export LC_ALL=C
unset WAYLAND_DISPLAY
export XDG_SESSION_TYPE=x11
binary="${1:-target/release/look-at-the-hand}"
workdir=$(mktemp -d)
export XDG_CONFIG_HOME="$workdir/config"
export XDG_RUNTIME_DIR="$workdir/runtime"
mkdir -m 700 "$XDG_RUNTIME_DIR"
cleanup() {
    for pid in "${app:-}" "${host:-}" "${comp:-}" "${server:-}"; do
        if [[ -n "$pid" ]]; then kill "$pid" 2>/dev/null || true; fi
    done
    rm -rf "$workdir"
}
trap cleanup EXIT
Xvfb -displayfd 3 -screen 0 1280x900x24 -nolisten tcp 3>"$workdir/display" &
server=$!
for _ in {1..100}; do
    if [[ -s "$workdir/display" ]]; then break; fi
    sleep .05
done
[[ -s "$workdir/display" ]]
export DISPLAY=":$(cat "$workdir/display")"
xcompmgr -n &
comp=$!
tray() { /usr/bin/python3 tests/tray-host.py "$1" "$workdir/item"; }
/usr/bin/python3 tests/tray-host.py serve "$workdir/item" &
host=$!
for _ in {1..100}; do
    [[ -e "$workdir/item.ready" ]] && break
    sleep .05
done
[[ -e "$workdir/item.ready" ]]
"$binary" &
app=$!

overlay() { xwininfo -name "Look at the Hand Overlay"; }
expect_state() {
    for _ in {1..60}; do
        if overlay 2>/dev/null | grep -q "Map State: $1"; then return; fi
        sleep .05
    done
    echo "Overlay did not reach state $1." >&2
    exit 1
}
left_edge() { overlay | awk '/Absolute upper-left X/{print $4}'; }

expect_state IsUnMapped
for _ in {1..100}; do
    [[ -s "$workdir/item" ]] && break
    sleep .05
done
[[ -s "$workdir/item" ]]
xdotool mousemove 129 354 key ctrl+alt+h
expect_state IsViewable
# The start button must still receive a click through the target mark.
xdotool click 1
expect_state IsUnMapped
xdotool mousemove 620 310 key ctrl+alt+j
expect_state IsViewable
x=$(left_edge)
xdotool mousemove 1010 690
sleep .2
[[ $(left_edge) == "$x" ]]
expect_state IsUnMapped
xdotool key ctrl+alt+h
expect_state IsViewable
[[ $(left_edge) != "$x" ]]
xdotool key ctrl+alt+j key ctrl+alt+k
expect_state IsUnMapped
# Closing only the panel leaves a working tray, even with no visible windows.
panel=$(xdotool search --onlyvisible --name '^Look at the Hand$' | head -1)
xprop -id "$panel" WM_CLASS | grep -q '"io.lookthehand"'
/usr/bin/python3 tests/tray-host.py close "$panel"
sleep .35
if xdotool search --onlyvisible --name '^Look at the Hand$'; then exit 1; fi
tray "Enable hand"
expect_state IsViewable
xdotool mousemove 660 415
sleep .15
pixels() { xwd -silent -name "Look at the Hand Overlay" | sha256sum | cut -d' ' -f1; }
rest=$(pixels)
xdotool click 1
left=$(pixels)
xdotool click 3
right=$(pixels)
[[ $rest != "$left" && $rest != "$right" && $left != "$right" ]]
tray "Disable hand"
expect_state IsUnMapped
tray open
sleep .4
xdotool search --onlyvisible --name '^Look at the Hand$'
# A second launch reopens the existing panel, even with no visible windows.
panel=$(xdotool search --onlyvisible --name '^Look at the Hand$' | head -1)
/usr/bin/python3 tests/tray-host.py close "$panel"
sleep .35
timeout 4 "$binary"
sleep .6
xdotool search --onlyvisible --name '^Look at the Hand$'
click() { xdotool mousemove "$1" "$2" click 1; sleep .17; }
# Use the live UI to change the toggle to Ctrl+Shift+A and turn off attention.
click 72 606
click 482 160
click 498 390
click 498 426
click 498 510
test -s "$XDG_CONFIG_HOME/autostart/io.lookthehand.desktop"
grep -Fxq 'Name=Look at the Hand' "$XDG_CONFIG_HOME/autostart/io.lookthehand.desktop"
grep -Fxq 'Icon=look-at-the-hand' "$XDG_CONFIG_HOME/autostart/io.lookthehand.desktop"
click 498 510
test ! -e "$XDG_CONFIG_HOME/autostart/io.lookthehand.desktop"
click 498 550
click 132 215
click 120 163
click 264 163
click 56 236
click 139 580
xdotool key ctrl+shift+a
expect_state IsViewable
xdotool key ctrl+alt+k
expect_state IsUnMapped
xdotool key ctrl+alt+j
sleep .25
expect_state IsUnMapped
python3 - "$XDG_CONFIG_HOME/look-the-hand/settings.json" <<'PY'
import json,sys
settings = json.load(open(sys.argv[1]))
assert settings['theme'] == 2 and settings['start_hidden'] and settings['reduced_motion']
assert settings['effects'] == [True,True,False]
assert settings['bindings'][0] == {'modifiers':1, 'key':'A'}
PY
tray Quit
for _ in {1..60}; do
    if ! kill -0 "$app" 2>/dev/null; then break; fi
    sleep .05
done
! kill -0 "$app" 2>/dev/null || exit 1
wait "$app"
unset app
# The new bindings survive restart. A hidden start must keep the app reachable.
"$binary" &
app=$!
sleep .8
if xdotool search --onlyvisible --name '^Look at the Hand$'; then exit 1; fi
xdotool key ctrl+shift+a
expect_state IsViewable
xdotool key ctrl+alt+k
expect_state IsUnMapped
tray open
sleep .4
xdotool search --onlyvisible --name '^Look at the Hand$'
tray Quit
wait "$app"
unset app
echo "X11 OK. Shortcuts, click-through, effects, pinning, tray, preferences and restart."
