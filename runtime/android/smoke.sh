#!/usr/bin/env bash
set -euxo pipefail
apk="${1:?signed APK required}"
pkg=com.desapoint.dragengine
act="$pkg/.DragActivity"
mkdir -p android-evidence
trap 'adb logcat -d > android-evidence/logcat.txt || true' EXIT
adb install --no-incremental -r "$apk"
adb shell wm size 720x1560
adb shell wm density 320
adb shell settings put system accelerometer_rotation 0
adb shell settings put system user_rotation 1
# The first-time Android immersive education modal is OS-owned and takes focus.
# Real users dismiss it once; pre-confirm only on this disposable test device.
adb shell settings put secure immersive_mode_confirmations confirmed
adb shell settings get secure immersive_mode_confirmations
adb shell am force-stop com.google.android.apps.nexuslauncher || true
adb shell am force-stop com.android.launcher3 || true
# wm size/density/rotation are asynchronous; launching NativeActivity during
# the emulator's display reconfiguration can leave the first window stuck in
# DRAW_PENDING/relaunching. Wait for the observable effective display config
# to be stable before opening the real APK (portrait launcher is acceptable).
wait_for_stable_display() {
  local prior="" stable=0 fingerprint size density rotation
  for attempt in $(seq 1 20); do
    adb shell dumpsys activity activities > android-evidence/display-before-launch.txt
    fingerprint=$(grep -m1 -E 'cur=(720x1560|1560x720) app=' android-evidence/display-before-launch.txt || true)
    size=$(adb shell wm size | tr -d '\r')
    density=$(adb shell wm density | tr -d '\r')
    rotation=$(adb shell settings get system user_rotation | tr -d '\r')
    if [[ -n "$fingerprint" && "$size" == *"Override size: 720x1560"* && "$density" == *"Override density: 320"* && "$rotation" == 1 ]]; then
      if [[ "$fingerprint" == "$prior" ]]; then stable=$((stable+1)); else stable=1; fi
      prior="$fingerprint"
      if [[ "$stable" -ge 4 ]]; then
        echo "Stable emulator display configuration: $fingerprint"
        return 0
      fi
    else
      prior=""; stable=0
    fi
    sleep 2
  done
  echo 'Emulator display configuration did not settle before APK launch.' >&2
  return 1
}
wait_for_stable_display
adb shell am start -W -n "$act"
sleep 18
# Clear only OS educational or launcher-specific dialogs; never hide a game ANR.
dismiss_system_prompts() {
  adb shell uiautomator dump /sdcard/drag-prompt.xml >/dev/null 2>&1 || return 0
  adb exec-out cat /sdcard/drag-prompt.xml > android-evidence/prompt.xml || return 0
  read -r px py < <(python3 - <<'PYUI'
import re,xml.etree.ElementTree as ET
try:
    tree=ET.parse("android-evidence/prompt.xml")
    nodes=list(tree.iter("node"))
    texts=[n.attrib.get("text","") for n in nodes]
    target="Got it"
    if any("Launcher" in t and "responding" in t for t in texts): target="Close app"
    n=next(n for n in nodes if n.attrib.get("text")==target)
    x1,y1,x2,y2=map(int,re.findall("[0-9]+",n.attrib["bounds"]))
    print((x1+x2)//2,(y1+y2)//2)
except (OSError,ET.ParseError,StopIteration,ValueError,KeyError): print("0 0")
PYUI
  )
  if [[ "$px" -gt 0 ]]; then adb shell input tap "$px" "$py"; sleep 4; fi
}
# PID/activity presence is not proof that NativeActivity has rendered. Probe
# the actual white DRAG and green ENGINE artwork in the real framebuffer
# before any coordinates are tapped. Never treat Android's splash as Title.
wait_for_painted_title() {
  local label="$1" raw
  raw="$(mktemp)"
  for attempt in $(seq 1 30); do
    if ! adb shell pidof "$pkg" >/dev/null; then break; fi
    if adb exec-out screencap > "$raw" && python3 - "$raw" <<'PYTITLE'
import struct,sys
raw=open(sys.argv[1],'rb').read()
if len(raw)<16: sys.exit(1)
w,h,fmt=struct.unpack_from('<III',raw)
offset=len(raw)-w*h*4
if w<=h or w!=1560 or h!=720 or fmt not in (1,2) or offset not in (12,16): sys.exit(1)
def count(x0,y0,x1,y1,green):
    n=0
    for y in range(round(h*y0),round(h*y1),4):
        for x in range(round(w*x0),round(w*x1),4):
            r,g,b=raw[offset+4*(y*w+x):offset+4*(y*w+x)+3]
            n+=((r>110 and g>145 and 65<b<175 and g>r+8 and r>b+15) if green else (r>170 and g>170 and b>170))
    return n
g=count(.13,.42,.47,.61,True); white=count(.13,.29,.39,.45,False)
print(f'Painted title probe: green={g}, white={white}')
sys.exit(0 if g>500 and white>350 else 1)
PYTITLE
    then
      rm -f "$raw"
      echo "Actual native Title painted ($label), probe $attempt."
      return 0
    fi
    sleep 2
  done
  rm -f "$raw"
  adb exec-out screencap -p > "android-evidence/$label-title-missing.png" || true
  adb shell dumpsys activity activities > "android-evidence/$label-activity.txt" || true
  echo "Native Title not painted ($label); refusing blind input." >&2
  return 1
}
dismiss_system_prompts
wait_for_painted_title initial
adb shell dumpsys activity activities > android-evidence/activity.txt
adb exec-out screencap -p > android-evidence/00-launch.png
adb shell pidof "$pkg"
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
  dismiss_system_prompts
  adb shell input tap "$x" "$y"
  sleep 3
  dismiss_system_prompts
}
tap 350 690
adb exec-out screencap -p > android-evidence/02-create.png
tap 210 884
sleep 4
adb exec-out screencap -p > android-evidence/03-garage.png
adb shell run-as "$pkg" ls files
adb shell run-as "$pkg" test -f files/runs.json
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
wait_for_painted_title reopened
adb shell pidof "$pkg"
adb exec-out screencap -p > android-evidence/04-reopened.png
adb exec-out run-as "$pkg" cat files/runs.json > android-evidence/run-after.json
cmp android-evidence/run-before.json android-evidence/run-after.json
echo "Native APK boot, touch create, private save, process restart passed."
# Upgrade an actual private app journal on the disposable device. The
# unsupported run is never replayed and its exact bytes are backed up.
adb shell am force-stop "$pkg"
python3 - <<'PYARCHIVE'
import json
rows=json.load(open('android-evidence/run-before.json'))
rows.append({"rules_version":28,"name":"Archive bank","seed":450,"difficulty":0,"assists":3,"meta":True,"start_xp":[0,0,20,30],"start_progression_points":4,"start_progression_levels":1,"events":[{"Action":[20,0]}]})
open('android-evidence/v28-source.json','w').write(json.dumps(rows,indent=2))
PYARCHIVE
# Transport the exact fixture as ASCII to avoid adb exec-in/sh quoting
# swallowing stdin without an exit error. Verify actual app-private bytes
# before launching; this distinguishes injection failure from migration.
payload=$(base64 -w0 android-evidence/v28-source.json)
adb shell -T "run-as $pkg sh -c 'printf %s $payload | base64 -d > files/runs.json'"
adb exec-out run-as "$pkg" cat files/runs.json > android-evidence/v28-injected.json
cmp android-evidence/v28-source.json android-evidence/v28-injected.json
adb shell am start -W -n "$act"
sleep 12
adb shell run-as "$pkg" ls -la files | tee android-evidence/v28-postlaunch-files.txt
adb exec-out run-as "$pkg" cat files/runs.json > android-evidence/v28-postlaunch.json
adb exec-out screencap -p > android-evidence/v28-postlaunch.png
adb shell run-as "$pkg" test -f files/runs-archive-v29-0.json
adb exec-out run-as "$pkg" cat files/runs-archive-v29-0.json > android-evidence/v28-archive.json
cmp android-evidence/v28-injected.json android-evidence/v28-archive.json
adb shell am force-stop "$pkg"
adb shell am start -W -n "$act"
sleep 10
adb exec-out run-as "$pkg" cat files/runs-archive-v29-0.json > android-evidence/v28-archive-reloaded.json
cmp android-evidence/v28-archive.json android-evidence/v28-archive-reloaded.json
echo "Android app-private exact-byte v28 archive survives process recreation."


# The first launch above validates ordinary APK entry and persistence. Then
# use a clean disposable emulator save for genuine two-finger Android input.
test_apk="$(dirname "$apk")/Drag-Engine-touch-smoke.apk"
if [[ -f "$test_apk" ]]; then
  adb shell pm clear "$pkg"
  adb install --no-incremental -r "$test_apk"
  adb shell am start -W -n "$act"
  sleep 16
  dismiss_system_prompts
  wait_for_painted_title manual-touch
  adb shell am instrument -r -w -e wide "${DRAG_SMOKE_WIDE:-false}" com.desapoint.dragengine.smoke/.TouchSmoke | tee android-evidence/instrumentation.txt
  for name in 05-touch-title 06-touch-create 07-touch-garage 08-touch-map 09-touch-race 10-touch-staged 11-touch-released; do
    adb exec-out run-as com.desapoint.dragengine.smoke cat "files/$name.png" > "android-evidence/$name.png" || true
  done
  adb exec-out run-as "$pkg" cat files/runs.json > android-evidence/touch-race.json
  grep -q 'Native Android simultaneous gas/up swipe delivered' android-evidence/instrumentation.txt
  python3 - <<'PYTEST'
import json
j=[e['Ticks'] for e in json.load(open('android-evidence/touch-race.json'))[0]['events'] if 'Ticks' in e]
assert any(cmd&3==1 for n,cmd,gas in j), 'stage command missing'
assert sum((cmd&3)==2 and gas==100 for n,cmd,gas in j)==1, 'one simultaneous upshift missing'
hot=next(i for i,(n,cmd,gas) in enumerate(j) if gas==100)
assert any(gas==0 for n,cmd,gas in j[hot+1:]), 'pedal release missing'
print('Native Android multitouch race journal:',j[:20])
PYTEST
# A separate assisted-launch/manual-gearbox run proves the swipe really
# changes gear 1 to gear 2, rather than merely commanding the start.
adb shell pm clear "$pkg"
adb shell pm clear com.desapoint.dragengine.smoke
adb shell am start -W -n "$act"
sleep 16
dismiss_system_prompts
wait_for_painted_title assisted-shift
adb shell am instrument -r -w -e wide "${DRAG_SMOKE_WIDE:-false}" -e shift true com.desapoint.dragengine.smoke/.TouchSmoke | tee android-evidence/instrumentation-shift.txt
for name in 05-touch-title 06-touch-create 06-assist-selected 07-touch-garage 08-touch-map 09-touch-race 10-touch-staged 12-gear1-held 13-gear2-held 14-throttle-release; do
  adb exec-out run-as com.desapoint.dragengine.smoke cat "files/shift-$name.png" > "android-evidence/shift-$name.png" || true
done
adb exec-out run-as "$pkg" cat files/runs.json > android-evidence/touch-shift.json
grep -q 'Native Android assisted launch and manual in-race upward swipe delivered' android-evidence/instrumentation-shift.txt
python3 - <<'PYSHIFT'
import json
s=json.load(open('android-evidence/touch-shift.json'))[0]
assert s['assists']==1, ('assisted launch only required',s['assists'])
j=[e['Ticks'] for e in s['events'] if 'Ticks' in e]
shift=[i for i,(n,cmd,gas) in enumerate(j) if (cmd&3)==2]
assert len(shift)==1 and j[shift[0]]==[1,2,100], ('exact one held-throttle gear change missing',j)
assert any(gas==0 for n,cmd,gas in j[shift[0]+1:]), ('pedal release after shift missing',j)
print('Native Android in-race shift journal:',j)
PYSHIFT
else
  echo 'Required native emulator instrumentation APK missing.' >&2; exit 1
fi
