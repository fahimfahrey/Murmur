# Murmur

Offline voice typing for Mac, Windows, Linux and Android. Speak, and Murmur types in English or Bengali (বাংলা). Audio stays on your device. Adapted from an MIT-licensed project; see [LICENSE](LICENSE) and [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

These are preview builds for testing, not a production release. See [INSTALL.md](INSTALL.md) for full details and [TESTING.md](TESTING.md) for test coverage.

<img src="assets/murmur-voice-typing.png" alt="Murmur offline voice typing in Bengali and English" width="260">

Stable words appear in the active editor as you speak. Short phrases or slower devices may wait until you finish. Cancel stops future output and leaves words already typed in place.

## Download

Get the latest files from [Releases](https://github.com/fahimfahrey/Murmur/releases):

| Platform | File | Needs |
|---|---|---|
| Mac (Apple silicon) | `Murmur-arm64-full.zip` | macOS 13 or later |
| Windows (x64) | `Murmur-Setup.exe` | Windows 10 or later, WebView2 |
| Linux (amd64 / arm64) | `murmur-amd64.deb` / `murmur-arm64.deb` | Debian/Ubuntu with IBus |
| Android (ARM64) | `Murmur-0.5.6.apk` | Android 8 or later |

Check each file against `SHA256SUMS.txt` before you install.

## Install and start

**Mac**
1. Quit any open Murmur. Unzip the archive and open `Murmur.app`.
2. Pick English or বাংলা. Allow **Microphone**.
3. To type in other apps, allow Murmur in **System Settings → Privacy & Security → Accessibility**, then reopen the app.
4. Click a normal text field, hold **Right Option**, speak, and release. Press **Escape** to cancel. No right Option key? Use **Option + Space** in Setup.

**Windows**
1. Run `Murmur-Setup.exe`. The installer is unsigned, so check the hash first.
2. On first launch, allow **Microphone** for desktop apps. Pick English or বাংলা.
3. Click a text field, hold **Right Ctrl**, speak, and release.
4. Uninstall from **Installed apps**.

**Linux**
1. Open the `.deb` file in your package installer. It needs IBus and `arecord`.
2. Sign out and back in, or run `ibus restart`. Add **Murmur Voice** under Bengali in **Settings → Keyboard → Input Sources**.
3. Hold **F8** to speak. Stable words appear as you speak. Release to finish. Press **F9** to change language. Press **Escape** to cancel.
4. Remove the `murmur-ibus` package to uninstall.

**Android**
1. Copy `Murmur-0.5.6.apk` to an ARM64 phone and open it. Allow your file manager to install unknown apps if asked. Revoke that permission after testing.
2. Open Murmur and follow the three steps: **Allow the microphone**, **Enable the keyboard**, **Try dictation**.
3. Choose English or বাংলা on the setup screen. The keyboard keeps this choice.
4. Pick Murmur in the keyboard picker. Tap **Speak**, then **Stop**, or hold **Speak** to record. Use the keys for **Backspace**, **Space**, **Delete word**, **Delete sentence**, punctuation (including দাড়ি `।`) and numbers.
5. Use **Size** or **Theme** in Murmur to customize the keyboard. Tap English, Avro or Probhat to type. Swipe horizontally to switch between letters and symbols.
6. To uninstall, switch to your original keyboard and remove Murmur.

<img src="assets/murmur-android-keyboard.png" alt="Murmur keyboard on Android with Speak, Backspace, Delete word, Delete sentence, punctuation and number keys" width="240">

## Permissions

Murmur asks only for what it needs. You can turn each one off at any time.

| Permission | Why it is needed | When |
|---|---|---|
| **Microphone** | Records your voice to make text. Audio is processed on the device and is not sent anywhere. | First test and every dictation |
| **Accessibility** (Mac) | Types the text into the field you focus, in other apps. | Only for typing outside Murmur |
| **Third-party keyboard** (Android) | Shows the Murmur keyboard in other apps. | Only if you set Murmur as your keyboard |
| **Install unknown apps** (Android) | Lets your file manager install the APK. | Only during install; turn it off after |

Notes:
- Murmur does not use your network to send audio or text.
- Password fields, protected windows and apps that block third-party keyboards do not work by design.
- Dictation history is saved locally by default on Mac and Windows. Turn it off in **Settings → Save dictation history**. Existing notes stay. History files are not encrypted.
- On Android and Linux, Murmur keeps no transcript history.
- Escape cancels recording. It cannot undo text already typed.

## Voice and text (Mac and Windows)

Open **Settings → Voice & text**.
- **Dictation**: types your words as spoken.
- **Hybrid**: accepts commands such as “command new line” or “কমান্ড নতুন লাইন”. Pause between phrases.
- **Command**: uses commands only and ignores normal speech.
- **Raw**: keeps the raw recognizer output.
- **Dictionary, commands and timing**: edit as JSON. Save validates and applies it next session.

Example command entry:

```json
{"name":"Closing","aliases":["my closing"],"action":"text","value":"Regards","enabled":true,"confirm":false}
```

Commands can insert text, open an HTTPS URL, launch a Mac app by bundle ID, or run a shortcut. Confirm sensitive actions within eight seconds using “command confirm”.

## Build from source

- **Mac**: run `sh installer/mac/build.sh` with Rust and Xcode command line tools.
- **Windows**: run `sh installer/windows/build.sh` with Rust, the `x86_64-pc-windows-gnu` target, MinGW-w64, NSIS and shasum.
- **Linux**: run `sh native/linux/package.sh` with Rust 2024 and `dpkg-deb`.
- **Android**: set `ANDROID_HOME`, `JAVA_HOME` (JDK 17) and run `sh native/android/build.sh`. Needs SDK 36, build-tools 36.0.0 and NDK 27.2.12479018.

Run `cargo test --locked --offline` after a desktop build. Rebuilding on macOS may ask for permissions again.

---

# মর্মর (বাংলা)

ম্যাক, উইন্ডোজ, লিনাক্স ও অ্যান্ড্রয়েডে অফলাইনে ভয়েস টাইপিং। কথা বলুন, মর্মর ইংরেজি বা বাংলায় লিখবে। আপনার কথা ফোন বা কম্পিউটারেই থাকে, কোথাও পাঠানো হয় না।

এগুলো পরীক্ষার সংস্করণ, চূড়ান্ত রিলিজ নয়। বিস্তারিত [INSTALL.md](INSTALL.md)-এ আছে।

## ডাউনলোড

সর্বশেষ ফাইল [Releases](https://github.com/fahimfahrey/Murmur/releases) পাতা থেকে নিন।

| প্ল্যাটফর্ম | ফাইল | প্রয়োজন |
|---|---|---|
| ম্যাক (Apple silicon) | `Murmur-arm64-full.zip` | macOS 13 বা নতুন |
| উইন্ডোজ (x64) | `Murmur-Setup.exe` | Windows 10 বা নতুন, WebView2 |
| লিনাক্স (amd64 / arm64) | `murmur-amd64.deb` / `murmur-arm64.deb` | IBus সহ Debian/Ubuntu |
| অ্যান্ড্রয়েড (ARM64) | `Murmur-0.5.6.apk` | Android 8 বা নতুন |

ইনস্টলের আগে ফাইলের হ্যাশ `SHA256SUMS.txt`-এর সাথে মিলিয়ে নিন।

## ইনস্টল ও ব্যবহার

**ম্যাক**
1. খোলা মর্মর বন্ধ করুন। জিপ খুলে `Murmur.app` চালু করুন।
2. ইংরেজি বা বাংলা বাছুন। **মাইক্রোফোন** অনুমতি দিন।
3. অন্য অ্যাপে টাইপ করতে **System Settings → Privacy & Security → Accessibility**-তে মর্মরকে অনুমতি দিন, তারপর অ্যাপ আবার খুলুন।
4. একটি সাধারণ লেখার ঘরে ক্লিক করুন, **Right Option** চেপে ধরে কথা বলুন, তারপর ছেড়ে দিন। বাতিল করতে **Escape**।

**উইন্ডোজ**
1. `Murmur-Setup.exe` চালান। ইনস্টলার সই করা নয়, তাই আগে হ্যাশ মিলিয়ে নিন।
2. প্রথমবার খুললে ডেস্কটপ অ্যাপের জন্য **মাইক্রোফোন** অনুমতি দিন। ইংরেজি বা বাংলা বাছুন।
3. লেখার ঘরে ক্লিক করুন, **Right Ctrl** চেপে ধরে কথা বলুন, তারপর ছেড়ে দিন।
4. **Installed apps** থেকে আনইনস্টল করুন।

**লিনাক্স**
1. `.deb` ফাইল প্যাকেজ ইনস্টলারে খুলুন। IBus ও `arecord` লাগবে।
2. লগ আউট করে আবার ঢুকুন, বা `ibus restart` চালান। **Settings → Keyboard → Input Sources**-এ বাংলার নিচে **Murmur Voice** যোগ করুন।
3. কথা বলতে **F8** চেপে ধরুন, কথা বলার সময়ই লেখা শুরু হবে। শেষ করতে বোতাম ছেড়ে দিন। ভাষা বদলাতে **F9**, বাতিল করতে **Escape**।
4. `murmur-ibus` প্যাকেজ মুছে আনইনস্টল করুন।

**অ্যান্ড্রয়েড**
1. `Murmur-0.5.6.apk` ফোনে নিয়ে খুলুন। দরকার হলে ফাইল ম্যানেজারকে অ্যাপ ইনস্টলের অনুমতি দিন। পরে সেই অনুমতি বন্ধ করুন।
2. মর্মর খুলে তিনটি ধাপ শেষ করুন: **মাইক্রোফোন অনুমতি**, **কিবোর্ড চালু**, **ডিকটেশন পরীক্ষা**।
3. সেটআপ স্ক্রিনে ইংরেজি বা বাংলা বাছুন। কিবোর্ড এই বাছাই মনে রাখে।
4. কিবোর্ড পিকার থেকে মর্মর বাছুন। **Speak** চাপুন, তারপর **Stop**, অথবা **Speak** চেপে ধরে কথা বলুন। **Backspace**, **Space**, **Delete word**, **Delete sentence**, যতিচিহ্ন (দাড়ি `।` সহ) ও সংখ্যার কী আছে।
5. **Size** ও **Theme** থেকে কিবোর্ড সাজান। ইংরেজি, অভ্র বা প্রভাত বেছে নিন। অক্ষর ও চিহ্নের মধ্যে বদলাতে ডানে বা বামে সোয়াইপ করুন।
6. আনইনস্টল করতে আগের কিবোর্ডে ফিরে গিয়ে মর্মর মুছে ফেলুন।

<img src="assets/murmur-android-keyboard.png" alt="অ্যান্ড্রয়েডে মর্মর কিবোর্ড" width="240">

## অনুমতি

মর্মর শুধু দরকারি অনুমতি চায়। যেকোনো সময় বন্ধ করতে পারেন।

| অনুমতি | কেন লাগে | কখন |
|---|---|---|
| **মাইক্রোফোন** | আপনার কথা রেকর্ড করে লেখায় বদলায়। কথা ডিভাইসেই থাকে। | প্রথম পরীক্ষা ও প্রতিবার লেখার সময় |
| **Accessibility** (ম্যাক) | অন্য অ্যাপের লেখার ঘরে লেখা বসায়। | শুধু মর্মরের বাইরে লিখতে |
| **থার্ড-পার্টি কিবোর্ড** (অ্যান্ড্রয়েড) | অন্য অ্যাপে মর্মর কিবোর্ড দেখায়। | মর্মরকে কিবোর্ড করলে |
| **অজানা অ্যাপ ইনস্টল** (অ্যান্ড্রয়েড) | ফাইল ম্যানেজার দিয়ে APK ইনস্টল করতে। | শুধু ইনস্টলের সময় |

মনে রাখুন:
- মর্মর কথা বা লেখা ইন্টারনেটে পাঠায় না।
- পাসওয়ার্ডের ঘর, সুরক্ষিত উইন্ডো এবং থার্ড-পার্টি কিবোর্ড বন্ধ করা অ্যাপে কাজ করে না।
- ম্যাক ও উইন্ডোজে ডিকটেশন ইতিহাস ডিফল্টে সেভ হয়। **Settings → Save dictation history** বন্ধ করুন। এই ফাইল এনক্রিপ্ট করা নয়।
- অ্যান্ড্রয়েড ও লিনাক্সে ইতিহাস সেভ হয় না।
- **Escape** শুধু রেকর্ডিং বাতিল করে। আগে বসে যাওয়া লেখা মুছে না।

## সোর্স থেকে বানানো

- **ম্যাক**: `sh installer/mac/build.sh`
- **উইন্ডোজ**: `sh installer/windows/build.sh`
- **লিনাক্স**: `sh native/linux/package.sh`
- **অ্যান্ড্রয়েড**: `ANDROID_HOME` ও `JAVA_HOME` (JDK 17) ঠিক করে `sh native/android/build.sh` চালান।

ডেস্কটপ বিল্ডের পরে `cargo test --locked --offline` চালান।
