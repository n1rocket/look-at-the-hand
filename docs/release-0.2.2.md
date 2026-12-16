**Look at the Hand 0.2.2** makes the Windows installer and portable ZIP self-contained. Both include the Visual C++ runtime, so you can use the glove without installing a separate runtime or a test certificate.

Open the app and press **Ctrl + Alt + H** to show the glove. Click to highlight a point or press **Ctrl + Alt + J** for six quick taps. **Ctrl + Alt + K** hides the glove. On macOS, use Control and Option.

This release includes a [privacy statement](https://github.com/n1rocket/look-at-the-hand/blob/v0.2.2/PRIVACY.md). The app works offline. It checks for updates only when you ask.

### Install or update

Quit the previous copy first. Use the same installation method and open the new app once. If you have an older Mac copy, remove **Look the Hand.app** before installing **Look at the Hand.app**. See the [upgrade guide](https://github.com/n1rocket/look-at-the-hand/blob/v0.2.2/docs/install.md#upgrading-from-look-the-hand) and check your download against [`SHA256SUMS`](https://github.com/n1rocket/look-at-the-hand/releases/download/v0.2.2/SHA256SUMS).

| Platform | Recommended download | Install |
| --- | --- | --- |
| Windows x64 | [Setup EXE](https://github.com/n1rocket/look-at-the-hand/releases/download/v0.2.2/look-at-the-hand-windows-setup-x86_64.exe) | Open the wizard and follow the steps. Includes a Start menu shortcut and uninstaller. |
| macOS · Apple silicon and Intel | [Installer PKG](https://github.com/n1rocket/look-at-the-hand/releases/download/v0.2.2/look-at-the-hand-macos-universal.pkg) or [Disk image DMG](https://github.com/n1rocket/look-at-the-hand/releases/download/v0.2.2/look-at-the-hand-macos-universal.dmg) | Run Installer or drag the app from the disk image to Applications. |
| Ubuntu 24.04+ and compatible Debian systems | [DEB](https://github.com/n1rocket/look-at-the-hand/releases/download/v0.2.2/look-at-the-hand-linux-amd64.deb) | Open with the software installer. |
| Fedora and compatible RPM systems | [RPM](https://github.com/n1rocket/look-at-the-hand/releases/download/v0.2.2/look-at-the-hand-linux-x86_64.rpm) | Open with the software installer. |
| Arch Linux and CachyOS | [pacman package](https://github.com/n1rocket/look-at-the-hand/releases/download/v0.2.2/look-at-the-hand-0.2.2-1-x86_64.pkg.tar.zst) | Use the local package installer or `sudo pacman -U ./look-at-the-hand-0.2.2-1-x86_64.pkg.tar.zst`. |

For portable use, download the [Linux archive](https://github.com/n1rocket/look-at-the-hand/releases/download/v0.2.2/look-at-the-hand-linux-x86_64.tar.gz), [Windows ZIP](https://github.com/n1rocket/look-at-the-hand/releases/download/v0.2.2/look-at-the-hand-windows-x86_64.zip) or [Mac ZIP](https://github.com/n1rocket/look-at-the-hand/releases/download/v0.2.2/look-at-the-hand-macos-universal.zip). Linux builds require x86-64 and glibc 2.39 or later.

**Compatibility** · The overlay works on X11 and KDE Plasma 6 Wayland. Other Wayland desktops have the panel preview only. The Windows downloads, Mac installer and disk image are unsigned. The universal Mac app is ad hoc signed and has no Apple notarization. Some systems may block installation.

[User guide](https://github.com/n1rocket/look-at-the-hand/blob/v0.2.2/docs/guide.md) · [Changelog](https://github.com/n1rocket/look-at-the-hand/blob/v0.2.2/CHANGELOG.md)
