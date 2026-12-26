#!/usr/bin/env bash
# Sourced exclusively by the disposable Android smoke test.
# Keep the existing user_rotation=1 and stable-size/density requirements.
lock_emulator_rotation() {
  adb shell settings put system accelerometer_rotation 0
  adb shell settings put system user_rotation 1
  local reply
  # WindowManager owns the effective rotation policy. Prefer its supported
  # command; older Android implementations can fall back to the legacy
  # settings writes, but the caller must still validate actual state.
  if reply=$(adb shell cmd window user-rotation lock 1 2>&1) &&
      ! grep -Eqi 'unknown command|usage:|error:|exception|not supported' <<<"$reply"; then
    echo "WindowManager rotation lock requested: ${reply:-accepted}"
  else
    echo "WindowManager rotation command unavailable: $reply; verifying legacy settings." >&2
  fi
}
wait_for_stable_display() {
  local phase="$1" prior="" stable=0 fingerprint size density rotation auto
  local geometry='cur=(720x1560|1560x720) app='
  case "$phase" in
    before-launch) ;;
    after-launch) geometry='cur=1560x720 app=1560x720([^0-9]|$)' ;;
    *) echo "Unknown display stabilization phase: $phase" >&2; return 1 ;;
  esac
  for attempt in $(seq 1 20); do
    adb shell dumpsys activity activities > "android-evidence/display-$phase.txt"
    fingerprint=$(grep -m1 -E "$geometry" "android-evidence/display-$phase.txt" || true)
    size=$(adb shell wm size | tr -d '\r')
    density=$(adb shell wm density | tr -d '\r')
    rotation=$(adb shell settings get system user_rotation | tr -d '\r')
    auto=$(adb shell settings get system accelerometer_rotation | tr -d '\r')
    if [[ -n "$fingerprint" && "$size" == *"Override size: 720x1560"* &&
          "$density" == *"Override density: 320"* && "$rotation" == 1 && "$auto" == 0 ]]; then
      if [[ "$fingerprint" == "$prior" ]]; then stable=$((stable+1)); else stable=1; fi
      prior="$fingerprint"
      if [[ "$stable" -ge 4 ]]; then
        echo "Stable emulator display configuration ($phase): $fingerprint"
        return 0
      fi
    else
      prior=""
      stable=0
      # Reassert only when the effective policy was lost. Never bypass a
      # persistent failure or accept a portrait game after launch.
      if [[ "$rotation" != 1 || "$auto" != 0 ]]; then
        lock_emulator_rotation
      fi
    fi
    sleep 2
  done
  echo "Emulator display configuration did not settle ($phase)." >&2
  return 1
}
