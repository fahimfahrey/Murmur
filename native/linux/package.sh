#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
case "${1:-$(uname -m)}" in
  x86_64) arch=amd64; triple=x86_64-unknown-linux-gnu;;
  aarch64) arch=arm64; triple=aarch64-unknown-linux-gnu;;
  *) echo 'Expected x86_64 or aarch64' >&2; exit 2;;
esac
cargo rustc --release --locked --manifest-path native/core/Cargo.toml --target "$triple" --crate-type cdylib
mkdir -p target/installer
stage=$(mktemp -d target/murmur-deb.XXXXXX)
dest=$stage/opt/murmur
mkdir -p "$dest/models" "$stage/usr/share/ibus/component" "$stage/usr/share/doc/murmur-ibus" "$stage/DEBIAN"
cp native/linux/engine.py native/linux/speech.py "native/core/target/$triple/release/libmurmur_core.so" assets/icon.png LICENSE THIRD-PARTY-NOTICES.md "$dest/"
cp native/linux/murmur.xml "$stage/usr/share/ibus/component/"
cp native/linux/README.md native/linux/control "$stage/usr/share/doc/murmur-ibus/"
cp native/linux/postinst "$stage/DEBIAN/postinst"
chmod 755 "$stage/DEBIAN/postinst"
cp models/bn.tzf models/en-ru-uk.tzf models/silero_vad.onnx "$dest/models/"
sed "s/Architecture: arm64/Architecture: $arch/" native/linux/control > "$stage/DEBIAN/control"
dpkg-deb --root-owner-group -Zgzip -z3 --build "$stage" "target/installer/murmur-$arch.deb"
ls -l "target/installer/murmur-$arch.deb"
