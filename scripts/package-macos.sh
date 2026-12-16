#!/usr/bin/env bash
# Build the universal app with rustup and Xcode command line tools.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $(uname -s) != Darwin ]]; then
    echo "Packaging the app requires macOS." >&2
    exit 1
fi

rustup target add aarch64-apple-darwin x86_64-apple-darwin
out="${CARGO_TARGET_DIR:-target}"
native=$(rustc -vV | awk '/^host: /{print $2}')
inputs=()
for arch in aarch64 x86_64; do
    target="$arch-apple-darwin"
    if [[ "${1:-}" == "--reuse-native" && "$target" == "$native" ]]; then
        inputs+=("$out/release/look-at-the-hand")
    else
        cargo build --locked --release --target "$target"
        inputs+=("$out/$target/release/look-at-the-hand")
    fi
done

app="dist/Look at the Hand.app"
resources="$app/Contents/Resources"
mkdir -p "$app/Contents/MacOS" "$resources" dist/icon.iconset
cp LICENSE assets/Inter-LICENSE.txt assets/Slint-LICENSE.md "$resources/"
python3 scripts/notices.py aarch64-apple-darwin x86_64-apple-darwin >"$resources/THIRD-PARTY.txt"
for size in 16 32 128 256 512; do
    sips -z "$size" "$size" assets/icon-1024.png --out "dist/icon.iconset/icon_${size}x${size}.png" >/dev/null
    double=$((size*2))
    sips -z "$double" "$double" assets/icon-1024.png --out "dist/icon.iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil --convert icns dist/icon.iconset --output "$resources/LookAtTheHand.icns"
lipo -create "${inputs[@]}" -output "$app/Contents/MacOS/look-at-the-hand"
version=$(cargo metadata --format-version 1 --no-deps | python3 -c 'import json,sys; print(json.load(sys.stdin)["packages"][0]["version"])')
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleExecutable</key><string>look-at-the-hand</string>
  <key>CFBundleDevelopmentRegion</key><string>en</string>
  <key>CFBundleLocalizations</key>
  <array><string>en</string><string>es</string><string>fr</string><string>de</string><string>it</string><string>pt</string></array>
  <key>CFBundleName</key><string>Look at the Hand</string>
  <key>CFBundleIdentifier</key><string>io.lookthehand.app</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleIconFile</key><string>LookAtTheHand</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
plutil -lint "$app/Contents/Info.plist"
lipo "$app/Contents/MacOS/look-at-the-hand" -verify_arch arm64 x86_64
codesign --force --sign - "$app"
codesign --verify --strict "$app"
ditto -c -k --keepParent "$app" dist/look-at-the-hand-macos-universal.zip

# A Finder disk image and a guided Installer package, both using the verified bundle.
staging=$(mktemp -d)
trap 'rm -rf "$staging"' EXIT
mkdir "$staging/image" "$staging/root"
ditto "$app" "$staging/image/Look at the Hand.app"
ln -s /Applications "$staging/image/Applications"
hdiutil create -quiet -ov -format UDZO -fs HFS+ -volname "Look at the Hand" \
    -srcfolder "$staging/image" dist/look-at-the-hand-macos-universal.dmg
hdiutil verify dist/look-at-the-hand-macos-universal.dmg
ditto "$app" "$staging/root/Look at the Hand.app"
pkgbuild --analyze --root "$staging/root" "$staging/components.plist"
plutil -replace 0.BundleIsRelocatable -bool NO "$staging/components.plist"
pkgbuild --root "$staging/root" --component-plist "$staging/components.plist" \
    --identifier io.lookthehand.app --version "$version" --install-location /Applications \
    dist/look-at-the-hand-macos-universal.pkg
pkgutil --expand-full dist/look-at-the-hand-macos-universal.pkg "$staging/expanded"
installed=$(find "$staging/expanded" -name 'Look at the Hand.app' -type d -print -quit)
test -n "$installed"
codesign --verify --strict "$installed"
cmp "$installed/Contents/MacOS/look-at-the-hand" "$app/Contents/MacOS/look-at-the-hand"
test "$("$installed/Contents/MacOS/look-at-the-hand" --version)" = "look-at-the-hand $version"
