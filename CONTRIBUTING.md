# Contributing to Look at the Hand

Bug reports, platform testing, translations and code changes are welcome.

## Report a problem

[Open an issue](https://github.com/n1rocket/look-at-the-hand/issues/new/choose) with your app version, OS, desktop environment, display scale and steps to reproduce. On Linux include X11 or Wayland and the compositor version. State whether the panel preview, overlay and tray work independently. Crop screenshots to remove private information. For sensitive reports see [SECURITY.md](SECURITY.md).

## Make a change

1. Read the [build requirements](docs/install.md#build-prerequisites). Clone your fork or your checkout. Create a short-lived branch from `master`.
2. Keep the patch focused. Preserve click-through behavior and the immediate hide shortcut. Add a regression test when changing interaction or animation behavior.
3. Run the checks below. Update the guide and screenshots for visible changes.
4. Open a pull request against `master`. Describe the user-visible result, the platforms you exercised and any remaining gaps. Contributions are licensed under the [MIT License](LICENSE).

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
```

On Ubuntu, install `xvfb xcompmgr xdotool x11-utils x11-apps dbus-x11 python3-dbus python3-gi python3-xlib` and run `bash tests/smoke-x11.sh`. The test creates a separate display and session bus, verifies pointer pass-through, exercises both clicks, checks pinning and cancellation, and closes and reopens the panel using a test tray host.

For manual testing, try all four screen corners, a second monitor, dragging, a context menu, rapid repeated taps and quitting with the panel hidden. Verify the app beneath the glove keeps focus. Check both tracking and paused modes after using the attention shortcut.

## Source map

| Location | Responsibility |
| --- | --- |
| [ui/panel.slint](ui/panel.slint) | Panel, preview controls, credits and tray menu |
| [src/main.rs](src/main.rs) | Event loop, callbacks and native overlay lifecycle |
| [src/model.rs](src/model.rs) | Preferences, mode transitions, timing and screen edges |
| [src/art.rs](src/art.rs) | Glove rendering, rings, brackets and tap motion |
| [src/platform](src/platform) | X11, KWin, Wayland layer-shell, Win32 and AppKit backends |
| [assets](assets) | SVG artwork, platform icons, typeface and notices |

## Translations

English messages live in `ui/panel.slint` and use Slint’s `@tr` bindings. Update the UTF-8 PO catalogs under `translations/<language>/LC_MESSAGES/look-at-the-hand.po` and run `python3 tests/translations.py`. Keep each message on one line. The build embeds all catalogs. For a new locale, append its code to `LANGUAGES` in `src/model.rs` and its native name to the selector in the same order. Extend CLI help, the translation test, the desktop entry and Mac localizations. Existing settings store the language index.

## Icon artwork

The pointer and app icon share the glove in [hand.svg](assets/hand.svg). Edit the icon background, tilt and shorter stick in [icon.svg.in](assets/icon.svg.in). Run `cargo run --locked --release --example icons` from the repository root and commit the regenerated SVG, macOS PNG and Windows ICO together. Check the result at 16, 24 and 32 pixels on both light and dark backgrounds.

The [social preview](docs/social-preview.png) uses the same glove. Use it under Settings → General → Social preview.

## Releases for maintainers

Read the [code signing policy](docs/signing.md) and [MSIX packaging guide](docs/windows-store.md) before distributing builds. **Desktop** runs on GitHub-hosted runners. Pushes to `master` check Linux. Pull requests test all three platforms without uploading packages or trusting a test certificate. Version tags run all three jobs, including MSIX installation and removal. CI discards the test package and certificate before uploading any downloads. The manual **Prepare distribution** workflow keeps Store, SignPath and Apple outputs separate. See the [Store kit](store/README.md) for certification notes and localized listings.

1. Update the version in `Cargo.toml`, refresh `Cargo.lock` and the translation headers, update the release links, badge and [changelog](CHANGELOG.md), and add the versioned release notes under `docs/`. Check third-party notices when dependencies change.
2. Push an annotated version tag such as `v0.2.2` on the intended commit to start the [Desktop workflow](.github/workflows/desktop.yml). You can also test `master` before tagging with the `all` option. Check all three native jobs. Linux validates the catalogs, runs the isolated smoke test and compares all three native package payloads. Windows exercises NSIS, its uninstaller, the MSIX preview and a disposable Store identity. macOS verifies both architectures, the ad hoc signature, disk image and expanded installer payload. See [packaging prerequisites](docs/install.md#build-prerequisites).
3. Download the three desktop artifacts into an empty directory with `gh run download RUN_ID --pattern 'look-at-the-hand-*' --dir packages`. If using signed distributions, select the verified final outputs from the matching commit. Inspect the archives, run available target builds and generate `SHA256SUMS` from the archive basenames.
4. Confirm the tag still points to the tested commit. Publish the release from that tag with the nine packages and archives, checksum file, installation notes and signing status. Verify the downloads. The workflow itself only builds artifacts and has read-only repository access.
