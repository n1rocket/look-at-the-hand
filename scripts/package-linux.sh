#!/usr/bin/env bash
# Build the portable archive and system packages from exactly the same binary.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p dist
version=$(cargo metadata --locked --format-version 1 --no-deps | python3 -c 'import json,sys; print(json.load(sys.stdin)["packages"][0]["version"])')
binary=target/release/look-at-the-hand
test "$("$binary" --version)" = "look-at-the-hand $version"
python3 scripts/notices.py >dist/THIRD-PARTY.txt
tar -czf dist/look-at-the-hand-linux-x86_64.tar.gz --transform='s,^,look-at-the-hand/,' \
    LICENSE README.md PRIVACY.md SECURITY.md docs assets/icon.svg assets/Inter-LICENSE.txt assets/Slint-LICENSE.md \
    scripts/install-linux.sh scripts/io.lookthehand.desktop target/release/look-at-the-hand -C dist THIRD-PARTY.txt
[[ ${1:-} != --portable-only ]] || exit 0

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
root="$work/payload"
out="$PWD/dist"
url="https://github.com/n1rocket/look-at-the-hand"
summary="A presentation pointer with a cartoon glove and click effects"
install -Dm755 "$binary" "$root/usr/bin/look-at-the-hand"
install -Dm644 assets/icon.svg "$root/usr/share/icons/hicolor/scalable/apps/look-at-the-hand.svg"
install -Dm644 assets/icon-1024.png "$root/usr/share/icons/hicolor/1024x1024/apps/look-at-the-hand.png"
install -Dm644 scripts/io.lookthehand.desktop "$root/usr/share/applications/io.lookthehand.desktop"
for notice in LICENSE PRIVACY.md SECURITY.md assets/Inter-LICENSE.txt assets/Slint-LICENSE.md dist/THIRD-PARTY.txt; do
    install -Dm644 "$notice" "$root/usr/share/licenses/look-at-the-hand/$(basename "$notice")"
done
bytes=$(du -sb "$root/usr" | cut -f1)
mkdir -p "$root/DEBIAN"
cat > "$root/DEBIAN/control" <<DEB
Package: look-at-the-hand
Conflicts: look-the-hand
Replaces: look-the-hand
Provides: look-the-hand
Version: $version
Section: utils
Priority: optional
Architecture: amd64
Installed-Size: $(( (bytes+1023) / 1024 ))
Maintainer: Armando Bueno <20836290+n1rocket@users.noreply.github.com>
Homepage: $url
Depends: libc6 (>= 2.39), libgcc-s1, libfontconfig1, libxkbcommon-x11-0, libx11-6, libxcursor1, libxi6, libxrandr2, libwayland-client0
Recommends: curl
Description: $summary
 Highlight a point, show left and right clicks, or use the global shortcuts.
 Supports X11 and KDE Plasma 6 on Wayland.
DEB
dpkg-deb --root-owner-group -Zxz -z6 --threads-max=2 -b "$root" "$out/look-at-the-hand-linux-amd64.deb"
dpkg-deb --info "$out/look-at-the-hand-linux-amd64.deb"
dpkg-deb -x "$out/look-at-the-hand-linux-amd64.deb" "$work/deb"
cmp "$binary" "$work/deb/usr/bin/look-at-the-hand"

# Build a pacman package with root ownership and a complete mtree.
cd "$root"
cat > .PKGINFO <<ARCH
pkgname = look-at-the-hand
pkgbase = look-at-the-hand
conflict = look-the-hand
replaces = look-the-hand
provides = look-the-hand
pkgver = $version-1
pkgdesc = $summary
url = $url
builddate = $(date +%s)
packager = Armando Bueno <20836290+n1rocket@users.noreply.github.com>
size = $bytes
arch = x86_64
license = MIT
depend = glibc>=2.39
depend = gcc-libs
depend = fontconfig
depend = libxkbcommon-x11
depend = libx11
depend = libxcursor
depend = libxi
depend = libxrandr
depend = wayland
optdepend = curl: manual update checks
ARCH
bsdtar --uid 0 --gid 0 --uname root --gname root --format=mtree \
    --options='!all,use-set,type,uid,gid,mode,time,size,sha256,link' -cf - .PKGINFO usr | gzip -n > .MTREE
arch="$out/look-at-the-hand-$version-1-x86_64.pkg.tar.zst"
bsdtar --uid 0 --gid 0 --uname root --gname root -cf - .PKGINFO .MTREE usr | zstd -q -T2 -f -o "$arch"
bsdtar -xOf "$arch" usr/bin/look-at-the-hand | cmp usr/bin/look-at-the-hand -

# Never re-strip a release executable or change its checksum during packaging.
cat > "$work/app.spec" <<RPM
%global debug_package %{nil}
%global __os_install_post %{nil}
Name: look-at-the-hand
Obsoletes: look-the-hand < 0.2.1
Provides: look-the-hand = $version
Version: $version
Release: 1
Summary: $summary
License: MIT
URL: $url
BuildArch: x86_64
Requires: fontconfig, libxkbcommon-x11, libX11, libXcursor, libXi, libXrandr, libwayland-client
%description
Emphasize mouse clicks or point during a presentation on X11 or KDE Plasma 6.
%install
mkdir -p "%{buildroot}"
cp -a "$root/usr" "%{buildroot}/"
%files
/usr/bin/look-at-the-hand
/usr/share/applications/io.lookthehand.desktop
/usr/share/icons/hicolor/scalable/apps/look-at-the-hand.svg
/usr/share/icons/hicolor/1024x1024/apps/look-at-the-hand.png
/usr/share/licenses/look-at-the-hand
RPM
rpmbuild --define "_topdir $work/rpmbuild" --define "_smp_mflags -j2" -bb "$work/app.spec"
cp "$work"/rpmbuild/RPMS/x86_64/*.rpm "$out/look-at-the-hand-linux-x86_64.rpm"
rpm -qp --requires "$out/look-at-the-hand-linux-x86_64.rpm"
bsdtar -xOf "$out/look-at-the-hand-linux-x86_64.rpm" ./usr/bin/look-at-the-hand | cmp usr/bin/look-at-the-hand -
