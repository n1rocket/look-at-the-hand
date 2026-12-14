#!/usr/bin/env bash
# Install for the current user without root or an autostart entry.
set -euo pipefail
cd "$(dirname "$0")/.."
binary="${1:-target/release/look-the-hand}"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
dest="$HOME/.local/bin/look-the-hand"
icon="$data/icons/hicolor/scalable/apps/look-the-hand.svg"
entry="$data/applications/io.lookthehand.desktop"
if [[ ! -s "$binary" ]]; then
    echo 'Build with cargo build --release --locked or pass the binary path.' >&2
    exit 1
fi
install -Dm755 "$binary" "$dest"
install -Dm644 assets/icon.svg "$icon"
touch "$data/icons/hicolor"
for notice in LICENSE assets/Inter-LICENSE.txt assets/Slint-LICENSE.md; do
    install -Dm644 "$notice" "$data/look-the-hand/$(basename "$notice")"
done
if [[ -f THIRD-PARTY.txt ]]; then
    install -Dm644 THIRD-PARTY.txt "$data/look-the-hand/THIRD-PARTY.txt"
fi
mkdir -p "$(dirname "$entry")"
cat > "$entry" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Look the Hand
Comment=Point with a giant glove during presentations
Comment[es]=Señala con una mano gigante durante una presentación
Exec="$dest"
Icon=look-the-hand
Terminal=false
Categories=Utility;Accessibility;
StartupWMClass=io.lookthehand
DESKTOP
chmod 644 "$entry"
printf 'Installed %s\n' "$dest"
