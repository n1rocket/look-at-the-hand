# Installing and removing Look at the Hand

Choose the installer or archive for your platform in [Releases](https://github.com/n1rocket/look-at-the-hand/releases). Download `SHA256SUMS` from the same release. Compare the digest for your file before opening it. Stop if it differs. A checksum detects damaged or mismatched downloads. It does not verify the publisher.

Quit older copies from the tray with **Quit** (**Salir** in Spanish). Disable **Launch at login** before moving or uninstalling an existing copy. The app keeps your existing settings and shortcuts. After changing installation locations, re-enable login launch from the new copy.

## Upgrading from Look the Hand

Starting with 0.2.1 the app is called **Look at the Hand**. Its executable and package names now start with `look-at-the-hand`. For downloads from 0.2.0, use [that release’s instructions](https://github.com/n1rocket/look-at-the-hand/blob/v0.2.0/docs/install.md).

- **Linux** · Use the same package manager and accept replacement of `look-the-hand`. For a per-user installation, run the new install script, then remove the old `~/.local/bin/look-the-hand` executable. Both releases use the same launcher file.
- **Windows** · Run Setup in the existing install directory to replace the Start menu shortcut. For a PowerShell installation, remove the old folder and shortcut before installing the new copy.
- **macOS** · Quit and remove **Look the Hand.app** from Applications, then install **Look at the Hand.app**. Keep the Application Support folder.

Open the new app once after upgrading. On Linux and macOS, the app updates an existing login entry if it still points to the original executable in the same location. When changing folders, use the login switch in Settings to register the new path.

## Linux

Use the DEB on Ubuntu or Debian, RPM on Fedora or the pacman package on Arch and CachyOS. Open the downloaded file with your desktop’s software installer, or run the matching command from the download directory.

```sh
sha256sum --check --ignore-missing SHA256SUMS
# Ubuntu / Debian
sudo apt install ./look-at-the-hand-linux-amd64.deb
# Fedora
sudo dnf install ./look-at-the-hand-linux-x86_64.rpm
# Arch / CachyOS
sudo pacman -U ./look-at-the-hand-0.2.1-1-x86_64.pkg.tar.zst
```

Open **Look at the Hand** from the launcher. Uninstall with the same package manager using `sudo apt remove look-at-the-hand`, `sudo dnf remove look-at-the-hand` or `sudo pacman -R look-at-the-hand`. When switching from the older per-user installer, remove its files first using the commands below so that the old launcher cannot shadow the new version.

### Portable or per-user installation

The Linux x86-64 packages are built on Ubuntu 24.04 and require glibc 2.39 or later. Use a graphical session with Fontconfig, D-Bus and the usual X11 or Wayland client libraries. Older distributions may need a local build.

```sh
sha256sum --check --ignore-missing SHA256SUMS
tar -xzf look-at-the-hand-linux-x86_64.tar.gz
cd look-at-the-hand
bash scripts/install-linux.sh
```

Open **Look at the Hand** in the application launcher or run `~/.local/bin/look-at-the-hand`. The installer copies the executable, launcher, icon and notices. To run without installing, use `./target/release/look-at-the-hand` in the extracted directory.

To remove the installed copy, quit the app and run the following commands. Preferences are preserved.

```sh
data="${XDG_DATA_HOME:-$HOME/.local/share}"
rm -f "$HOME/.local/bin/look-at-the-hand" "$data/applications/io.lookthehand.desktop"
rm -f "$data/icons/hicolor/scalable/apps/look-at-the-hand.svg"
rm -f "$data/look-at-the-hand/"{LICENSE,Inter-LICENSE.txt,Slint-LICENSE.md,THIRD-PARTY.txt}
rmdir "$data/look-at-the-hand" 2>/dev/null || true
```

## Windows

For private testing of a packaged Windows build, follow the [MSIX guide](windows-store.md). The preview, Store submission and Setup EXE have separate installation instructions. The downloads below refer to the current release.

In PowerShell, compare the hash with the Windows line in `SHA256SUMS`.

```powershell
Get-FileHash .\look-at-the-hand-windows-x86_64.zip -Algorithm SHA256
Get-Content .\SHA256SUMS
```

Open **look-at-the-hand-windows-setup-x86_64.exe** and follow the wizard. It installs for your account, adds a Start menu entry and registers **Look at the Hand** in **Settings → Apps → Installed apps**. Use that entry to uninstall. The installer does not require administrator rights.

For the portable ZIP, verify its own hash instead. Select **Extract All** and open `look-at-the-hand.exe` for portable use. To install for your account, open PowerShell in the extracted folder, review the script and run `.\scripts\install-windows.ps1`. This copies the program to `%LOCALAPPDATA%\Programs\Look at the Hand` and creates a Start menu shortcut.

If Windows reports a missing `VCRUNTIME140.dll`, install the [Microsoft Visual C++ v14 Redistributable for x64](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist?view=msvc-170).

The program is unsigned. If local policy blocks the script, use the portable executable when permitted or build from source. To uninstall the PowerShell copy, delete the installed folder and the **Look at the Hand** shortcut under `shell:Programs`. For the portable version, remove the extracted folder.

## macOS

Compare the following output with the corresponding line in `SHA256SUMS`. Substitute the DMG or ZIP filename if needed.

```sh
shasum -a 256 look-at-the-hand-macos-universal.pkg
```

Choose one of these options.

- Open the PKG and follow Installer to install in **Applications**.
- Open the DMG, drag **Look at the Hand.app** onto **Applications**, then eject the disk image.
- Unzip the portable archive in Finder and drag **Look at the Hand.app** into **Applications** or **~/Applications**.

The installer and disk image are unsigned. The universal app includes both arm64 and x86_64. Its ad hoc signature carries no Developer ID and Apple has not notarized it. If macOS blocks launch, you can build it locally. To uninstall, quit from the menu bar and move the app to the Trash.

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

- On Ubuntu, install `rpm libarchive-tools zstd` and run `bash scripts/package-linux.sh`. Pass `--portable-only` for just the tarball.
- On Windows, install NSIS 3.08 or later and run `.\scripts\package-windows.ps1` from PowerShell 7. After a release build, use `.\scripts\package-msix.ps1` for the [test MSIX](windows-store.md).
- On macOS, `bash scripts/package-macos.sh` creates the ZIP, DMG and PKG using Apple’s command-line utilities.

Pass `--show` to force the panel open or `--tray` to start hidden for one launch. The panel always opens if the app cannot reach the tray or desktop.
