#!/usr/bin/python3
"""An IBus input method for Bengali and English. No global key hooks."""
import configparser
import os
import signal
import subprocess
import threading
from pathlib import Path
import gi
gi.require_version("IBus", "1.0")
from gi.repository import IBus, GLib
from speech import preload, stream

ROOT = Path(__file__).resolve().parent
CONFIG = Path(os.environ.get("XDG_CONFIG_HOME") or Path.home() / ".config") / "murmur" / "voice.ini"


def read_language() -> str:
    parser = configparser.ConfigParser()
    try:
        parser.read(CONFIG)
        value = parser.get("voice", "language", fallback="bn")
    except (OSError, configparser.Error):
        return "bn"
    return value if value in ("en", "bn") else "bn"


def save_language(lang: str) -> None:
    try:
        parser = configparser.ConfigParser()
        try:
            parser.read(CONFIG)
        except configparser.Error:
            pass
        if not parser.has_section("voice"):
            parser.add_section("voice")
        parser.set("voice", "language", lang)
        CONFIG.parent.mkdir(parents=True, exist_ok=True)
        with CONFIG.open("w", encoding="utf-8") as file:
            parser.write(file)
    except OSError:
        pass


class Murmur(IBus.Engine):
    _preloaded = False

    def __init__(self, **kwargs):
        super().__init__(**kwargs)
        self.job = None
        self.serial = 0
        self.focused = False
        self.private = False
        self.busy = False
        self.lang = read_language()
        if not Murmur._preloaded:
            Murmur._preloaded = True
            threading.Thread(target=preload, args=(ROOT,), daemon=True).start()

    def show(self, text):
        self.update_auxiliary_text(IBus.Text.new_from_string(text), bool(text))

    def cancel(self):
        self.serial += 1
        self.busy = False
        job, self.job = self.job, None
        if job and job.poll() is None:
            job.terminate()
        self.hide_preedit_text()
        self.show("")

    def do_focus_in(self):
        self.focused = True

    def do_focus_out(self):
        self.focused = False
        self.cancel()

    def do_reset(self):
        self.cancel()

    def do_disable(self):
        self.do_focus_out()

    def do_set_content_type(self, purpose, hints):
        self.private = purpose in (IBus.InputPurpose.PASSWORD, IBus.InputPurpose.PIN) or bool(hints & int(IBus.InputHints.PRIVATE))
        if self.private:
            self.cancel()

    def do_process_key_event(self, keyval, keycode, state):
        if not self.focused or self.private:
            return False
        released = bool(state & IBus.ModifierType.RELEASE_MASK)
        if keyval == IBus.KEY_Escape and not released and self.busy:
            self.cancel()
            return True
        if keyval == IBus.KEY_F9 and not self.busy and not released:
            self.lang = "en" if self.lang == "bn" else "bn"
            save_language(self.lang)
            self.show("English" if self.lang == "en" else "Bengali")
            return True
        if keyval != IBus.KEY_F8:
            return False
        if released:
            if self.job and self.job.poll() is None:
                self.job.send_signal(signal.SIGINT)
                self.show("Transcribing…")
            return True
        if self.busy:
            return True
        try:
            job = subprocess.Popen(["arecord", "-q", "-t", "raw", "-f", "S16_LE", "-r", "16000", "-c", "1", "-d", "60"],
                stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
        except OSError:
            self.show("Install alsa-utils and check the microphone")
            return True
        self.sent = False
        self.job = job
        self.busy = True
        self.serial += 1
        self.show("Listening · " + self.lang.upper() + " · Release F8 to stop")
        threading.Thread(target=self.finish, args=(job, self.serial, self.lang), daemon=True).start()
        return True

    def finish(self, job, serial, lang):
        try:
            with job.stdout as source:
                text, count = stream(ROOT, lang, source,
                    lambda value: GLib.idle_add(self.preview, serial, value),
                    lambda: serial != self.serial, direct=True)
            message = "No words detected" if count else "Check microphone access"
        except (OSError, RuntimeError, ValueError):
            text, message = None, "Model or audio error"
        finally:
            if job.poll() is None:
                job.terminate()
            job.wait()
        GLib.idle_add(self.deliver, serial, text, message)

    def preview(self, serial, value):
        if serial == self.serial and self.busy and self.focused and not self.private:
            if value:
                self.commit_text(IBus.Text.new_from_string(value))
                self.sent = True
        return False

    def deliver(self, serial, text, message):
        if serial == self.serial and self.focused and not self.private:
            self.busy = False
            self.job = None
            self.hide_preedit_text()
            success = text is not None and (self.sent or bool(text))
            self.show("" if success else message)
            if success:
                self.commit_text(IBus.Text.new_from_string(text if text.endswith("\n") else text + " "))
        return False


def main():
    IBus.init()
    bus = IBus.Bus.new()
    loop = GLib.MainLoop()
    bus.connect("disconnected", lambda *_: loop.quit())
    factory = IBus.Factory.new(bus.get_connection())
    factory.add_engine("murmur", Murmur.__gtype__)
    bus.request_name("org.freedesktop.IBus.Murmur", 0)
    loop.run()


if __name__ == "__main__":
    main()
