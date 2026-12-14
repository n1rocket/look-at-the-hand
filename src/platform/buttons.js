// KWin exposes mouseChanged to scripted effects only. Effects lack callDBus.
// Keep each press latched as a loaded (empty) effect until Rust consumes it.
// No grabs, keyboard events or changes to the focused window are needed.
effects.mouseChanged.connect(function (pos, oldPos, buttons, previous) {
    const pressed = buttons & ~previous;
    if ((pressed & 1) && !effects.isEffectLoaded("@LEFT@")) effects.loadEffect("@LEFT@");
    if ((pressed & 2) && !effects.isEffectLoaded("@RIGHT@")) effects.loadEffect("@RIGHT@");
});
