# Native preview verification

Publication is on hold pending real Android phone and Windows tests. These are local development packages. Check target/installer/SHA256SUMS.txt against the files before testing.

## Current build

- Android ARM64, version code 4. APK v2 and v3 signature checks passed with a local preview key. Android 15 emulator checks covered microphone denial and recovery, three setup states, language sync, tap and hold, silence, cancellation, and field restrictions. The version 4 keyboard layout hides the language and keyboard picker keys and adds Backspace, Space, Delete word, Delete sentence, two punctuation rows, Bangla dari and a number row. Emulator taps passed for Backspace, Delete word, Delete sentence, Bangla dari, parentheses, digit and Space. A separate fixture build substituted prerecorded audio for capture. It previewed and inserted Bengali in Setup and English in Android Settings search. The distributable APK contains no fixture audio. A separate editor confirmed normal text input is enabled and number, password, visible password and web password are blocked.
- Linux ARM64. Extracted the Debian package and checked the models. Passed bilingual preview, final transcript, silence, IBus focus cancellation, password guard, F8, F9 and a headless IBus client receiving Bengali once with fixture audio. Linux amd64 passed both languages through the packaged streaming library under QEMU. No physical microphone or graphical desktop session was tested.
- Windows x64. Cross-compiled the release and unit test executables. Tested the NSIS archive and matched its extracted executable and WebView2 loader against build outputs. No Windows runtime test has been performed. The installer is unsigned.
- Shared Rust core. 12 release tests passed, including both languages, stream finalization, cancellation, command processing and invalid input. Mac desktop baseline passed 51 tests and the separate pacing benchmark. Mac live editor permissions still need confirmation. iOS remains outside this pass.

## Release checks on real hardware

Record the OS, hardware model, build checksum, editor and pass or failure for each check. Use non-sensitive test phrases and unsent drafts.

1. Android phone. Install the preview on ARM64. Deny microphone access twice and recover through Settings. Enable the keyboard, switch it on, reopen Murmur, and check setup resumes at the right step. Repeat with larger system text and in landscape.
2. Android phone. Test tap and hold in a notes app and an unsent browser comment. Switch languages twice. Check quiet speech, 60-second limit, incoming audio interruption, app switching, cursor moves, numeric and password exclusion. Verify a single final insertion with no automatic submission.
3. Windows 10 or 11 x64. Run the native Rust tests on Windows with the project models, install under a standard user account and check WebView2 setup. Test the shortcut in Notepad, a browser comment and an Electron composer. Move between fields in one window and between windows during speech. Check no remaining words land in a new field. Verify the history switch survives restart and uninstall works.
4. Linux. Install the matching Debian package on a graphical IBus desktop. Exercise F8, F9 and Escape with a physical microphone in GTK and Chromium. Check preview clears on cancellation and after delivery.
5. On each device, work offline, dictate in both languages, pause before “command next line”, continue with more words, then try “command comma”. Verify later speech survives in single-line and multiline fields with no submission, duplicate or unexpected focus changes.

## Reproduce

- On macOS prepare test models with the Mac build script, then run `cargo test --locked`.
- Run `cargo test --manifest-path native/core/Cargo.toml --release --locked` for the native C boundary.
- Inside a disposable IBus session with python3-gi and gir1.2-ibus-1.0 installed, run `dbus-run-session -- python3 native/linux/test_ime.py`. Test models under Python 3.11 or 3.12 with `python3 native/linux/test_linux.py /opt/murmur tests/sound`. The test uses the standard audioop module removed in Python 3.13.
- On Android test the microphone permission denied and allowed states, cancellation and empty input. In an independent editor, verify a Bengali sentence and an English sentence, switch keyboards and confirm no text is delivered after switching fields. Never ship the audio fixture variant.
- For every target check password exclusion, no insertion after focus changes, repeated press and release, device disconnection, non-ASCII text, and offline operation. Record device, OS, input method, result and residual failures before publishing.

## macOS 0.5.3 insertion check

With Accessibility enabled, open Voice & text → Privacy → Run typing check and leave the temporary editor focused. It should show “Murmur ” before “123” and then close. An exact combined string without the intermediate state does not pass. The check uses the installed writer and a separate Cocoa process. It does not test the microphone, web editors or physical hotkeys.

For the end-to-end path select Dictation and Raw. In a blank editable field with no selection, trigger the configured shortcut and speak a sentence long enough for a stable prefix. Check partial text before stopping, then check for a single final suffix. Repeat with a field switch, a real keyboard edit and a non-sensitive password-field fixture. No subsequent words should reach the new field.
