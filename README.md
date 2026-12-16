<p align="center">
  <img src="assets/icon.svg" width="86" alt="">
</p>
<h1 align="center">Look at the Hand</h1>
<p align="center"><strong>A cartoon glove for your next screen share.</strong><br>
Point at a chart, distinguish left and right clicks, or give one spot six quick taps.</p>

<p align="center">
  <a href="https://github.com/n1rocket/look-at-the-hand/releases/tag/v0.2.1"><img src="docs/badges/version.svg" alt="Latest release · 0.2.1"></a>
  <a href="LICENSE"><img src="docs/badges/license.svg" alt="MIT license"></a>
  <a href="https://github.com/n1rocket/look-at-the-hand/actions/workflows/desktop.yml"><img src="docs/badges/platforms.svg" alt="Look at the Hand builds for Linux, Windows and macOS"></a>
  <a href="https://github.com/n1rocket/look-at-the-hand/blob/master/Cargo.toml"><img src="docs/badges/rust.svg" alt="Rust 2024 edition"></a>
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#keyboard-shortcuts">Shortcuts</a> ·
  <a href="docs/guide.md">User guide</a> ·
  <a href="PRIVACY.md">Privacy</a> ·
  <a href="docs/signing.md">Code signing policy</a> ·
  <a href="https://github.com/n1rocket/look-at-the-hand/blob/master/CHANGELOG.md">Changelog</a> ·
  <a href="https://github.com/n1rocket/look-at-the-hand/blob/master/CONTRIBUTING.md">Contribute</a>
</p>

![Live screen recording of the glove highlighting weekly sign-ups with rings, purple brackets and a tapping animation](docs/demo.gif)

Look at the Hand draws a glove above your desktop. The dot next to its fingertip marks the real cursor. Click, select text and drag as usual. The glove flips at screen edges to keep the stick in view.

For example, point to the yellow column and press **Ctrl + Alt + J**. The glove stays on that column for six quick taps while you move your mouse elsewhere. The taps are visual. They never click the slide or advance the presentation.

## Install

**Upgrading from Look the Hand?** Quit the old copy from the tray and follow the [upgrade guide](docs/install.md#upgrading-from-look-the-hand). Your preferences and shortcuts carry over.

Choose a download below and verify it against [`SHA256SUMS`](https://github.com/n1rocket/look-at-the-hand/releases/download/v0.2.1/SHA256SUMS). The [installation guide](docs/install.md) covers prerequisites, command-line options and removal.

| Platform | Recommended download | Install |
| --- | --- | --- |
| Windows x64 | [Setup EXE](https://github.com/n1rocket/look-at-the-hand/releases/download/v0.2.1/look-at-the-hand-windows-setup-x86_64.exe) | Open the wizard and follow the steps. Includes a Start menu shortcut and uninstaller. |
| macOS · Apple silicon and Intel | [Installer PKG](https://github.com/n1rocket/look-at-the-hand/releases/download/v0.2.1/look-at-the-hand-macos-universal.pkg) or [Disk image DMG](https://github.com/n1rocket/look-at-the-hand/releases/download/v0.2.1/look-at-the-hand-macos-universal.dmg) | Run Installer or drag the app from the disk image to Applications. |
| Ubuntu 24.04+ and compatible Debian systems | [DEB](https://github.com/n1rocket/look-at-the-hand/releases/download/v0.2.1/look-at-the-hand-linux-amd64.deb) | Open with the software installer. |
| Fedora and compatible RPM systems | [RPM](https://github.com/n1rocket/look-at-the-hand/releases/download/v0.2.1/look-at-the-hand-linux-x86_64.rpm) | Open with the software installer. |
| Arch Linux and CachyOS | [pacman package](https://github.com/n1rocket/look-at-the-hand/releases/download/v0.2.1/look-at-the-hand-0.2.1-1-x86_64.pkg.tar.zst) | Use the local package installer or `sudo pacman -U ./look-at-the-hand-0.2.1-1-x86_64.pkg.tar.zst`. |

For portable use, download the [Linux archive](https://github.com/n1rocket/look-at-the-hand/releases/download/v0.2.1/look-at-the-hand-linux-x86_64.tar.gz), [Windows ZIP](https://github.com/n1rocket/look-at-the-hand/releases/download/v0.2.1/look-at-the-hand-windows-x86_64.zip) or [Mac ZIP](https://github.com/n1rocket/look-at-the-hand/releases/download/v0.2.1/look-at-the-hand-macos-universal.zip). Linux builds require x86-64 and glibc 2.39 or later.

**Before downloading** · The Windows downloads and Mac installer are unsigned. The Mac app has an ad hoc signature and no Apple notarization. Some systems may block these downloads. You can also [build from source](#build-from-source).

**Testing on Windows** · A separate [MSIX preview](docs/windows-store.md) is available from the Desktop workflow for isolated testing. It uses a temporary test certificate. The 0.2.1 release above remains unchanged. See the [code signing policy](docs/signing.md) for publisher verification.

**Linux support** · The desktop overlay supports X11 and KDE Plasma 6 on Wayland. Click animations on KDE require a KWin session with scripted effects and mouse button notifications. Other Wayland desktops, including GNOME Wayland, currently have the panel preview only. A StatusNotifier host is required for the Linux tray.

## Keyboard shortcuts

The app starts paused. Try the three play buttons below the yellow preview, then switch to your presentation and use a shortcut. These are the defaults. To change one, open **Settings → Shortcuts**, pick the action, choose the modifiers and a letter, then save.

| Action | Linux and Windows | macOS |
| --- | --- | --- |
| Toggle tracking | <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>H</kbd> | <kbd>Control</kbd> + <kbd>Option</kbd> + <kbd>H</kbd> |
| Tap the current spot, even while paused | <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>J</kbd> | <kbd>Control</kbd> + <kbd>Option</kbd> + <kbd>J</kbd> |
| Hide the glove and cancel the effect | <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>K</kbd> | <kbd>Control</kbd> + <kbd>Option</kbd> + <kbd>K</kbd> |

### Three ways to point

| Left click | Right click | Attention shortcut |
| :---: | :---: | :---: |
| [![Expanding rings](docs/left-click.png)](docs/left-click.png) | [![Purple corner brackets](docs/right-click.png)](docs/right-click.png) | [![Yellow impact star](docs/attention.png)](docs/attention.png) |
| Three ripples in the stick color | A violet frame closes around the target | Six quick taps in 1.35 seconds |

Ordinary clicks animate only while the glove is active. Move away to cancel a ripple or frame. **Attention** stays pinned until it finishes, then restores your earlier mode. Press the shortcut again to move the target.

### Panel and tray

<p align="center">
  <img src="docs/panel.png" width="31%" alt="Control panel with a glove preview">
  <img src="docs/settings.png" width="31%" alt="Dark settings screen with switches for effects, motion and startup">
  <img src="docs/shortcuts.png" width="31%" alt="Shortcut editor with modifier combinations and letter keys">
</p>

- Pick a color, size and effect area. Turn each effect on or off independently. **Reduce motion** replaces the moving effects with static highlights.
- Choose **System**, **Light** or **Dark** and a language. The panel and tray support English, Español, Français, Deutsch, Italiano and Português. Other system languages fall back to English.
- **Launch at login** and **Start in the tray** are separate opt-in settings. Open the app again to bring the existing panel back. With no tray host, closing the panel quits the app.
- Use **About → Check for updates** for a manual version check. It uses GitHub CLI when available or asks the public GitHub API. For restricted releases, sign in through GitHub CLI or choose **Open Releases** and use your browser.

For a video call, share the entire display. A single-window capture may leave out the separate overlay. The app does not record your screen, store pointer history or send analytics.

## Build from source

Use current stable Rust and the [native prerequisites](docs/install.md#build-prerequisites).

```sh
git clone https://github.com/n1rocket/look-at-the-hand.git
cd look-at-the-hand
cargo run --release --locked
```

Pass `-- --active` to Cargo to start with the glove visible. See the [contributor guide](https://github.com/n1rocket/look-at-the-hand/blob/master/CONTRIBUTING.md) for tests, code layout, packaging and the release process.

## License

The original code, documentation and artwork are available under the [MIT License](LICENSE). Slint and the bundled Inter typeface have [separate license terms](docs/credits.md).
