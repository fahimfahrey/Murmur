#!/bin/sh
# Test-only harness. No dependency resolution, release signing or bundle output.
set -eu
cd "$(dirname "$0")"
: "${KIDOZ_DEPS:?Point to the pinned dependencies directory}"
: "${MURMUR_BASE_APK:?Supply a current local preview APK for the voice assets and native library}"
: "${ANDROID_HOME:?Set Android SDK path}"
checks=$PWD/dependencies.sha256
(cd "$KIDOZ_DEPS" && shasum -a 256 -c "$checks")
bt=$ANDROID_HOME/build-tools/36.0.0
jar=$ANDROID_HOME/platforms/android-36/android.jar
out=$(mktemp -d "${TMPDIR:-/tmp}/murmur-sample.XXXXXXXX")
mkdir -p "$out/classes" "$out/lib" "$out/res/values" ../../../target/kidoz-test
unzip -qo "$MURMUR_BASE_APK" 'assets/*' 'lib/arm64-v8a/libvoice.so' -d "$out"
cp -R ../res/. "$out/res"
unzip -p "$KIDOZ_DEPS/kpadplayer.aar" res/values/values.xml > "$out/res/values/player.xml"
for name in kidoz kpadplayer; do
    unzip -p "$KIDOZ_DEPS/$name.aar" classes.jar > "$out/lib/$name.jar"
done
for name in kotlin-stdlib kotlin-stdlib-jdk7 kotlin-stdlib-jdk8 annotations; do
    cp "$KIDOZ_DEPS/$name.jar" "$out/lib/"
done
python3 - "$out" "$KIDOZ_DEPS" <<'PY'
import sys,zipfile,pathlib,xml.etree.ElementTree as ET
out,deps=map(pathlib.Path,sys.argv[1:])
ns='http://schemas.android.com/apk/res/android'
ET.register_namespace('android',ns)
a='{'+ns+'}'
tree=ET.parse('../AndroidManifest.xml')
root=tree.getroot()
app=root.find('application')
app.set(a+'testOnly','true')
app.set(a+'label','Murmur · Kidoz TEST')
app.find("activity[@"+a+"name='.Setup']").set(a+'name','.SampleSetup')
# The unchanged keyboard opens Setup explicitly for permission recovery.
ET.SubElement(app,'activity',{a+'name':'.Setup',a+'exported':'false'})
# These two pinned AAR manifests contain only permissions and one activity.
for name in ('kidoz','kpadplayer'):
    with zipfile.ZipFile(deps/(name+'.aar')) as z:
        m=ET.fromstring(z.read('AndroidManifest.xml'))
    for perm in m.findall('uses-permission'):
        root.insert(0,perm)
    for child in m.findall('application/*'):
        app.append(child)
tree.write(out/'AndroidManifest.xml',encoding='utf-8')
p=out/'res/xml/keyboard.xml'
p.write_text(p.read_text().replace('voice.Setup','voice.SampleSetup'))
(out/'assets/privacy.txt').write_text('Internal Kidoz sample build only. Advertising SDK included. Network activity may transmit IP-derived location, ad interactions and diagnostics. No production use.')
PY
"$bt/aapt2" compile --dir "$out/res" -o "$out/res.zip"
"$bt/aapt2" link -I "$jar" --manifest "$out/AndroidManifest.xml" --rename-manifest-package com.fahimfahrey.murmur.kidoztest --extra-packages com.kpadplayer --java "$out/gen" -A "$out/assets" -0 tzf -0 onnx -o "$out/app.apk" "$out/res.zip"
javac --release 11 -encoding UTF-8 -cp "$jar:$out/lib/*" -d "$out/classes" "$out/gen/local/murmur/voice/R.java" "$out/gen/com/kpadplayer/R.java" ../java/*.java SampleSetup.java
"$bt/d8" --lib "$jar" --min-api 26 --output "$out" "$out"/classes/local/murmur/voice/*.class "$out"/classes/com/kpadplayer/*.class "$out"/lib/*.jar
(cd "$out" && zip -q -0 app.apk classes*.dex lib/arm64-v8a/libvoice.so)
"$bt/zipalign" -P 16 -f 4 "$out/app.apk" "$out/aligned.apk"
"$bt/apksigner" sign --ks ../../../target/murmur-preview.jks --ks-pass pass:android --out ../../../target/kidoz-test/sample.apk "$out/aligned.apk"
