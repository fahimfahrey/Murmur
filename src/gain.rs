/// Per-session gain for quiet speech.
#[derive(Default)]
pub(crate) struct Gain(f32);
impl Gain {
    // Work in 10 ms windows at 16 kHz. Limit boost to 24 dB and leave
    // digital silence alone. Back off quickly at loud onsets.
    pub(crate) fn process(&mut self, audio: &mut [f32]) {
        for frame in audio.chunks_mut(160) {
            let rms = (frame.iter().map(|x| x * x).sum::<f32>() / frame.len() as f32).sqrt();
            let target = if rms < 0.00025 {
                1.0
            } else {
                (0.055 / rms).clamp(1.0, 16.0)
            };
            let start = self.0.max(1.0);
            let rate = if target < start { 0.9 } else { 0.22 };
            self.0 = start + (target - start) * rate;
            let delta = (self.0 - start) / frame.len() as f32;
            for (i, x) in frame.iter_mut().enumerate() {
                *x = (*x * (start + delta * (i + 1) as f32)).clamp(-1.0, 1.0);
            }
        }
    }
}
