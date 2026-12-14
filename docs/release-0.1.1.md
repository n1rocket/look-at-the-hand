The new icon uses the same glove as the pointer on your screen. The short red stick fits inside the yellow tile, and a heavier outline keeps the fingers visible at tray size.

- Linux, Windows and macOS now share the same artwork across the tray, launcher, window and About panel.
- Linux associates the running window with its launcher entry, including on KDE Wayland.
- The presentation pointer, click effects, saved settings and shortcuts are unchanged.

### Update from 0.1.0

Choose **Salir** in the tray before replacing the old version. Download the archive below and compare its SHA-256 digest with the matching line in **SHA256SUMS**.

| Platform | Installation |
| --- | --- |
| Linux x86-64 | Extract the archive and run `bash scripts/install-linux.sh` inside the extracted folder. |
| Windows x64 | Extract the ZIP and open `look-the-hand.exe`. Run `scripts/install-windows.ps1` to install or update the Start menu entry. |
| macOS universal | Unzip and replace **Look the Hand.app** in Applications. Supports Intel and Apple silicon. |

The Windows executable is unsigned. The Mac app is ad hoc signed and has no Apple notarization. Linux supports the global overlay on X11 and KDE Plasma 6 Wayland. Other Wayland desktops offer the panel preview only.

[Installation and removal](https://github.com/n1rocket/look-the-hand/blob/v0.1.1/docs/install.md) · [Keyboard shortcuts](https://github.com/n1rocket/look-the-hand/tree/v0.1.1#keyboard-shortcuts) · [Changes since 0.1.0](https://github.com/n1rocket/look-the-hand/compare/v0.1.0...v0.1.1)
