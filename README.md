<p align="center">
  <img src="assets/icon.svg" width="86" alt="">
</p>
<h1 align="center">Look the Hand</h1>
<p align="center"><strong>A cartoon glove for your next screen share.</strong><br>
Point at a chart, distinguish left and right clicks, or give one spot six quick taps.</p>

<p align="center">
  <a href="https://github.com/n1rocket/look-the-hand/releases/tag/v0.1.0"><img src="docs/badges/version.svg" alt="Release 0.1.0"></a>
  <a href="LICENSE"><img src="docs/badges/license.svg" alt="MIT license"></a>
  <a href="https://github.com/n1rocket/look-the-hand/actions/workflows/desktop.yml"><img src="docs/badges/platforms.svg" alt="Linux, Windows and macOS builds"></a>
  <a href="Cargo.toml"><img src="docs/badges/rust.svg" alt="Rust 2024 edition"></a>
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#keyboard-shortcuts">Shortcuts</a> ·
  <a href="docs/guide.md">User guide</a> ·
  <a href="CHANGELOG.md">Changelog</a> ·
  <a href="CONTRIBUTING.md">Contribute</a>
</p>

![Live screen recording of the glove highlighting weekly sign-ups with rings, purple brackets and a tapping animation](docs/demo.gif)

Look the Hand draws a glove above your desktop. The dot next to its fingertip marks the real cursor. Click, select text and drag as usual. The glove flips at screen edges to keep the stick in view.

For example, point to the yellow column and press **Ctrl + Alt + J**. The glove stays on that column for six quick taps while you move your mouse elsewhere. The taps are visual. They never click the slide or advance the presentation.

## Install

Download the archive for your system from [**Releases**](https://github.com/n1rocket/look-the-hand/releases/latest). Each release includes a SHA-256 checksum file. See [installation and removal](docs/install.md) for verification commands, prerequisites and uninstall steps.

| Platform | Download | Install |
| --- | --- | --- |
| Linux x86-64 | [tar.gz](https://github.com/n1rocket/look-the-hand/releases/download/v0.1.0/look-the-hand-linux-x86_64.tar.gz) | Extract the archive, open the `look-the-hand` folder and run `bash scripts/install-linux.sh`. |
| Windows x64 | [ZIP](https://github.com/n1rocket/look-the-hand/releases/download/v0.1.0/look-the-hand-windows-x86_64.zip) | Extract all files and open `look-the-hand.exe`. The optional PowerShell installer adds a Start menu shortcut. |
| macOS, Apple silicon and Intel | [Universal ZIP](https://github.com/n1rocket/look-the-hand/releases/download/v0.1.0/look-the-hand-macos-universal.zip) | Unzip and drag **Look the Hand.app** into Applications. |

**Before downloading** · The Windows executable is unsigned. The Mac app is ad hoc signed and has no Apple notarization. Some systems may block these downloads. You can also [build from source](#build-from-source).

**Linux support** · The desktop overlay supports X11 and KDE Plasma 6 on Wayland. Click animations on KDE require a KWin session with scripted effects and mouse button notifications. Other Wayland desktops, including GNOME Wayland, currently have the panel preview only. A StatusNotifier host is required for the Linux tray.

## Keyboard shortcuts

The app starts paused. Try the three play buttons below the yellow preview, then switch to your presentation and use a shortcut. The interface in 0.1.0 is in Spanish.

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

<img src="docs/panel.png" width="420" alt="Spanish settings panel with three effect previews, color swatches, size and spotlight area">

Choose red, green or blue, one of three sizes and either a precise point or a wider area. The panel saves those choices locally. With a tray host, closing the panel keeps the app running. Choose **Mostrar panel** to reopen it or **Salir** to quit. Without a tray host, closing the panel quits.

For a video call, share the entire display. A single-window capture may leave out the separate overlay. The app does not record your screen, store pointer history or send analytics.

## Build from source

Use current stable Rust and the [native prerequisites](docs/install.md#build-prerequisites).

```sh
git clone https://github.com/n1rocket/look-the-hand.git
cd look-the-hand
cargo run --release --locked
```

Pass `-- --active` to Cargo to start with the glove visible. See the [contributor guide](CONTRIBUTING.md) for tests, code layout, packaging and the release process.

## License

The original code, documentation and artwork are available under the [MIT License](LICENSE). Slint and the bundled Inter typeface have [separate license terms](docs/credits.md).
