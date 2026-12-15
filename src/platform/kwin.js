// KWin supplies logical coordinates on the output under the cursor.
// Rust substitutes the unique session-bus address and the kind of script.
function notify(kind, callback) {
    const p = workspace.cursorPos;
    const screen = workspace.screenAt(p) || workspace.activeScreen;
    const rect = screen.geometry;
    const data = JSON.stringify([kind, screen.name, Math.round(p.x - rect.x),
        Math.round(p.y - rect.y), Math.round(rect.width), Math.round(rect.height)]);
    callDBus("@BUS@", "/LookTheHand", "io.lookthehand.Input", "Notify", data, callback);
}

if (@TRACK@) {
    // At most one outstanding call, even with a high-polling-rate mouse.
    let pending = false;
    let dirty = false;
    function move() {
        if (pending) {
            dirty = true;
            return;
        }
        pending = true;
        dirty = false;
        notify("move", function () {
            pending = false;
            if (dirty) move();
        });
    }
    workspace.cursorPosChanged.connect(move);
    move();
} else {
    // KGlobalAccel persists assignments by action ID. A changed chord needs its own ID.
    const bindings = @KEYS@;
    ["toggle", "point", "hide"].forEach((name, i) => {
        const [chord, label] = bindings[i];
        const suffix = chord === ["Ctrl+Alt+H", "Ctrl+Alt+J", "Ctrl+Alt+K"][i]
            ? "" : "-" + chord.replace(/\+/g, "-");
        registerShortcut("LookTheHand-" + name + suffix, "Look at the Hand · " + label, chord,
            function () { notify(name, function () {}); });
    });
    notify("ready", function () {});
}
