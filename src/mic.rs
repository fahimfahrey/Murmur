//! The microphone. Open only while the user holds the key.

use std::sync::{
    Arc,
    atomic::{AtomicU8, Ordering},
    mpsc::{Receiver, sync_channel},
};

use cpal::{
    FromSample, Sample, SampleFormat, SizedSample, Stream,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};

const NONE: &str = "I found no microphone.";
const BUSY: &str = "I cannot open the microphone.";

pub struct Open {
    pub failed: Arc<AtomicU8>,
    /// Closes the microphone when it goes.
    _stream: Option<Stream>,
    pub sound: Receiver<Vec<f32>>,
    pub rate: u32,
}

/// Name for the user, and the lasting name for the settings.
pub fn all() -> Vec<(String, String)> {
    let Ok(devices) = cpal::default_host().input_devices() else {
        return Vec::new();
    };
    devices
        .filter_map(|device| {
            let name = device.description().ok()?.name().to_owned();
            Some((name, device.id().ok()?.to_string()))
        })
        .collect()
}

/// The chosen one, or the computer's own choice when it is not there.
pub fn open(chosen: &str) -> Result<Open, String> {
    #[cfg(debug_assertions)]
    if let Some(file) = std::env::var_os("MURMUR_SOUND") {
        return from_file(file.as_ref());
    }
    let host = cpal::default_host();
    let wanted = chosen.parse().ok().and_then(|id| host.device_by_id(&id));
    let device = wanted.or_else(|| host.default_input_device()).ok_or(NONE)?;
    let config = device.default_input_config().map_err(|_| NONE)?;
    let kind = config.sample_format();
    let config: cpal::StreamConfig = config.into();
    let (stream, sound, failed) = match kind {
        SampleFormat::F32 => start::<f32>(&device, config),
        SampleFormat::I16 => start::<i16>(&device, config),
        SampleFormat::U16 => start::<u16>(&device, config),
        SampleFormat::I32 => start::<i32>(&device, config),
        _ => Err(BUSY.into()),
    }?;
    stream.play().map_err(|_| BUSY)?;
    Ok(Open {
        failed,
        _stream: Some(stream),
        sound,
        rate: config.sample_rate,
    })
}

/// To try things without speaking: a sound file, as fast as one speaks, and
/// then quiet.
#[cfg(debug_assertions)]
fn from_file(file: &std::path::Path) -> Result<Open, String> {
    let (words, rate) = crate::wav::read(file)?;
    let (out, sound) = sync_channel(96);
    std::thread::spawn(move || {
        let piece = rate as usize / 50;
        let quiet = std::iter::repeat_n(0.0001, rate as usize * 60);
        let all: Vec<f32> = words.into_iter().chain(quiet).collect();
        for piece in all.chunks(piece) {
            if out.send(piece.to_vec()).is_err() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    });
    Ok(Open {
        failed: Arc::default(),
        _stream: None,
        sound,
        rate,
    })
}

pub const LOST: u8 = 1;
pub const FULL: u8 = 2;
fn needs_restart(kind: cpal::ErrorKind) -> bool {
    !matches!(
        kind,
        cpal::ErrorKind::Xrun | cpal::ErrorKind::RealtimeDenied
    )
}
#[test]
fn transient_audio_errors_are_recoverable() {
    assert!(!needs_restart(cpal::ErrorKind::Xrun));
    assert!(!needs_restart(cpal::ErrorKind::RealtimeDenied));
    assert!(needs_restart(cpal::ErrorKind::StreamInvalidated));
}
fn start<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
) -> Result<(Stream, Receiver<Vec<f32>>, Arc<AtomicU8>), String>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    // Bound by audio duration, independent of CoreAudio callback size.
    let (out, sound) = sync_channel(250);
    let frames = (config.sample_rate as usize / 50).max(1);
    let mut packet = Vec::with_capacity(frames);
    let failed = Arc::new(AtomicU8::new(0));
    let overflow = failed.clone();
    let disconnected = failed.clone();
    let channels = usize::from(config.channels).max(1);
    let stream = device
        .build_input_stream(
            config,
            move |data: &[T], _: &_| {
                for sample in one_channel(data, channels) {
                    packet.push(sample);
                    if packet.len() == frames {
                        let ready = std::mem::replace(&mut packet, Vec::with_capacity(frames));
                        if out.try_send(ready).is_err() {
                            overflow.store(FULL, Ordering::Relaxed);
                            return;
                        }
                    }
                }
            },
            move |err| {
                if needs_restart(err.kind()) {
                    let _ = disconnected.compare_exchange(
                        0,
                        LOST,
                        Ordering::Relaxed,
                        Ordering::Relaxed,
                    );
                }
            },
            None,
        )
        .map_err(|_| BUSY)?;
    Ok((stream, sound, failed))
}

fn one_channel<T: Sample>(data: &[T], channels: usize) -> Vec<f32>
where
    f32: FromSample<T>,
{
    data.chunks_exact(channels)
        .map(|all| all.iter().map(|one| f32::from_sample(*one)).sum::<f32>() / channels as f32)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_channels_become_one() {
        assert_eq!(one_channel(&[1.0_f32, 0.0, 0.5, 0.5], 2), [0.5, 0.5]);
        assert_eq!(one_channel(&[i16::MIN, 0], 1), [-1.0, 0.0]);
    }
}
