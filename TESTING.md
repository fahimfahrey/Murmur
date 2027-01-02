# Murmur 0.5.5 preview verification

Use SHA256SUMS.txt from the same release. Test with non-sensitive drafts. A passing compatibility test does not establish support for every editor.

## Local results

- Windows x64 under Wine 11 on Apple silicon. The previous build imported libunwind.dll without shipping it. The new build statically links the unwind runtime. 44 Windows tests passed and one pacing benchmark was skipped. Verified the NSIS archive and extracted EXE and WebView2 loader. Silent installation succeeded. The installed executable matched the build and transcribed both supplied WAV files. Native Windows 10/11 GUI, microphone, focus tracking and WebView2 still require testing.
- Android 15 ARM64 emulator. Version code 5. Preview APK v2 and v3 signatures verified. Exercised editing keys, punctuation, numbers, space, silence and hold/release. A separate fixture build replaced the microphone input with recordings. Bengali appeared in the setup field during capture and English appeared in Android Settings search before recording ended. The distributed APK does not include test audio.
- Linux ARM64. Extracted Debian packages and verified model files. Checked both languages, silence, F8, F9, password exclusion and focus cancellation. A headless IBus client received 13 commits from a prerecorded Bengali clip. Linux x64 under QEMU returned both transcripts. English streamed during input. Bengali completed at the end under emulation. TinyASR can reduce streaming when decoding falls behind.
- macOS ARM64. 52 desktop tests passed, one pacing benchmark skipped. Verified the ad-hoc signature, ZIP integrity and both languages from the built bundle. The installed Mac app was not replaced during this pass.
- Shared native core. 15 release tests passed. Boundary tests cover partial retraction and repeated words. Desktop and native input methods share the append-only delivery cursor.

## Release checks on real hardware

Record the OS, hardware model, build checksum, editor and pass or failure for each check. Use non-sensitive test phrases and unsent drafts.

1. Android phone. Install the preview on ARM64. Deny microphone access twice and recover through Settings. Enable the keyboard, switch it on, reopen Murmur, and check setup resumes at the right step. Repeat with larger system text and in landscape.
2. Android phone. Test tap and hold in a notes app and an unsent browser comment. Switch languages twice. Check quiet speech, 60-second limit, incoming audio interruption, app switching, cursor moves, numeric and password exclusion. Verify incremental insertion with no repetition or automatic submission.
3. Windows 10 or 11 x64. Run the native Rust tests on Windows with the project models, install under a standard user account and check WebView2 setup. Test the shortcut in Notepad, a browser comment and an Electron composer. Move between fields in one window and between windows during speech. Check no remaining words land in a new field. Verify the history switch survives restart and uninstall works.
4. Linux. Install the matching Debian package on a graphical IBus desktop. Exercise F8, F9 and Escape with a physical microphone in GTK and Chromium. Verify no more text arrives after cancellation or focus loss.
5. On each device, work offline, dictate in both languages, pause before “command next line”, continue with more words, then try “command comma”. Verify later speech survives in single-line and multiline fields with no submission, duplicate or unexpected focus changes.

## Reproduce

- On macOS prepare test models with the Mac build script, then run `cargo test --locked`.
- Run `cargo test --manifest-path native/core/Cargo.toml --release --locked` for the native C boundary.
- Inside a disposable IBus session with python3-gi and gir1.2-ibus-1.0 installed, run `dbus-run-session -- python3 native/linux/test_ime.py`. Test models under Python 3.11 or 3.12 with `python3 native/linux/test_linux.py /opt/murmur tests/sound`. The test uses the standard audioop module removed in Python 3.13.
- On Android test the microphone permission denied and allowed states, cancellation and empty input. In an independent editor, verify a Bengali sentence and an English sentence, switch keyboards and confirm no text is delivered after switching fields. Never ship the audio fixture variant.
- For every target check password exclusion, no insertion after focus changes, repeated press and release, device disconnection, non-ASCII text, and offline operation. Record device, OS, input method, result and residual failures before publishing.

## macOS 0.5.5 insertion check

With Accessibility enabled, open Voice & text → Privacy → Run typing check and leave the temporary editor focused. It should show “Murmur ” before “123” and then close. An exact combined string without the intermediate state does not pass. The check uses the installed writer and a separate Cocoa process. It does not test the microphone, web editors or physical hotkeys.

For the end-to-end path select Dictation and Raw. In a blank editable field with no selection, trigger the configured shortcut and speak a sentence long enough for a stable prefix. Check partial text before stopping, then check for a single final suffix. Repeat with a field switch, a real keyboard edit and a non-sensitive password-field fixture. No subsequent words should reach the new field.

### Android keyboard 0.5.6
- In Setup's test field tap English, Shift, h, i. Expect Hi. Double-tap Shift for caps lock. Tap it again to release.
- Select Avro and type ami. Expect আমি. Backspace and retype i. Finish with space, then type bangla and expect বাংলা. Move the cursor before typing a second word and check that the first stays intact.
- Select Probhat and type the keys corresponding to b, a, Shift+l, l, a on QWERTY. Expect বাংলা. Hold the first or last digit for ZWJ or ZWNJ. Shift and hold the last digit for ॥.
- Swipe in either direction to toggle symbols and the last letter layout. Check a short drag never changes layouts. Try all digits, punctuation, delete word and delete sentence.
- Use Return in a multiline field. Use Search in Android Settings, and check an ordinary text field declines Search without submitting.
- In Theme long-press a swatch and drag to Waveform, select Mic circle and adjust RGB. Apply, reopen and check persistence. Cancel other changes. Select Jade to restore default colors.
- Under Size change row height, width, mic dimensions, symbol, wave height, text and spacing. Apply. Check navigation bar clearance after rotation. Reset then Apply.
- With microphone permission denied, verify ordinary text entry. Re-enable permission and test tap/hold speech, focus loss and cancellation. Password and numeric fields stay blocked.
