# Murmur Voice for Linux

Offline Bengali and English dictation as an IBus input method.

## Setup

1. Install `murmur-amd64.deb` or `murmur-arm64.deb`.
2. Sign out and back in, or run `ibus restart`.
3. Open Settings, Keyboard, Input Sources, add Bengali and choose Murmur Voice.
4. In a text field, hold F8 while you speak. Stable words appear in the field. Release F8 to finish.
5. Press F9 to switch English and Bengali. Escape stops capture and leaves inserted words in place.

Murmur does not appear in password or PIN fields. A recording stops at 60
seconds. Audio stays in memory. Both language models are bundled, so no
network is needed after install.

## Remove

Uninstall `murmur-ibus` in your package manager and remove Murmur Voice from
Input Sources. Your language choice is in `~/.config/murmur/voice.ini`.
