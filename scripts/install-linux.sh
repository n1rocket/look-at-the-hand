#!/usr/bin/env bash
# Install for the current user without root or an autostart entry.
set -euo pipefail
cd "$(dirname "$0")/.."
binary="${1:-target/release/look-at-the-hand}"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
dest="$HOME/.local/bin/look-at-the-hand"
icon="$data/icons/hicolor/scalable/apps/look-at-the-hand.svg"
entry="$data/applications/io.lookthehand.desktop"
if [[ ! -s "$binary" ]]; then
    echo 'Build with cargo build --release --locked or pass the binary path.' >&2
    exit 1
fi
install -Dm755 "$binary" "$dest"
install -Dm644 assets/icon.svg "$icon"
touch "$data/icons/hicolor"
for notice in LICENSE PRIVACY.md SECURITY.md assets/Inter-LICENSE.txt assets/Slint-LICENSE.md; do
    install -Dm644 "$notice" "$data/look-at-the-hand/$(basename "$notice")"
done
if [[ -f THIRD-PARTY.txt ]]; then
    install -Dm644 THIRD-PARTY.txt "$data/look-at-the-hand/THIRD-PARTY.txt"
fi
mkdir -p "$(dirname "$entry")"
while IFS= read -r line; do
    if [[ "$line" == Exec=* ]]; then
        printf 'Exec="%s"\n' "${dest//%/%%}"
    else
        printf '%s\n' "$line"
    fi
done < scripts/io.lookthehand.desktop > "$entry"
chmod 644 "$entry"
printf 'Installed %s\n' "$dest"
