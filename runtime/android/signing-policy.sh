#!/usr/bin/env bash
# Shared packaging/release policy. Public fingerprint only, never key material.
DRAG_ANDROID_SIGNER_SHA256=5fc124152e15eaf6df8261d0987badfd07e6171a2fb92fb9c64e451013a4abfb
resolve_android_signing() {
  local present=0 name
  for name in ANDROID_PREVIEW_KEYSTORE_B64 ANDROID_PREVIEW_STOREPASS ANDROID_PREVIEW_KEYPASS; do
    if [[ -n "${!name:-}" ]]; then ((present+=1)); fi
  done
  if [[ "$present" == 3 ]]; then
    ANDROID_SIGNING_MODE=stable
  elif [[ "$present" == 0 && "${ANDROID_PREVIEW_ALLOW_EPHEMERAL:-false}" == true ]]; then
    ANDROID_SIGNING_MODE=ephemeral
  elif [[ "$present" != 0 ]]; then
    echo 'Incomplete Android signing secrets; refusing to package.' >&2; return 1
  else
    echo 'Permanent Android signing secrets required; explicit local/fork ephemeral previews only.' >&2; return 1
  fi
}
verify_android_signer_report() {
  local report="$1" mode="$2" fingerprints
  fingerprints=$(awk '/^Signer #[0-9]+ certificate SHA-256 digest:/{print tolower($NF)}' "$report")
  if [[ ! "$fingerprints" =~ ^[0-9a-f]{64}$ ]]; then
    echo 'Expected exactly one Android APK signer certificate SHA-256 digest.' >&2; return 1
  fi
  case "$mode" in
    stable)
      if [[ "$fingerprints" != "$DRAG_ANDROID_SIGNER_SHA256" ]]; then
        echo 'Android APK signer does not match the permanent certificate.' >&2; return 1
      fi;;
    ephemeral) echo 'Explicit ephemeral preview: not eligible for release.';;
    *) echo 'Invalid Android signing policy mode.' >&2; return 1;;
  esac
}
