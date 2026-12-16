# Changelog

## [0.2.2](https://github.com/n1rocket/look-at-the-hand/releases/tag/v0.2.2) · 2026-12-16

- Support local MSIX testing on Windows x64 and a separate build for Microsoft Store submission. Packaged apps use a Windows startup task and installation-specific update guidance.
- Include the Visual C++ runtime in both Windows downloads. Add installation checks for the test package and separate signing steps for the app, uninstaller and Setup.
- Test all three platforms on GitHub-hosted runners for pull requests and version tags. Keep test packages and certificates out of downloads.
- Add manual workflows for SignPath and Apple Developer ID, a privacy statement and Store listings in six languages.

## [0.2.1](https://github.com/n1rocket/look-at-the-hand/releases/tag/v0.2.1) · 2026-12-16

- **Look the Hand** is now **Look at the Hand**. The panel, tray, shortcuts, launchers and installers use the new name. The command is now `look-at-the-hand`.
- Preferences and custom shortcuts carry over. Linux packages declare the old package as replaced. Windows Setup updates the Start menu shortcut when upgrading in place.
- Update checks and documentation now point to [n1rocket/look-at-the-hand](https://github.com/n1rocket/look-at-the-hand). Earlier releases retain their original files.

## [0.2.0](https://github.com/n1rocket/look-at-the-hand/releases/tag/v0.2.0) · 2026-12-14

- Install with the Windows setup wizard, macOS package or disk image, or a Linux DEB, RPM or Arch package. Portable archives remain available.
- Use the panel and tray in six languages. Select a light, dark or system theme.
- Change global shortcuts and switch individual effects on or off. Reduced motion keeps the highlights still.
- Choose whether to launch at login and start in the tray. Starting a second copy brings back the panel.
- Check for updates on demand from About. Existing pointer preferences carry over.

## [0.1.1](https://github.com/n1rocket/look-at-the-hand/releases/tag/v0.1.1) · 2026-12-14

- The new app icon shares the pointer's glove and stays legible at tray sizes.
- The Linux window now identifies itself with the same ID as the desktop launcher.
- The default branch is now `master`. Desktop builds check the generated icons against the source artwork.

## [0.1.0](https://github.com/n1rocket/look-at-the-hand/releases/tag/v0.1.0) · 2026-12-14

First desktop release for Linux x86-64, Windows x64 and macOS on Intel and Apple silicon.

- Follow the mouse with a click-through cartoon glove. Choose a stick color, size and highlight area.
- Show a ripple for left clicks and violet brackets for right clicks.
- Draw attention with six quick taps at a fixed point, even when tracking is paused.
- Toggle, point and hide with global shortcuts. Reopen the panel, control the hand or quit from the tray.
- Preview all three effects and save preferences locally.

The panel is in Spanish. Linux supports X11 and KDE Plasma 6 Wayland, with preview-only support on other Wayland desktops. Windows is unsigned. The universal Mac bundle is ad hoc signed and has no Apple notarization.
