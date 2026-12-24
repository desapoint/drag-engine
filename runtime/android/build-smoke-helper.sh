#!/usr/bin/env bash
set -euo pipefail
sdk="${ANDROID_HOME:?}"
tools="$sdk/build-tools/35.0.0"
boot="$sdk/platforms/android-35/android.jar"
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
mkdir -p "$work/classes" "$work/dex"
javac -source 8 -target 8 -bootclasspath "$boot" -d "$work/classes" runtime/android/smoke/com/desapoint/dragengine/smoke/TouchSmoke.java
"$tools/d8" --min-api 26 --lib "$boot" --output "$work/dex" "$work/classes/com/desapoint/dragengine/smoke/TouchSmoke.class"
"$tools/aapt2" link -I "$boot" --manifest runtime/android/smoke/AndroidManifest.xml -o "$work/unsigned.apk"
(cd "$work/dex" && zip -q -0 "$work/unsigned.apk" classes.dex)
"$tools/zipalign" -f 4 "$work/unsigned.apk" "$work/aligned.apk"
keytool -genkeypair -keystore "$work/test.keystore" -storepass android -keypass android -alias androiddebugkey -keyalg RSA -keysize 2048 -validity 30 -dname 'CN=Emulator Test,O=Development,C=CA'
"$tools/apksigner" sign --ks "$work/test.keystore" --ks-key-alias androiddebugkey --ks-pass pass:android --key-pass pass:android --out android-out/Drag-Engine-touch-smoke.apk "$work/aligned.apk"
"$tools/apksigner" verify android-out/Drag-Engine-touch-smoke.apk
