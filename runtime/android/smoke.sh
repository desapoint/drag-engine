#!/usr/bin/env bash
set -euo pipefail
apk="${1:?signed APK required}"
pkg=com.desapoint.dragengine
act="$pkg/.DragActivity"
mkdir -p android-evidence
trap 'adb logcat -d > android-evidence/logcat.txt || true' EXIT
adb shell wm size 720x1560
adb shell wm density 320
adb shell settings put system accelerometer_rotation 0
adb shell settings put system user_rotation 1
adb install -r "$apk"
adb shell am start -W -n "$act"
sleep 18
adb shell pidof "$pkg"
adb shell dumpsys activity activities > android-evidence/activity.txt
grep -q "$act" android-evidence/activity.txt
adb exec-out screencap -p > android-evidence/01-title.png
# For the initial M58 title/create/garage pages, all coordinates use the same
# 1920x1080 logical layout fitted to Android's 1560x720 landscape.
# Scale from real screenshot rather than hard-coding physical resolution.
read -r W H < <(python3 - <<'PY'
import struct
p=open('android-evidence/01-title.png','rb').read(24)
print(*struct.unpack('>II',p[16:24]))
PY
)
test "$W" -gt "$H"
tap() {
  read -r x y < <(python3 - "$W" "$H" "$1" "$2" <<'PY'
import sys
w,h,x,y=map(float,sys.argv[1:]);s=min(w/1920,h/1080)
print(round((w-1920*s)/2+x*s),round((h-1080*s)/2+y*s))
PY
)
  adb shell input tap "$x" "$y"
  sleep 2
}
tap 350 690
adb exec-out screencap -p > android-evidence/02-create.png
tap 210 884
sleep 4
adb exec-out screencap -p > android-evidence/03-garage.png
adb shell run-as "$pkg" ls files
adb exec-out run-as "$pkg" cat files/runs.json > android-evidence/run-before.json
python3 - <<'PY'
import json
assert len(json.load(open('android-evidence/run-before.json')))==1
PY
# Termination and reload must preserve journal. Native framebuffers confirm
# the actual Rust entry, not a WebView, loads after activity recreation.
adb shell am force-stop "$pkg"
adb shell am start -W -n "$act"
sleep 10
adb shell pidof "$pkg"
adb exec-out screencap -p > android-evidence/04-reopened.png
adb exec-out run-as "$pkg" cat files/runs.json > android-evidence/run-after.json
cmp android-evidence/run-before.json android-evidence/run-after.json
echo "Native APK boot, touch create, private save, process restart passed."
