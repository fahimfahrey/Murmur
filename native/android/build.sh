#!/bin/sh
set -eu
cd "$(dirname "$0")"
sdk=${ANDROID_HOME:?Set ANDROID_HOME}
bt=$sdk/build-tools/36.0.0
jar=$sdk/platforms/android-36/android.jar
ndk=$sdk/ndk/27.2.12479018
case $(uname -s) in Darwin) host=darwin-x86_64;;Linux) host=linux-x86_64;;esac
out=$(mktemp -d "${TMPDIR:-/tmp}/murmur.XXXXXX")
mkdir -p ../../target/installer
mkdir -p "$out/classes" "$out/assets" "$out/lib/arm64-v8a"
cargo rustc --manifest-path ../core/Cargo.toml --release --locked --target aarch64-linux-android --crate-type staticlib
"$ndk/toolchains/llvm/prebuilt/$host/bin/aarch64-linux-android26-clang" -shared -fPIC -Wl,-z,max-page-size=16384 -Wl,--no-undefined -o "$out/lib/arm64-v8a/libvoice.so" bridge.c ../core/target/aarch64-linux-android/release/libmurmur_core.a -landroid -ldl -lm -llog
cp licenses/*.txt "$out/assets/"
cp ../ios/App/NotoSerifBengali.ttf ../../assets/Noto-OFL.txt "$out/assets/"
cp ../../models/bn.tzf ../../models/en-ru-uk.tzf ../../models/silero_vad.onnx ../../LICENSE ../../THIRD-PARTY-NOTICES.md "$out/assets/"
"$bt/aapt2" compile --dir res -o "$out/res.zip"
"$bt/aapt2" link -I "$jar" --manifest AndroidManifest.xml --java "$out/gen" -A "$out/assets" -0 tzf -0 onnx -o "$out/app.apk" "$out/res.zip"
javac --release 11 -encoding UTF-8 -cp "$jar" -d "$out/classes" "$out/gen/local/murmur/voice/R.java" java/*.java
"$bt/d8" --lib "$jar" --min-api 26 --output "$out" "$out"/classes/local/murmur/voice/*.class
(cd "$out" && zip -q -0 app.apk classes.dex lib/arm64-v8a/libvoice.so)
"$bt/zipalign" -P 16 -f 4 "$out/app.apk" "$out/aligned.apk"
ks=../../target/murmur-preview.jks
if ! test -f "$ks"; then
 keytool -genkeypair -keystore "$ks" -alias androiddebugkey -keyalg RSA -keysize 2048 -validity 365 -storepass android -keypass android -dname "CN=Android Debug,O=Murmur Preview,C=BD"
fi
apk=${MURMUR_APK:-../../target/installer/Murmur-preview.apk}
"$bt/apksigner" sign --ks "$ks" --ks-pass pass:android --out "$apk" "$out/aligned.apk"
"$bt/apksigner" verify --verbose "$apk"
