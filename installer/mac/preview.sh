#!/bin/sh
# Produce separate, locally signed archives without moving the installed app.
set -eu
cd "$(dirname "$0")/../.."
shasum -a 256 -c models.sha256
bin=${1:-target/release/murmur}
arch=$(lipo -archs "$bin")
case "$arch" in arm64|x86_64) ;; *) echo "Expected one Mac architecture" >&2; exit 1;; esac
mkdir -p target/installer
stage=$(mktemp -d target/preview.XXXXXX)
mkdir "$stage/Murmur.iconset"
for n in 16 32 128 256 512; do
 for scale in 1 2; do
  suffix=""; if [ "$scale" = 2 ]; then suffix="@2x"; fi
  size=$((n*scale))
  out="$stage/Murmur.iconset/icon_${n}x${n}$suffix.png"
  if command -v magick >/dev/null; then
   magick assets/icon.png -resize "${size}x${size}" -strip +dither -colors 256 "PNG8:$out"
  else
   sips -z "$size" "$size" assets/icon.png --out "$out" >/dev/null
  fi
 done
done
iconutil -c icns "$stage/Murmur.iconset" -o "$stage/MurmurWave.icns"
for edition in full bn en; do
 app="$stage/$edition/Murmur.app"
 inside="$app/Contents"
 res="$inside/Resources"
 mkdir -p "$inside/MacOS" "$res/languages"
 cp "$bin" "$inside/MacOS/murmur"
 sed 's/@VERSION@/0.5.5/g' installer/mac/Info.plist >"$inside/Info.plist"
 cp "$stage/MurmurWave.icns" assets/menu*.png assets/Noto-OFL.txt LICENSE THIRD-PARTY-NOTICES.md "$res/"
 case "$edition" in
 full) cp models/* "$res/languages/" ;;
 bn) cp models/bn.tzf models/silero_vad.onnx "$res/languages/" ;;
 en) cp models/en-ru-uk.tzf models/silero_vad.onnx "$res/languages/" ;;
 esac
 codesign --force --timestamp=none --sign - "$app"
 codesign --verify --deep --strict "$app"
 archive="target/installer/Murmur-$arch-$edition.zip"
 ditto -c -k --norsrc --keepParent "$app" "$archive"
 unzip -tq "$archive"
 printf '%s %s\n' "$archive" "$app"
done
