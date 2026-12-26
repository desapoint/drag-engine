#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/signing-policy.sh"
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
unset ANDROID_PREVIEW_KEYSTORE_B64 ANDROID_PREVIEW_STOREPASS ANDROID_PREVIEW_KEYPASS ANDROID_PREVIEW_ALLOW_EPHEMERAL
if resolve_android_signing; then echo 'Unexpected fallback with no secrets' >&2; exit 1; fi
ANDROID_PREVIEW_ALLOW_EPHEMERAL=true
resolve_android_signing; test "$ANDROID_SIGNING_MODE" = ephemeral
# All six partial secret combinations must fail, even with explicit preview permission.
for n in 1 2 3 4 5 6; do
  unset ANDROID_PREVIEW_KEYSTORE_B64 ANDROID_PREVIEW_STOREPASS ANDROID_PREVIEW_KEYPASS
  if (( n & 1 )); then ANDROID_PREVIEW_KEYSTORE_B64=fixture; fi
  if (( n & 2 )); then ANDROID_PREVIEW_STOREPASS=fixture; fi
  if (( n & 4 )); then ANDROID_PREVIEW_KEYPASS=fixture; fi
  if resolve_android_signing; then echo "Unexpected partial secret acceptance $n" >&2; exit 1; fi
done
ANDROID_PREVIEW_KEYSTORE_B64=fixture ANDROID_PREVIEW_STOREPASS=fixture ANDROID_PREVIEW_KEYPASS=fixture
resolve_android_signing; test "$ANDROID_SIGNING_MODE" = stable
ANDROID_PREVIEW_ALLOW_EPHEMERAL=false
resolve_android_signing; test "$ANDROID_SIGNING_MODE" = stable
printf 'Signer #1 certificate SHA-256 digest: %s\n' "$DRAG_ANDROID_SIGNER_SHA256" > "$work/correct"
verify_android_signer_report "$work/correct" stable
printf 'Signer #1 certificate SHA-256 digest: %064d\n' 0 > "$work/wrong"
if verify_android_signer_report "$work/wrong" stable; then exit 1; fi
verify_android_signer_report "$work/wrong" ephemeral
cat "$work/correct" "$work/wrong" > "$work/multiple"
if verify_android_signer_report "$work/multiple" stable; then exit 1; fi
: > "$work/empty"
if verify_android_signer_report "$work/empty" stable; then exit 1; fi
if verify_android_signer_report "$work/correct" invalid; then exit 1; fi
echo 'Android signing policy: absent/partial/complete secrets, explicit preview and permanent certificate checks passed.'
