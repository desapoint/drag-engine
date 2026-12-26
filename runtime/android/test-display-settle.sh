#!/usr/bin/env bash
# Deterministic fake adb exercises setup failures without touching a device.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/settle-display.sh"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cd "$tmp"
mkdir android-evidence
sleep() { :; }
reset_case() {
  mode="$1"
  echo 0 > rotation
  echo 1 > auto
  echo 0 > locks
  echo '720x1560' > geometry
  echo '720x1560' > app
  echo '320' > density
}
adb() {
  case "$*" in
    'shell settings put system accelerometer_rotation 0') echo 0 > auto ;;
    'shell settings put system user_rotation 1')
      # Model the observed launcher reset: direct Settings write alone
      # does not survive unless legacy mode explicitly supports it.
      if [[ "$mode" == legacy ]]; then echo 1 > rotation; fi ;;
    'shell cmd window user-rotation lock 1')
      local n=$(( $(cat locks) + 1 ))
      echo "$n" > locks
      if [[ "$mode" == legacy ]]; then echo 'Unknown command' >&2; return 1; fi
      if [[ "$mode" == recover && "$n" -ge 2 ]]; then echo 1 > rotation; fi ;;
    'shell settings get system user_rotation') cat rotation ;;
    'shell settings get system accelerometer_rotation') cat auto ;;
    'shell wm size') printf 'Physical size: 1440x3120\nOverride size: 720x1560\n' ;;
    'shell wm density') printf 'Physical density: 560\nOverride density: %s\n' "$(cat density)" ;;
    'shell dumpsys activity activities') printf 'init=1440x3120 cur=%s app=%s rng=720x720-1560x1560\n' "$(cat geometry)" "$(cat app)" ;;
    *) echo "Unexpected fake adb command: $*" >&2; return 1 ;;
  esac
}

reset_case recover
lock_emulator_rotation
wait_for_stable_display before-launch
[[ $(cat locks) -eq 2 && $(cat rotation) == 1 && $(cat auto) == 0 ]]
echo 1560x720 > geometry
echo 1560x720 > app
wait_for_stable_display after-launch
[[ $(cat locks) -eq 2 ]]
echo 'PASS transient lost rotation requires WindowManager reassert and stable landscape'

reset_case persistent
lock_emulator_rotation
if wait_for_stable_display before-launch; then echo 'FAIL accepted persistent rotation=0' >&2; exit 1; fi
[[ $(cat locks) -eq 21 && $(cat rotation) == 0 ]]
echo 'PASS persistent rotation=0 is a hard failure'

reset_case legacy
lock_emulator_rotation
wait_for_stable_display before-launch
if wait_for_stable_display after-launch; then echo 'FAIL accepted portrait game' >&2; exit 1; fi
echo 'PASS unsupported command falls back only when legacy settings actually stick; portrait rejected'

echo 1560x720 > geometry
echo 1500x720 > app
if wait_for_stable_display after-launch; then echo 'FAIL accepted truncated game area' >&2; exit 1; fi
echo 1560x720 > app
echo 300 > density
if wait_for_stable_display after-launch; then echo 'FAIL accepted wrong density' >&2; exit 1; fi
echo 320 > density
wait_for_stable_display after-launch
echo 'PASS app area/density required; exact landscape accepted'
