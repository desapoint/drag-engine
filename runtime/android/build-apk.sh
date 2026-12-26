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
source runtime/android/signing-policy.sh
resolve_android_signing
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
export "CARGO_TARGET_${key}_RUSTFLAGS=-C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,--no-undefined"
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
if ! "$host/bin/llvm-readelf" -d "$lib" | grep 'NEEDED.*libc++_shared.so'; then
  echo "Missing Android C++ runtime dependency (Oboe): refusing to package." >&2; exit 1
fi
cp "$host/sysroot/usr/lib/$target/libc++_shared.so" "$work/stage/lib/$abi/"
"$host/bin/llvm-strip" --strip-unneeded "$work/stage/lib/$abi/libc++_shared.so"
# Reproduce the loader's C++ symbol check statically before signing.
"$host/bin/llvm-nm" --dynamic --undefined-only "$work/stage/lib/$abi/libdrag_runtime.so" > "$work/undefined"
"$host/bin/llvm-nm" --dynamic --defined-only "$work/stage/lib/$abi/libc++_shared.so" > "$work/cxx-exports"
python3 - "$work/undefined" "$work/cxx-exports" <<'PYSYMS'
import sys
with open(sys.argv[1]) as f:
    undefined={line.split()[-1].split('@')[0] for line in f if line.split()}
with open(sys.argv[2]) as f:
    exports={line.split()[-1].split('@')[0] for line in f if line.split()}
cxx={s for s in undefined if s.startswith(('_Z','__gxx','__cxa_')) and s not in {'__cxa_finalize','__cxa_atexit','__cxa_thread_atexit_impl'}}
assert '__cxa_pure_virtual' in cxx, "Expected Oboe C++ ABI reference missing"
assert not cxx-exports, sorted(cxx-exports)
print(f"Verified {len(cxx)} Oboe C++ symbols in packaged NDK runtime.")
PYSYMS
mkdir -p "$work/stage/assets"
cp "$ndk/NOTICE" "$work/stage/assets/NDK-NOTICE.txt"
cp runtime/assets/OFL.txt "$work/stage/assets/FONT-LICENSE.txt"
for so in "$work/stage/lib/$abi/"*.so; do
  "$host/bin/llvm-readelf" -lW "$so" | python3 -c 'import sys; a=[int(s.split()[-1],16) for s in sys.stdin if s.lstrip().startswith("LOAD ")]; assert a and min(a)>=16384, a'
  "$host/bin/llvm-readelf" -h "$so" | grep 'Machine:'
done
javac -source 8 -target 8 -bootclasspath "$boot" -d "$work/classes" runtime/android/src/com/desapoint/dragengine/DragActivity.java
# Include all javac outputs, including the Activity's listener/Runnable classes.
class_files=("$work/classes/com/desapoint/dragengine/"*.class)
"$tools/d8" --min-api 26 --lib "$boot" --output "$work/dex" "${class_files[@]}"
"$tools/dexdump" "$work/dex/classes.dex" > "$work/dex/classes.txt"
for class_file in "${class_files[@]}"; do
  class_name="$(basename "$class_file" .class)"
  grep -F 'Class descriptor' "$work/dex/classes.txt" | grep -F "Lcom/desapoint/dragengine/$class_name;" >/dev/null
done
echo "Verified ${#class_files[@]} Activity classes in DEX."
cp "$work/dex/classes.dex" "$work/stage/"
"$tools/aapt2" link -I "$boot" --manifest runtime/android/AndroidManifest.xml -o "$work/unsigned.apk"
(cd "$work/stage" && zip -q -0 -r "$work/unsigned.apk" classes.dex lib assets)
"$tools/zipalign" -P 16 -f 4 "$work/unsigned.apk" "$work/aligned.apk"
if [[ "$ANDROID_SIGNING_MODE" == stable ]]; then
  printf '%s' "$ANDROID_PREVIEW_KEYSTORE_B64" | base64 -d > "$work/debug.keystore"
else
  # Only an explicitly permitted local/fork preview can use this fallback.
  keytool -genkeypair -keystore "$work/debug.keystore" -storepass android -keypass android -alias androiddebugkey -keyalg RSA -keysize 2048 -validity 3650 -dname 'CN=Drag Engine Preview,O=Development,C=CA'
  ANDROID_PREVIEW_STOREPASS=android ANDROID_PREVIEW_KEYPASS=android
fi
export ANDROID_PREVIEW_STOREPASS ANDROID_PREVIEW_KEYPASS
apk="$out/Drag-Engine-Preview-$abi.apk"
# Do not put an unverified or wrong-signer APK at the deliverable path.
signed="$work/signed.apk"
"$tools/apksigner" sign --ks "$work/debug.keystore" --ks-key-alias "${ANDROID_PREVIEW_KEY_ALIAS:-androiddebugkey}" --ks-pass env:ANDROID_PREVIEW_STOREPASS --key-pass env:ANDROID_PREVIEW_KEYPASS --out "$signed" "$work/aligned.apk"
"$tools/apksigner" verify --verbose --print-certs "$signed" | tee "$work/signature.txt"
verify_android_signer_report "$work/signature.txt" "$ANDROID_SIGNING_MODE"
"$tools/zipalign" -c -P 16 4 "$signed"
cp "$signed" "$apk"
cp "$work/signature.txt" "$out/signature-$abi.txt"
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
