#!/bin/sh
# Builds target/installer/Murmur-Setup.exe for 64-bit Windows 10 and 11, on a Mac
# or Linux with mingw-w64 and makensis.
set -eu
cd "$(dirname "$0")/../.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
linker=x86_64-w64-mingw32-gcc
if "$linker" --version | grep -qi clang; then linker="$PWD/installer/windows/llvm-link.sh"; fi
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="$linker" \
  cargo build --release --locked --target x86_64-pc-windows-gnu
imports=$(x86_64-w64-mingw32-objdump -p target/x86_64-pc-windows-gnu/release/murmur.exe)
if printf '%s\n' "$imports" | grep -Ei 'DLL Name: (libunwind|libgcc_s|libwinpthread).*dll'; then
  echo "Unexpected runtime DLL dependency" >&2
  exit 1
fi
mkdir -p target/installer
# Opens Edge's page in the window; Microsoft lets everyone pass it on.
loader=$(ls -t target/x86_64-pc-windows-gnu/release/build/webview2-com-sys-*/out/x64/WebView2Loader.dll | head -n 1)
cp "$loader" target/x86_64-pc-windows-gnu/release/
makensis -V2 -DVERSION="$version" installer/windows/murmur.nsi
ls -l target/installer/Murmur-Setup.exe
shasum -a 256 target/installer/Murmur-Setup.exe
