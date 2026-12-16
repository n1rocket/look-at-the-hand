#!/usr/bin/env bash
# Package the verified app built by package-macos.sh. Only --notarize contacts Apple.
set -euo pipefail
cd "$(dirname "$0")/.."
staging=$(mktemp -d)
trap 'rm -rf "$staging"' EXIT
out=dist
app="dist/Look at the Hand.app"
version=$(plutil -extract CFBundleShortVersionString raw "$app/Contents/Info.plist")
codesign --verify --strict "$app"
notarize() {
    local submission="$1" target="$2"
    xcrun notarytool submit "$submission" "${auth[@]}" --wait --timeout 20m --output-format json > "$staging/result.json"
    if [[ $(plutil -extract status raw "$staging/result.json") != Accepted ]]; then
        echo "Apple rejected $(basename "$submission"). Check submission $(plutil -extract id raw "$staging/result.json")." >&2
        exit 1
    fi
    xcrun stapler staple "$target"
    xcrun stapler validate "$target"
}

case "${1:-}" in
    --notarize)
        : "${APPLE_APP_IDENTITY:?Developer ID Application required}"
        : "${APPLE_INSTALLER_IDENTITY:?Developer ID Installer required}"
        [[ $APPLE_APP_IDENTITY == "Developer ID Application: "* && $APPLE_INSTALLER_IDENTITY == "Developer ID Installer: "* ]]
        [[ ${APPLE_APP_IDENTITY#*: } == "${APPLE_INSTALLER_IDENTITY#*: }" ]]
        if [[ -n ${APPLE_NOTARY_PROFILE:-} ]]; then
            auth=(--keychain-profile "$APPLE_NOTARY_PROFILE")
        else
            auth=(--key "${APPLE_KEY_FILE:?}" --key-id "${APPLE_KEY_ID:?}" --issuer "${APPLE_ISSUER_ID:?}")
        fi
        out="$staging/signed"
        mkdir "$out"
        ditto "$app" "$staging/Look at the Hand.app"
        app="$staging/Look at the Hand.app"
        codesign --force --options runtime --timestamp --sign "$APPLE_APP_IDENTITY" "$app"
        codesign --verify --strict "$app"
        ditto -c -k --keepParent "$app" "$staging/submission.zip"
        notarize "$staging/submission.zip" "$app"
        spctl --assess --type execute --verbose "$app"
        ;;
    "") ;;
    *) echo "Expected --notarize or no argument" >&2; exit 2 ;;
esac

base="$out/look-at-the-hand-macos-universal"
# A ZIP cannot hold its own ticket. Archive the app again after stapling.
ditto -c -k --keepParent "$app" "$base.zip"
mkdir "$staging/image" "$staging/root"
ditto "$app" "$staging/image/Look at the Hand.app"
ln -s /Applications "$staging/image/Applications"
hdiutil create -quiet -ov -format UDZO -fs HFS+ -volname "Look at the Hand" \
    -srcfolder "$staging/image" "$base.dmg"
ditto "$app" "$staging/root/Look at the Hand.app"
pkgbuild --analyze --root "$staging/root" "$staging/components.plist"
plutil -replace 0.BundleIsRelocatable -bool NO "$staging/components.plist"
pkgbuild --root "$staging/root" --component-plist "$staging/components.plist" \
    --identifier io.lookthehand.app --version "$version" --install-location /Applications \
    "$staging/installer.pkg"
if [[ ${1:-} == --notarize ]]; then
    codesign --force --timestamp --sign "$APPLE_APP_IDENTITY" "$base.dmg"
    codesign --verify --strict "$base.dmg"
    productsign --sign "$APPLE_INSTALLER_IDENTITY" --timestamp "$staging/installer.pkg" "$base.pkg"
    pkgutil --check-signature "$base.pkg"
    notarize "$base.pkg" "$base.pkg"
    notarize "$base.dmg" "$base.dmg"
    spctl --assess --type install --verbose "$base.pkg"
    spctl --assess --type open --context context:primary-signature --verbose "$base.dmg"
else
    mv "$staging/installer.pkg" "$base.pkg"
fi
hdiutil verify "$base.dmg"
pkgutil --expand-full "$base.pkg" "$staging/expanded"
installed=$(find "$staging/expanded" -name 'Look at the Hand.app' -type d -print -quit)
test -n "$installed"
codesign --verify --strict "$installed"
cmp "$installed/Contents/MacOS/look-at-the-hand" "$app/Contents/MacOS/look-at-the-hand"
test "$("$installed/Contents/MacOS/look-at-the-hand" --version)" = "look-at-the-hand $version"
if [[ ${1:-} == --notarize ]]; then
    (cd "$out" && shasum -a 256 look-at-the-hand-* > SHA256SUMS)
    mkdir -p dist/notarized
    cp "$out"/* dist/notarized/
fi
