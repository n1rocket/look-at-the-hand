# Installation and removal

Choose the archive for your platform in [Releases](https://github.com/n1rocket/look-the-hand/releases). Download `SHA256SUMS` from the same release. Compare the digest for your archive before extracting it. Stop if it differs. A checksum detects damaged or mismatched downloads. It does not verify the publisher.

Quit an older copy from the tray with **Salir** before updating. These packages install for a single user and leave login settings unchanged.

## Linux

The Linux x86-64 archive is built on Ubuntu 24.04. Use a graphical session with Fontconfig, D-Bus and the usual X11 or Wayland client libraries. Older distributions may need a local build.

```sh
sha256sum --check --ignore-missing SHA256SUMS
tar -xzf look-the-hand-linux-x86_64.tar.gz
cd look-the-hand
bash scripts/install-linux.sh
```

Open **Look the Hand** in the application launcher or run `~/.local/bin/look-the-hand`. The installer copies the executable, launcher, icon and notices. To run without installing, use `./target/release/look-the-hand` in the extracted directory.

To remove the installed copy, quit the app and run the following commands. Preferences are preserved.

```sh
data="${XDG_DATA_HOME:-$HOME/.local/share}"
rm -f "$HOME/.local/bin/look-the-hand" "$data/applications/io.lookthehand.desktop"
rm -f "$data/icons/hicolor/scalable/apps/look-the-hand.svg"
rm -f "$data/look-the-hand/"{LICENSE,Inter-LICENSE.txt,Slint-LICENSE.md,THIRD-PARTY.txt}
rmdir "$data/look-the-hand" 2>/dev/null || true
```

## Windows

In PowerShell, compare the hash with the Windows line in `SHA256SUMS`.

```powershell
Get-FileHash .\look-the-hand-windows-x86_64.zip -Algorithm SHA256
Get-Content .\SHA256SUMS
```

Select **Extract All** and open `look-the-hand.exe` for portable use. To install for your account, open PowerShell in the extracted folder, review the script and run `.\scripts\install-windows.ps1`. This copies the program to `%LOCALAPPDATA%\Programs\Look the Hand` and creates a Start menu shortcut.

If Windows reports a missing `VCRUNTIME140.dll`, install the [Microsoft Visual C++ v14 Redistributable for x64](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist?view=msvc-170).

The program is unsigned. If local policy blocks the script, use the portable executable when permitted or build from source. To uninstall, delete the installed folder and the **Look the Hand** shortcut under `shell:Programs`. For the portable version, remove the extracted folder.

## macOS

Compare the following output with the macOS line in `SHA256SUMS`.

```sh
shasum -a 256 look-the-hand-macos-universal.zip
```

Unzip the archive in Finder and drag **Look the Hand.app** into **Applications** or **~/Applications**. The universal app includes both arm64 and x86_64. Its ad hoc signature carries no Developer ID and Apple has not notarized it. If macOS blocks launch, you can build it locally. To uninstall, quit from the menu bar and move the app to the Trash.

## Build prerequisites

All platforms need [Rust via rustup](https://rustup.rs/) and a native linker. Run `rustup update stable` before building.

- On Ubuntu, install `build-essential pkg-config libfontconfig1-dev`. For the desktop overlay, use X11 or KDE Plasma 6 with KWin and layer-shell. Use `bash scripts/install-linux.sh` after building.
- On Windows x64, install the Visual Studio Build Tools with **Desktop development with C++** and a Windows SDK. Use the MSVC Rust toolchain.
- On macOS, install the Xcode command line tools. To generate the universal app, run `bash scripts/package-macos.sh` from the repository root.

```sh
cargo build --locked --release
cargo run --locked --release -- --active
```

The compiled program lives under `target/release/`. Packaging also needs Python 3 for the dependency notices.
