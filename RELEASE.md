## Murmur 0.5.5 preview

Offline voice typing in Bengali and English. Pick the file for your device and verify it against SHA256SUMS.txt.

- **Windows x64** — Use Murmur-Setup.exe. This fixes a missing runtime DLL in the 0.5.4 installer. Install over the previous version with Murmur closed. WebView2 is required for the window.
- **Android ARM64** — Install Murmur-preview.apk. Choose your language in Setup, then tap or hold the microphone. Stable words now go directly into ordinary text fields. The editing, punctuation and number rows remain available between recordings.
- **Linux** — Use murmur-amd64.deb or murmur-arm64.deb. Enable Murmur Voice in IBus. Hold F8 to dictate, F9 switches language and Escape stops capture. Stable words now go directly to the focused IBus client.
- **Apple silicon Mac** — Unzip Murmur-arm64-full.zip. Allow Microphone and Accessibility for external typing. This build includes a fix for repeated words at sentence boundaries.

### Before testing

Use a non-sensitive draft. Previously inserted words remain if you cancel. Short phrases or slower devices may produce text only after release. Single-line fields may flatten line breaks. Android and Linux do not offer desktop transcript history, custom commands or app launching.

These are development builds. Windows is unsigned, the APK uses a local preview key and the Mac app is ad-hoc signed and not notarized. Keep system security protections enabled.

Windows was tested under Wine, including installation and both speech samples. Native Windows WebView2, live microphone and shortcut behavior remain unverified. Linux testing used a headless ARM64 VM and x64 emulation. Android testing used an emulator and prerecorded audio in a separate test build. See [install steps](https://github.com/fahimfahrey/Murmur/blob/v0.5.5/INSTALL.md) and [verification notes](https://github.com/fahimfahrey/Murmur/blob/v0.5.5/TESTING.md).
