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
    function bind(name, label, key) {
        registerShortcut("LookTheHand-" + name, "Look the Hand · " + label, "Ctrl+Alt+" + key,
            function () { notify(name, function () {}); });
    }
    bind("toggle", "Activar o desactivar", "H");
    bind("point", "Señalar", "J");
    bind("hide", "Ocultar", "K");
    notify("ready", function () {});
}
