# Murmur handoff

Independent Apple silicon project derived from Bolo 0b47580. The bundle ID local.faahmeey.murmur and data directory are separate. No login item is enabled by setup.

- src/worker.rs adds per-session gain with a 16× ceiling. src/engine.rs tests attenuated streaming speech in English and Bengali.
- src/app.rs and src/settings.rs use a 115 ms hold and Right Option by default. src/system/mac.rs and mac/hot.rs handle modifier fallback, key release and final-only external delivery. mac/write.rs checks the foreground process, secure input and Accessibility during typing.
- src/page.html and page.rs implement a three-step guide. Setup completion is persisted. Noto Serif Bengali from Fontsource 5.3.1 is embedded under OFL.
- installer/mac/build.sh creates the local app. models.sha256 covers the four decompressed files originally verified against the compressed hashes in src/languages.rs.

Desktop tests passed. Native debug window transcribed a prerecorded English sample in an isolated data folder. A browser simulation exercised setup and permission transitions at 760 × 480. The Mac blocked the native writing test because Accessibility was unavailable. Actual microphone levels, physical shortcut handling and external field insertion still require an interactive check on this Mac. Other languages and Windows were not tested.

## 0.5.1
New Murmur waveform and dot SVG mark, macOS icons, small template variants, onboarding and window marks, and Windows resources. The modifier handler now uses event key codes for generic Option flags, a brief polling grace period, and both session and HID state. The selected shortcut can start local transcription without Accessibility. External typing still requires permission. The writer tries AXSelectedText before targeting Unicode events at the original process. The native editing path and physical microphone remain unverified. All 34 desktop tests passed, including timed Bengali fixture capture under simulated Right Option and exactly one final delivery decision.

## Native previews

The new native/core Rust ABI uses the shared gain implementation in src/gain.rs and the same offline speech models. Android is a voice input method. Linux uses an IBus engine. The Windows desktop build adds local model seeding, Right Ctrl and guarded final delivery. On iOS, recording happens in the app and insertion uses a keyboard extension via an App Group. See INSTALL.md and TESTING.md. Keep distribution on hold until the outstanding Windows, iOS and physical device checks pass. Do not publish debug signing material, build caches, test fixture apps or toolchains.

## 2027 preview update

REPORT.md supersedes prior size, delivery, download and test notes. Mac raw input uses AXSelectedText with focus and cursor checks. The JSON profile and worker operate locally. Native Android hold/release and iOS memory capture were added. Tests, packaging, blocked Accessibility and outstanding device work are in REPORT.md and TESTING.md. No GitHub publication. Keep prior installed builds separate from the preview.

## Mac 0.5.2
Installed locally in Murmur.app on Apple silicon. Capture now uses a bounded queue of 20 ms packets, distinguishes transient errors and attempts one device restart. The Mac writer keeps AX checks and defers unsupported selection writes to a PID-targeted Unicode path for verified focused text controls after release. No replay of ambiguous edits. Voice & text now provides tabbed controls and a dictionary/command editor. Optional --report-access prints permission booleans at launch. First installed launch reported both false. Debug 44 passed and release 43 passed, each excluding one timing benchmark. Both packaged speech fixtures passed. Browser UI test used a mocked bridge. Physical microphone and cross-editor typing await grants and user testing. Previous archived downloads and REPORT.md describe 0.5.1.

## 2027 platform pass

Android: Setup.java and VoiceKeyboard.java were redesigned with vector icons, the launcher adaptive icon, a Waveform view, a test field, live timer, hold/tap feedback, language stored in SharedPreferences, permission recovery and Android 15 inset padding. Linux: speech.py caches models and library and preloads; engine.py remembers the language and shows clearer states; package.sh adds postinst steps, docs and Recommends. Windows: frame streams deltas like the Mac, write.rs reuses one COM password checker, and actions open calculator, settings, files and HTTPS links; installer shows the license and offers the WebView2 page. page.html uses Windows wording for the guide and command editor. Verified on this Mac: desktop tests 46 passed, Windows `cargo check` passed, Python/shell/XML/JS syntax checks passed. Not verified here: no JDK/Android SDK/NDK, MinGW linker, NSIS or dpkg-deb, so packages were not rebuilt and no device runs were made.

## Mac 0.5.3 • External typing

Installed in ~/Projects/Murmur/Murmur.app. The system-wide focused element and application AX fallback are checked against the originating PID. A brief accessibility-tree retry handles late web editors. Session epochs discard canceled work. Editors exposing a read-only AXSelectedText can receive stable Unicode deltas as they arrive, without clipboard changes. Unsupported selections, secure inputs and uncertain edits stop insertion. Preserve the specific error instead of inferring a window change. Smart and command modes still finalize before delivery.

Run Settings → Voice & text → Privacy → Run typing check. The isolated Cocoa child must receive two successive updates before it can report success. The test never uses a user document. The diagnostic launch option --check-insertion runs the same check. Initial installed launch reported both permissions false. App settings were left on Right Option toggle, Raw and Dictation.

## 0.5.3 editor and platform verification

- Preserved Chromium accessibility activation and Unicode typing in src/system/mac/write.rs. Check the focused element and secure subrole per grapheme. Reuse a UTF-16 buffer, skip unnecessary attribute reads and shorten artificial key delays. Stop after an accepted but unconfirmed accessibility write to avoid replay. Web caret positions may lag, so moving the cursor within the same editor is still a manual test.
- src/rules.rs and src/worker.rs block partial output after pause, stop or cancel and cover all three states. Mac desktop 47 passed, one ignored. Core 4 passed. Signed locally and tested both fixture languages from the Mac bundle. Existing installed app untouched.
- Android Setup and VoiceKeyboard synchronize language changes while open. Setup scrolls the test field above the IME. Package Noto Serif Bengali with its license. Android 15 ARM64 emulator passed both directions, field visibility and silent hold/release. Check live speech on a physical phone.
- Linux speech.py uses native/core murmur_local to cache parsed models per language. Median warm Bengali fixture decode on ARM64 VM fell from 295.5 to 184.9 ms (three runs each). Both Debian packages extracted. ARM64 IBus received Bengali from fixture audio. English and Bengali decoded on emulated amd64.
- Windows x64 release and test executables cross-compiled. Run the installer and verify dictation on Windows. Also retest the optimized Mac app in Codex, ChatGPT and a browser comment box, with focus changes, password fields and long Bengali dictation. Never send the test draft.

## Mac streaming and history update

Replaced the local app in place. New installs save locally by default. Existing profiles retain their setting. History off skips the store and history event, including interrupted sessions. Settings is immediate. README describes local storage.

Mac writer uses literal breaks for native multiline insertion, Unicode separators for rich key delivery and spaces for single-line inputs. Avoid Return and Tab shortcuts. After punctuation changes rebase the stream without rewriting previous text. Hybrid supports next line and trailing speech. Worker skips unchanged previews and Mixed reuses the audio buffer.

51 regression tests passed. Additional Hybrid hold-to-talk test passed. English and Bengali bundle samples and model checks passed. At launch both grants were unavailable. Check external editors after granting access. Test line breaks, a paragraph, punctuation followed by more speech and existing history after switching off.

## Android, Linux and Windows preview pass

No GitHub publication until physical phone and Windows testing. See TESTING.md for exact coverage and pending checks. Updated setup, keyboard and JNI bridge in native/android, shared streaming session and hybrid text command processing in native/core, incremental IBus preview and focus guards in native/linux and focused UI Automation element tracking and layout handling in src/system/windows. All deliverable packages and checksums are in target/installer. Use the project APK only, never a fixture build. No release signing credentials were generated.

## 0.5.5 preview

Supersedes the earlier publication hold. Android and Linux deliver stable words to the active field using native/core incremental mode. Keep the delivery cursor across transient sentence retractions. Windows now links the LLVM unwind runtime statically. The desktop, Android and Linux packages are aligned at 0.5.5. See TESTING.md for coverage, including the Wine and emulation limits. Native Windows, physical phone and graphical Linux checks remain open.

## Android 0.5.6 local keyboard build

VoiceKeyboard, SwipePanel, Palette, ThemeEditor, SizeEditor, Setup, Android bridge and native/core now support typed input and local appearance settings. The Android-only dependency rupantor supplies Avro phonetics. Voice language stays independent. No Ridmik source or dictionary is bundled. Check native/android/licenses and THIRD-PARTY-NOTICES.md for attribution.

Use MURMUR_APK="$PWD/target/installer/Murmur-0.5.6.apk" sh native/android/build.sh to keep the old release artifact intact. The APK is locally signed. Android-only preview approved for publication.

Android 15 ARM64 emulator checks included Settings search, English Shift, Probhat, Avro composition and correction, word deletion, space, multiline return, both swipe directions, theme drag and drop, RGB sliders, size adjustments and reset, and mic start/stop. Tested compact and standard portrait plus landscape during iteration. Shared core tests passed (15). Outstanding checks include physical hardware, varied editor composing-span handling and direct Ridmik comparisons.

Waveform follow-up: VoiceKeyboard, ThemeEditor and SizeEditor use one mirrored Waveform with a mic-width gap. Android 15 emulator verified idle, recording and both previews. APK v2/v3 signing passed.

## Play Android 1.0.0 (7)
The Play build uses PLAY_BUNDLE=1 BUNDLETOOL=/absolute/path/to/bundletool.jar sh native/android/build.sh with JDK 17, Android SDK 36 and bundletool 1.18.3. It generates an unsigned AAB. The separately signed candidate is target/play/Murmur-1.0.0.aab. Package com.fahimfahrey.murmur is independent of the preview, with Java namespace retained for JNI. Use the existing upload key for updates. Increase the Play version code for each new upload.
Verified model hashes against TelegramMessenger/TinyASR at 688bb321efd4609a4ff1378647faba0a6ce4e48e, ELF alignment, bundletool validation, signing and Android 15 emulator setup, in-app privacy, Avro and mic UI from a test-signed universal APK. Store assets and copy are in target/play. Still needed: public privacy URL, user declarations, Play-delivered device tests and submission.
