#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
shasum -a 256 -c models.sha256
mkdir -p target/languages
cp models/* target/languages/
cargo build --release --locked
stage=$(mktemp -d target/package.XXXXXX)
app=$stage/Murmur.app
inside=$app/Contents
mkdir -p "$inside/MacOS" "$inside/Resources/languages" "$stage/Murmur.iconset"
cp target/release/murmur "$inside/MacOS/"
sed 's/@VERSION@/0.5.5/g' installer/mac/Info.plist >"$inside/Info.plist"
cp models/* "$inside/Resources/languages/"
cp assets/menu*.png assets/Noto-OFL.txt LICENSE THIRD-PARTY-NOTICES.md "$inside/Resources/"
for size in 16 32 128 256 512; do
 double=$((size*2))
 sips -z $size $size assets/icon.png --out "$stage/Murmur.iconset/icon_${size}x${size}.png" >/dev/null
 sips -z $double $double assets/icon.png --out "$stage/Murmur.iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$stage/Murmur.iconset" -o "$inside/Resources/MurmurWave.icns"
codesign --force --timestamp=none --sign - "$app"
codesign --verify --deep --strict "$app"
if test -e Murmur.app; then mv Murmur.app "$stage/previous.app"; fi
mv "$app" Murmur.app
