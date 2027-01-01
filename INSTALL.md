# Murmur • Native previews

These are preview packages. Windows was tested under Wine. Native Windows validation remains open. Linux was tested headlessly and Android on a virtual device. The iPhone project has no installable binary yet. Avoid sensitive dictation during testing. The microphone and input method have access to sensitive content.

## Android • 64-bit ARM, Android 8 or later

1. Transfer **Murmur-preview.apk** to an ARM64 device. This is a locally debug-signed build. Check its SHA-256 against the provided list. Android may ask you to allow your chosen file manager to install this APK. Revoke that permission after testing.
2. Open Murmur. The setup screen shows three steps with live status: **Allow the microphone**, **Enable the keyboard**, and **Try dictation**. Complete the visible step and return to Murmur. Completed steps are skipped. If microphone access was denied for good, the button opens the phone's app settings instead.
3. Choose the dictation language with the **English / বাংলা** switch on the setup screen. Murmur keeps this choice for the keyboard.
4. Tap the **Try it here** field, open the keyboard picker and select Murmur. The keyboard shows a status line, a live wave, and a round **Speak** key with **Backspace** and **Space** beside it. Tap **Speak**, then **Stop** to finish. Or hold **Speak** for at least 300 ms and release. The timer shows the length of the recording. Each recording stops at 60 seconds. Stable words appear directly in the field. Stop to finish the last phrase. Below the microphone are **Delete word** and **Delete sentence** keys, then two rows of punctuation (including Bangla dari) and a number row. Choose the language on the setup screen; the keyboard has no language switch or keyboard picker key.
5. Moving the cursor or leaving the field cancels a pending result. Password and numeric fields are excluded. To remove, switch to your original keyboard and uninstall Murmur.

Build from source with Rust 2024, the aarch64-linux-android Rust target, JDK 17, Android SDK platform 36, build-tools 36.0.0 and NDK 27.2.12479018. Set ANDROID_HOME to the SDK root and JAVA_HOME to the JDK. Put the JDK bin directory on PATH. Run `sh native/android/build.sh`. It generates a local debug key under target/ and writes target/installer/Murmur-preview.apk. Do not distribute that key or use it for a production release.

## Linux • Debian / Ubuntu with IBus

1. Check `dpkg --print-architecture`. Choose **murmur-amd64.deb** for Intel/AMD x86-64 or **murmur-arm64.deb** for ARM64. Open it in the graphical package installer. It requires IBus, Python 3 with GObject bindings, ALSA utilities and glibc 2.31 or later. This preview does not support Fcitx directly.
2. The install prints three short steps. Sign out and back in, or run `ibus restart`. In Settings → Keyboard → Input Sources, add **Murmur Voice** under Bengali. Select it in a text field. Some desktops require selecting IBus as the input method first.
3. Bengali is the default. Press **F9** to change languages. Murmur remembers the last language in `~/.config/murmur/voice.ini`. Hold **F8** while speaking. Stable words go directly into the IBus client. Release to finish. Press **Escape** to cancel. Recording stops after 60 seconds. The default ALSA capture device must be available to arecord. Both language models load once and stay in memory, so later dictation starts faster.
4. Switch input sources and remove the murmur-ibus package through the package manager to uninstall.

To build on Debian with Rust 2024 and dpkg-deb, run `sh native/linux/package.sh` from the repository root. The output is under target/installer.

## Voice commands on Android and Linux

Select English or Bengali before recording. Pause briefly, say “command new line” or “command comma”, then continue. A single-line Android field gets a space for a line break. An editor may ignore formatting it cannot display. Use the on-screen stop button or release the shortcut to end capture. Short phrases or slow devices may wait until release. Cancel and spoken edits cannot retract words already inserted. They do not launch other apps, store dictation history or offer the full desktop command editor.

## Windows • x64

The installer is unsigned. Check the hash and publisher trust before running **Murmur-Setup.exe**. Keep Windows security protections enabled. The installer targets the current user and shows the license. If Microsoft Edge WebView2 Runtime is missing, it offers the Microsoft download page; speaking in other apps works without it. If blocked by policy, wait for a signed build.

On first launch, Murmur opens its setup guide. Allow microphone access for desktop apps. Select Bengali or English. In Notepad, click a text field, hold **Right Ctrl** while speaking and release to insert. Words appear while you speak, and the rest arrives after release. Keep the same field focused. Do not test with elevated or sensitive windows. Existing preferences take priority. If the shortcut conflicts, choose another in Settings. Remove via Installed apps.

For a source build on a Mac or Linux host, use the Rust x86_64-pc-windows-gnu target, MinGW-w64 with windres, NSIS, and shasum. Run `sh installer/windows/build.sh`. The Windows preview installer bundles both languages and WebView2Loader.dll. WebView2 Runtime is a separate requirement.

## iPhone • source only

Apple does not expose the microphone to third-party keyboard extensions. This prototype records in the containing app, then uses the keyboard for one explicit insertion. It is not a live microphone inside the keyboard.

1. Use full Xcode with the iOS 17 or newer SDK and a development team that can sign both targets with the same App Group.
2. With the aarch64-apple-ios Rust target available, run `cargo rustc --manifest-path native/core/Cargo.toml --release --locked --target aarch64-apple-ios --crate-type staticlib` from the repository root.
3. Open native/ios/Murmur.xcodeproj. Set MURMUR_ID to a unique reverse-domain identifier. Configure your team and register the corresponding group identifier from MURMUR_GROUP for both targets. Build the Murmur scheme to an iPhone. The existing Rust library target is for devices, not Simulator. After editing project.yml, regenerate with XcodeGen inside native/ios.
4. Add the Murmur keyboard in Settings → General → Keyboard → Keyboards. Full Access enables the shared container and also grants broader keyboard capabilities. Enable it only for a build you trust. Record in Murmur, stop, review, then tap **Send to keyboard**. Choose Murmur in the destination field and tap **Insert transcript** within five minutes. Protected fields and apps that prohibit third-party keyboards are excluded.

The new unbuilt app source captures audio in memory. The shared transcript is written only after explicit handoff. It is consumed on insertion. The keyboard refuses stale handoffs after five minutes. An unread file may remain until the next access or Clear. No background microphone is required.

## macOS 13 or later

1. Select arm64 on Apple silicon or x86_64 on Intel. Full includes both languages and auto-detection. bn includes Bengali and en includes the English language pack. Existing user models and language choices are preserved. Use the full package if upgrading or using automatic detection.
2. Quit any running Murmur. Extract the ZIP into a separate folder. Keep your existing app as a backup. Open the extracted Murmur.app. These local signatures have no Developer ID or notarization. If blocked, keep protections enabled and build from trusted local sources.
3. Allow Microphone. For typing outside Murmur, allow the new app in Privacy & Security → Accessibility and reopen it. Use Setup, select an installed language and a microphone, then try a quiet sentence. With an empty selection in a normal text field, hold Right Option, speak, then release. If focus changes, check Murmur before retrying. Settings → Voice & text controls privacy, styles and commands.
4. Build locally with Rust and Apple command line tools. Run `cargo build --locked --release` then `sh installer/mac/preview.sh`. Cross-build Intel with the x86_64-apple-darwin Rust target and `cargo build --locked --release --target x86_64-apple-darwin`, then `sh installer/mac/preview.sh target/x86_64-apple-darwin/release/murmur`. Archives appear under target/installer. For offline Cargo builds pre-cache dependencies and add --offline.

## Integrity

Check SHA256SUMS.txt beside the downloads. Use `shasum -a 256 -c SHA256SUMS.txt` with the complete set, or compare one archive with its listed hash. PowerShell provides Get-FileHash. Checksums verify the files against this local set. They do not establish publisher identity.
