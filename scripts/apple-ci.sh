#!/usr/bin/env bash
# Import a Developer ID signing pair on an ephemeral macOS runner only.
set -euo pipefail
[[ ${RUNNER_ENVIRONMENT:-} == github-hosted && ${RUNNER_OS:-} == macOS &&
   ${GITHUB_EVENT_NAME:-} == workflow_dispatch && ${GITHUB_REF:-} == refs/heads/master ]] ||
   { echo "A manual master build on a hosted Mac is required" >&2; exit 1; }
: "${APPLE_CERTIFICATES_P12:?Missing certificate bundle}" "${APPLE_CERTIFICATES_PASSWORD:?Missing password}"
: "${APPLE_API_KEY_P8:?Missing App Store Connect key}" "${APPLE_KEY_ID:?}" "${APPLE_ISSUER_ID:?}"
umask 077
scratch=$(mktemp -d)
chain="$scratch/temporary.keychain-db"
pass=$(openssl rand -hex 32)
original=()
while IFS= read -r path; do
    original+=("$path")
done < <(security list-keychains -d user | sed -E 's/^[[:space:]]*"//; s/"[[:space:]]*$//')
cleanup() {
    security list-keychains -d user -s "${original[@]}" || true
    security delete-keychain "$chain" >/dev/null 2>&1 || true
    rm -rf "$scratch"
}
trap cleanup EXIT
export APPLE_KEY_FILE="$scratch/AuthKey.p8"
printf '%s' "$APPLE_API_KEY_P8" | base64 -D > "$APPLE_KEY_FILE"
printf '%s' "$APPLE_CERTIFICATES_P12" | base64 -D > "$scratch/identities.p12"
unset APPLE_API_KEY_P8 APPLE_CERTIFICATES_P12
security create-keychain -p "$pass" "$chain"
security set-keychain-settings -lut 5400 "$chain"
security unlock-keychain -p "$pass" "$chain"
security import "$scratch/identities.p12" -k "$chain" -P "$APPLE_CERTIFICATES_PASSWORD" \
    -T /usr/bin/codesign -T /usr/bin/productsign
unset APPLE_CERTIFICATES_PASSWORD
security set-key-partition-list -S apple-tool:,apple:,codesign: -s -k "$pass" "$chain" >/dev/null
security list-keychains -d user -s "$chain" "${original[@]}"
bash scripts/distribute-macos.sh --notarize
