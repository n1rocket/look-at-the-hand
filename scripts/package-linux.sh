#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p dist
python3 scripts/notices.py >dist/THIRD-PARTY.txt
tar -czf dist/look-the-hand-linux-x86_64.tar.gz --transform='s,^,look-the-hand/,' \
    LICENSE README.md docs assets/icon.svg assets/Inter-LICENSE.txt assets/Slint-LICENSE.md \
    scripts/install-linux.sh target/release/look-the-hand -C dist THIRD-PARTY.txt
