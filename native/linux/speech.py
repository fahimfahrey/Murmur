"""Thread-local incremental dictation, 16 kHz signed mono PCM."""
from ctypes import CDLL, c_void_p, c_size_t, c_int32, create_string_buffer
from functools import lru_cache
from pathlib import Path
from threading import Lock

_model_lock = Lock()


@lru_cache(maxsize=1)
def _load(root):
    lib = CDLL(str(root / "libmurmur_core.so"))
    lib.murmur_begin.argtypes = [c_void_p, c_size_t, c_void_p, c_size_t, c_int32]
    lib.murmur_begin.restype = c_int32
    lib.murmur_feed.argtypes = [c_void_p, c_size_t, c_int32, c_void_p, c_size_t]
    lib.murmur_feed.restype = c_int32
    lib.murmur_cancel.argtypes = []
    lib.murmur_cancel.restype = None
    return lib


def _begin(root, lang):
    if lang not in ("bn", "en"):
        raise ValueError("Invalid language")
    lib = _load(root)
    bn = lang == "bn"
    with _model_lock:
        result = lib.murmur_begin(None, 0, None, 0, bn)
        if result == 1:
            folder = root / "models"
            model = (folder / ("bn.tzf" if bn else "en-ru-uk.tzf")).read_bytes()
            vad = (folder / "silero_vad.onnx").read_bytes()
            result = lib.murmur_begin(model, len(model), vad, len(vad), bn)
    if result:
        raise RuntimeError("Cannot initialize recognition")
    return lib


def preload(root: Path, langs=("en", "bn")) -> None:
    for lang in langs:
        try:
            _begin(root, lang).murmur_cancel()
        except (OSError, RuntimeError):
            pass


def stream(root, lang, source, preview, canceled, direct=False):
    lib = _begin(root, lang)
    result = create_string_buffer(65536)
    last = ""
    count = 0
    try:
        while not canceled():
            data = source.read(6400)
            count += len(data)
            if len(data) % 2 or count > 120 * 32000:
                raise ValueError("Invalid audio")
            n = lib.murmur_feed(data, len(data)//2, (2 if direct else 0) | int(not data), result, len(result))
            if n < 0:
                raise RuntimeError("Cannot transcribe audio")
            text = result[:n].decode("utf-8")
            if not data:
                return (text if count >= 3200 else ""), count
            if (direct and text) or (not direct and text != last):
                preview(text)
                last = text
        return "", count
    finally:
        lib.murmur_cancel()


def recognize(root: Path, lang: str, audio: bytes) -> str:
    from io import BytesIO
    return stream(root, lang, BytesIO(audio), lambda _: None, lambda: False)[0]
