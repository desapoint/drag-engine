#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
target="${1:-aarch64-linux-android}"
out="$(realpath -m "${2:-android-out}")"
case "$target" in
 aarch64-linux-android) abi=arm64-v8a;;
 x86_64-linux-android) abi=x86_64;;
 *) echo "Unsupported Android target $target" >&2; exit 1;;
esac
sdk="${ANDROID_SDK_ROOT:-${ANDROID_HOME:?Android SDK required}}"
ndk="${ANDROID_NDK_HOME:-${ANDROID_NDK_ROOT:-$sdk/ndk/28.2.13676358}}"
tools="$sdk/build-tools/35.0.0"
boot="$sdk/platforms/android-35/android.jar"
host="$ndk/toolchains/llvm/prebuilt/linux-x86_64"
clang="$host/bin/${target}26-clang"
cxx="$host/bin/${target}26-clang++"
test -x "$clang"; test -f "$boot"
export "CC_${target//-/_}=$clang" "CXX_${target//-/_}=$cxx" "AR_${target//-/_}=$host/bin/llvm-ar"
key="${target^^}"; key="${key//-/_}"
export "CARGO_TARGET_${key}_LINKER=$clang"
export "CARGO_TARGET_${key}_RUSTFLAGS=-C link-arg=-Wl,-z,max-page-size=16384"
export ANDROID_NDK_ROOT="$ndk" ANDROID_NDK_HOME="$ndk"
rustup target add "$target"
cargo build --manifest-path runtime/Cargo.toml --locked --release --target "$target" --lib
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
mkdir -p "$work/classes" "$work/dex" "$work/stage/lib/$abi" "$out"
lib="runtime/target/$target/release/libdrag_runtime.so"
cp "$lib" "$work/stage/lib/$abi/"
"$host/bin/llvm-strip" --strip-unneeded "$work/stage/lib/$abi/libdrag_runtime.so"
# Oboe is the existing DSP output-device adapter on Android. Include NDK C++
# runtime only where actually required, never rely on a vendor phone library.
if "$host/bin/llvm-readelf" -d "$lib" | grep -q 'libc++_shared.so'; then
  cp "$host/sysroot/usr/lib/$target/libc++_shared.so" "$work/stage/lib/$abi/"
fi
for so in "$work/stage/lib/$abi/"*.so; do
  "$host/bin/llvm-readelf" -lW "$so" | python3 -c 'import sys; a=[int(s.split()[-1],16) for s in sys.stdin if s.lstrip().startswith("LOAD ")]; assert a and min(a)>=16384, a'
  "$host/bin/llvm-readelf" -h "$so" | grep 'Machine:'
done
javac -source 8 -target 8 -bootclasspath "$boot" -d "$work/classes" runtime/android/src/com/desapoint/dragengine/DragActivity.java
"$tools/d8" --min-api 26 --lib "$boot" --output "$work/dex" "$work/classes/com/desapoint/dragengine/DragActivity.class"
cp "$work/dex/classes.dex" "$work/stage/"
"$tools/aapt2" link -I "$boot" --manifest runtime/android/AndroidManifest.xml -o "$work/unsigned.apk"
(cd "$work/stage" && zip -q -0 -r "$work/unsigned.apk" classes.dex lib)
"$tools/zipalign" -P 16 -f 4 "$work/unsigned.apk" "$work/aligned.apk"
if [[ -n "${ANDROID_PREVIEW_KEYSTORE_B64:-}" ]]; then
  printf '%s' "$ANDROID_PREVIEW_KEYSTORE_B64" | base64 -d > "$work/debug.keystore"
else
  # Ephemeral preview fallback. Never publish signing-key material.
  keytool -genkeypair -keystore "$work/debug.keystore" -storepass android -keypass android -alias androiddebugkey -keyalg RSA -keysize 2048 -validity 3650 -dname 'CN=Drag Engine Preview,O=Development,C=CA'
fi
export ANDROID_PREVIEW_STOREPASS="${ANDROID_PREVIEW_STOREPASS:-android}" ANDROID_PREVIEW_KEYPASS="${ANDROID_PREVIEW_KEYPASS:-android}"
apk="$out/Drag-Engine-Preview-$abi.apk"
"$tools/apksigner" sign --ks "$work/debug.keystore" --ks-key-alias "${ANDROID_PREVIEW_KEY_ALIAS:-androiddebugkey}" --ks-pass env:ANDROID_PREVIEW_STOREPASS --key-pass env:ANDROID_PREVIEW_KEYPASS --out "$apk" "$work/aligned.apk"
"$tools/apksigner" verify --verbose --print-certs "$apk" | tee "$out/signature-$abi.txt"
"$tools/zipalign" -c -P 16 4 "$apk"
"$tools/aapt2" dump badging "$apk" | tee "$out/manifest-$abi.txt"
unzip -l "$apk" | tee "$out/contents-$abi.txt"
sha256sum "$apk" | tee "$out/checksum-$abi.txt"

# Emulator-only companion, not installed on the user's ARM64 phone.
if [[ "$abi" == x86_64 ]]; then
  mkdir -p "$work/test-classes" "$work/test-dex"
  javac -source 8 -target 8 -bootclasspath "$boot" -d "$work/test-classes" runtime/android/smoke/com/desapoint/dragengine/smoke/TouchSmoke.java
  "$tools/d8" --min-api 26 --lib "$boot" --output "$work/test-dex" "$work/test-classes/com/desapoint/dragengine/smoke/TouchSmoke.class"
  "$tools/aapt2" link -I "$boot" --manifest runtime/android/smoke/AndroidManifest.xml -o "$work/test-unsigned.apk"
  (cd "$work/test-dex" && zip -q -0 "$work/test-unsigned.apk" classes.dex)
  "$tools/zipalign" -P 16 -f 4 "$work/test-unsigned.apk" "$work/test-aligned.apk"
  "$tools/apksigner" sign --ks "$work/debug.keystore" --ks-key-alias "${ANDROID_PREVIEW_KEY_ALIAS:-androiddebugkey}" --ks-pass env:ANDROID_PREVIEW_STOREPASS --key-pass env:ANDROID_PREVIEW_KEYPASS --out "$out/Drag-Engine-touch-smoke.apk" "$work/test-aligned.apk"
  "$tools/apksigner" verify "$out/Drag-Engine-touch-smoke.apk"
fi
