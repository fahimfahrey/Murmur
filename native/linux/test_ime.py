"""Run with a disposable session bus. No host focus or microphone needed."""
from engine import IBus, Murmur, GLib
from gi.repository import Gio
from unittest.mock import patch
import signal,threading,tempfile
from pathlib import Path
import engine
engine.CONFIG = Path(tempfile.mkdtemp()) / "voice.ini"

IBus.init()
bus=Gio.bus_get_sync(Gio.BusType.SESSION,None)
class Probe(Murmur):
    def show(self,text):
        self.message=text
    def commit_text(self,text):
        self.received.append(text.get_text())

class Recording:
    def __init__(self,*args,**kwargs):
        import io
        self.stdout = io.BytesIO()
        self.done=threading.Event()
    def wait(self):
        self.done.wait(2)
    def poll(self):
        return None
    def terminate(self):
        self.done.set()
    def send_signal(self,sig):
        assert sig==signal.SIGINT
        self.done.set()
    def communicate(self):
        self.done.wait(2)
        return b'0'*16000,b''

m=Probe(connection=bus,object_path='/murmur')
m.received=[]
m.emit("focus-in")
with patch('engine.subprocess.Popen',Recording),patch('engine.stream',return_value=('Hello',6400)):
    m.emit("set-content-type",int(IBus.InputPurpose.PASSWORD),0)
    assert not m.emit('process-key-event',IBus.KEY_F8,0,0)
    m.emit("set-content-type",int(IBus.InputPurpose.FREE_FORM),0)
    assert m.emit("process-key-event",IBus.KEY_F8,0,0)
    assert m.emit("process-key-event",IBus.KEY_F8,0,int(IBus.ModifierType.RELEASE_MASK))
    loop=GLib.MainLoop()
    GLib.timeout_add(250,loop.quit)
    loop.run()
    assert m.received==['Hello '],(m.received,m.message)
    assert m.emit("process-key-event",IBus.KEY_F9,0,0) and m.lang=="en"
    assert m.emit("process-key-event",IBus.KEY_F8,0,0)
    old=m.serial
    m.emit("focus-out")
    m.preview(old,"wrong")
    m.deliver(old,"wrong","")
    assert m.received==['Hello ']
assert m.lang == "en" and engine.read_language() == "en"
print('IBus focus, password guard, F8 press/release, single commit, F9 persistence and cancellation passed')
