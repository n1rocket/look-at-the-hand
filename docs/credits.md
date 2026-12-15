# Credits and notices

The original glove, stick, icon, effect artwork, source code and documentation are copyright 2026 Armando Bueno and licensed under [MIT](../LICENSE). The chart in the demonstration uses sample data.

- [Slint](https://slint.dev/) provides the control panel and tray. Desktop distributions use the [Slint Royalty-free Desktop, Mobile, and Web Applications License 2.0](../assets/Slint-LICENSE.md). The **About** screen includes the AboutSlint widget.
- [Inter](https://rsms.me/inter/) is bundled as a variable font. See the [Inter copyright and license file](../assets/Inter-LICENSE.txt).
- [resvg](https://github.com/linebender/resvg) and tiny-skia render the transparent glove and effects. [global-hotkey](https://github.com/tauri-apps/global-hotkey) handles shortcuts on X11, Windows and macOS.

The locked dependency graph is in [Cargo.lock](https://github.com/n1rocket/look-at-the-hand/blob/master/Cargo.lock). Release packages include `THIRD-PARTY.txt` with dependency metadata and notices generated from the crates used by the build. Each dependency keeps its own license.
