# Murmur

Offline dictation with TinyASR. Adapted from Bolo at 0b47580 by Ferdous Mikdad under the MIT license. The Mac app is joined by native Windows, Linux IBus and Android keyboard previews and an iPhone companion app project.

See [installation and builds](INSTALL.md) and [test coverage](TESTING.md). The platform previews are not a production release.

## Platform differences

Windows shares the desktop settings and streams stable words. Android previews speech on its keyboard. Linux previews through IBus in editors that support preedit. Android and Linux insert once at the end, use a manual language switch and retain no transcript history. Use normal editable fields. Password fields, protected windows and apps that disable third-party keyboards are outside the supported workflow.

## First use on macOS

1. Open the new Murmur.app extracted from the matching preview archive after quitting any other instance.
2. Pick English or Bengali and allow Microphone access. Test your voice using a quiet sentence. The test transcript appears in the current session.
3. For typing in another app, enable Murmur under System Settings → Privacy & Security → Accessibility. Reopen Murmur if macOS requests it. No permission is shared with Bolo.
4. Click a text field in TextEdit. Hold Right Option, wait for the listening indicator, speak and release. Keep focus in the field until typing finishes. Escape cancels the current recording.

Use Setup to repeat these steps. Switch to Option + Space if your keyboard lacks a right Option key. Settings also supports press-to-toggle. A shortcut conflict requires choosing a different key. For quiet audio, select the intended microphone and check the input level under System Settings → Sound → Input. The gain control can raise room noise.

Fresh Mac and Windows installs save dictation locally by default. Switch off **Settings → Save dictation history** to exclude new speech from history in Murmur and other apps. Existing settings and notes are preserved. Manually saved notes, profile settings and history use unencrypted local files under ~/Library/Application Support/Murmur. Audio processing stays on the device. Installed models are reused and missing files are read from the bundle. Use a full archive for both languages and automatic detection.

## Voice & text

Open Settings → Voice & text. Use Dictation for literal speech. Hybrid accepts a separate complete phrase such as “command new line” or “কমান্ড নতুন লাইন”. Pause between phrases. Command mode discards ordinary speech. Only completed TinyASR segments trigger commands. Raw preserves recognizer output. Smart and Developer enable local processing. Desktop only.

To customize, expand Dictionary, custom commands & timing. Save validates the JSON and applies it from the next session. Copy JSON exports this section. Paste a complete section to import. Example entry inside the commands array

```json
{"name":"Closing","aliases":["my closing"],"action":"text","value":"Regards","enabled":true,"confirm":false}
```

Text shortcuts insert literals. Builtin aliases use IDs shown in the command list. A URL must use HTTPS and an app must use a bundle identifier. Confirm sensitive actions in the same session within eight seconds using “command confirm” in Hybrid. Only confirmed Mac launches are supported. Avoid voice control around untrusted audio. See [verification and limits](REPORT.md).

## Build

Run `sh installer/mac/build.sh` on a Mac with Rust and Xcode command line tools. This checks the bundled model hashes, prepares test fixtures, builds Murmur.app, and signs it locally. Rebuilding may require granting macOS permissions again. Run `cargo test --locked --offline` after building. See LICENSE and THIRD-PARTY-NOTICES.md for credits.

Mac insertion requires an accessible, nonsecure field with an empty selection. The app checks focus and UTF-16 cursor position before each AXSelectedText update. Unsupported editors may require copying the text manually. Escape cannot undo text already inserted.
