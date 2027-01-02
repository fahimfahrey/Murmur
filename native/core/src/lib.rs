//! Offline dictation ABI. Desktop Linux can retain the loaded models between calls.
use tinyasr::{Files, Models, Transcription};
#[path = "../../../src/gain.rs"]
mod gain;

fn decode(asr: &[u8], vad: &[u8], pcm: &[i16], bn: bool) -> Result<String, String> {
    let mut models = Models::load(Files { asr, vad })?;
    models.set_threads(2);
    transcribe(&models, pcm, bn)
}

fn transcribe(models: &Models, pcm: &[i16], bn: bool) -> Result<String, String> {
    let mut decoder = Transcription::new(models, if bn { "bn" } else { "en" }, 0)?;
    let mut samples: Vec<_> = pcm.iter().map(|&s| s as f32 / 32768.).collect();
    gain::Gain::default().process(&mut samples);
    decoder.push(&samples);
    decoder.finish();
    let mut text = String::new();
    for word in decoder.flatten() {
        if !word.join && !text.is_empty() {
            text.push(' ');
        }
        text.push_str(&word.text);
    }
    Ok(text.trim().to_owned())
}

/// Returns bytes written, 0 for silence or a negative error. Mono, signed PCM16 at 16kHz.
/// # Safety
/// All buffers must be valid for their lengths and non-overlapping. PCM must be aligned.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn murmur_decode(
    a: *const u8,
    n: usize,
    v: *const u8,
    m: usize,
    p: *const i16,
    k: usize,
    bn: i32,
    out: *mut u8,
    cap: usize,
) -> i32 {
    if a.is_null()
        || v.is_null()
        || p.is_null()
        || out.is_null()
        || n == 0
        || m == 0
        || k == 0
        || k > 16000 * 120
        || n > 64_000_000
        || m > 8_000_000
        || !p.is_aligned()
    {
        return -1;
    }
    let result = std::panic::catch_unwind(|| unsafe {
        decode(
            std::slice::from_raw_parts(a, n),
            std::slice::from_raw_parts(v, m),
            std::slice::from_raw_parts(p, k),
            bn != 0,
        )
    });
    let Ok(Ok(text)) = result else {
        return -2;
    };
    if text.len() > cap {
        return -3;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(text.as_ptr(), out, text.len());
    }
    text.len() as i32
}
#[cfg(test)]
#[path = "../../../src/sixteen.rs"]
mod sixteen;
#[cfg(test)]
#[path = "../../../src/wav.rs"]
mod wav;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bilingual_abi() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let vad = std::fs::read(base.join("models/silero_vad.onnx")).unwrap();
        for (bn, model, file, expected) in [
            (1, "bn", "1", "দেশের"),
            (0, "en-ru-uk", "2", "your country"),
        ] {
            let asr = std::fs::read(base.join(format!("models/{model}.tzf"))).unwrap();
            let (audio, rate) = wav::read(&base.join(format!("tests/sound/{file}.wav"))).unwrap();
            let samples: Vec<_> = sixteen::Sixteen::new(rate)
                .take(&audio)
                .iter()
                .map(|s| (s * 32767.) as i16)
                .collect();
            let mut out = [0; 16384];
            let count = unsafe {
                murmur_decode(
                    asr.as_ptr(),
                    asr.len(),
                    vad.as_ptr(),
                    vad.len(),
                    samples.as_ptr(),
                    samples.len(),
                    bn,
                    out.as_mut_ptr(),
                    out.len(),
                )
            };
            assert!(count > 0);
            assert!(
                std::str::from_utf8(&out[..count as usize])
                    .unwrap()
                    .contains(expected)
            );
            unsafe {
                use super::stream::*;
                assert_eq!(
                    murmur_begin(asr.as_ptr(), asr.len(), vad.as_ptr(), vad.len(), bn),
                    0
                );
                let mut preview = false;
                for chunk in samples.chunks(3200) {
                    let n =
                        murmur_feed(chunk.as_ptr(), chunk.len(), 0, out.as_mut_ptr(), out.len());
                    assert!(n >= 0);
                    preview |= n > 0;
                }
                assert!(preview);
                let n = murmur_feed(std::ptr::null(), 0, 1, out.as_mut_ptr(), out.len());
                assert!(n > 0);
                assert!(
                    std::str::from_utf8(&out[..n as usize])
                        .unwrap()
                        .contains(expected)
                );
                assert_eq!(
                    murmur_begin(std::ptr::null(), 0, std::ptr::null(), 0, bn),
                    0
                );
                let final_text = std::str::from_utf8(&out[..n as usize]).unwrap().to_owned();
                let mut live = String::new();
                for chunk in samples.chunks(3200) {
                    let n =
                        murmur_feed(chunk.as_ptr(), chunk.len(), 2, out.as_mut_ptr(), out.len());
                    assert!(n >= 0);
                    live.push_str(std::str::from_utf8(&out[..n as usize]).unwrap());
                }
                assert!(!live.trim().is_empty(), "nothing streamed");
                let n = murmur_feed(std::ptr::null(), 0, 3, out.as_mut_ptr(), out.len());
                assert!(n >= 0);
                live.push_str(std::str::from_utf8(&out[..n as usize]).unwrap());
                assert_eq!(live.to_lowercase(), final_text.to_lowercase());
                assert_eq!(
                    murmur_begin(std::ptr::null(), 0, std::ptr::null(), 0, bn),
                    0
                );
                murmur_cancel();
                assert_eq!(
                    murmur_feed(std::ptr::null(), 0, 1, out.as_mut_ptr(), out.len()),
                    -1
                );
            }
        }
    }
    #[test]
    fn reject_null() {
        unsafe {
            assert_eq!(
                murmur_decode(
                    std::ptr::null(),
                    1,
                    std::ptr::null(),
                    1,
                    std::ptr::null(),
                    42,
                    0,
                    std::ptr::null_mut(),
                    0
                ),
                -1
            );
        }
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use std::{
        ffi::{CStr, OsStr, c_char},
        os::unix::ffi::OsStrExt,
        path::{Path, PathBuf},
        sync::Mutex,
    };
    type Slot = Mutex<Option<(PathBuf, Models)>>;
    static MODEL: [Slot; 2] = [Mutex::new(None), Mutex::new(None)];

    /// A null PCM and zero samples warms one model. Never retain caller pointers.
    /// # Safety
    /// root must be a valid NUL-terminated models directory, and PCM and output
    /// must be disjoint valid buffers of the stated sizes for the entire call.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn murmur_local(
        root: *const c_char,
        bn: i32,
        pcm: *const i16,
        n: usize,
        out: *mut u8,
        capacity: usize,
    ) -> i32 {
        if root.is_null()
            || !(0..=1).contains(&bn)
            || n > 120 * 16000
            || (n > 0 && (pcm.is_null() || !pcm.is_aligned() || out.is_null()))
        {
            return -1;
        }
        std::panic::catch_unwind(|| {
            let path = Path::new(OsStr::from_bytes(
                unsafe { CStr::from_ptr(root) }.to_bytes(),
            ));
            let mut slot = MODEL[bn as usize].lock().unwrap_or_else(|e| e.into_inner());
            if slot.as_ref().is_none_or(|(dir, _)| dir != path) {
                let file = if bn == 1 { "bn.tzf" } else { "en-ru-uk.tzf" };
                let Ok(mut model) =
                    Models::load_file(path.join(file), path.join("silero_vad.onnx"))
                else {
                    return -2;
                };
                model.set_threads(2);
                *slot = Some((path.to_owned(), model));
            }
            if n == 0 {
                return 0;
            }
            let samples = unsafe { std::slice::from_raw_parts(pcm, n) };
            let Ok(text) = transcribe(&slot.as_ref().unwrap().1, samples, bn == 1) else {
                return -2;
            };
            if text.len() > capacity {
                return -3;
            }
            unsafe { std::ptr::copy_nonoverlapping(text.as_ptr(), out, text.len()) }
            text.len() as i32
        })
        .unwrap_or(-2)
    }
}

#[allow(dead_code)]
#[path = "../../../src/rules.rs"]
mod rules;
mod stream;

// Android sends bounded ASCII phonetic sequences. Keep the grammar off the
// speech worker and initialize it only on the first Avro keystroke.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
unsafe extern "C" fn murmur_avro(input: *const u8, len: usize, out: *mut u8, cap: usize) -> usize {
    thread_local! {
        static AVRO: rupantor::avro::AvroPhonetic = rupantor::avro::AvroPhonetic::new();
    }
    if input.is_null() || out.is_null() || len > 128 {
        return 0;
    }
    let raw = unsafe { std::slice::from_raw_parts(input, len) };
    if !raw.is_ascii() {
        return 0;
    }
    let result = AVRO.with(|parser| parser.convert(std::str::from_utf8(raw).unwrap()));
    if result.len() > cap {
        return 0;
    }
    unsafe { std::ptr::copy_nonoverlapping(result.as_ptr(), out, result.len()) };
    result.len()
}
