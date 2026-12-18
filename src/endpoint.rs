use webrtc_vad::{SampleRate, Vad, VadMode};
// 20 ms frames. Track thinking pauses separately from isolated background sounds.
pub struct Endpoint {
    vad: Vad,
    frames: usize,
    score: usize,
    pub last: usize,
    base: usize,
    longest: usize,
    pub cuts: Vec<usize>,
    last_cut: usize,
}
impl Endpoint {
    pub fn new(ms: usize) -> Self {
        Self {
            vad: Vad::new_with_rate_and_mode(SampleRate::Rate16kHz, VadMode::Aggressive),
            frames: 0,
            score: 0,
            last: 0,
            base: ms.clamp(1500, 6000) / 20,
            longest: 0,
            cuts: vec![],
            last_cut: 0,
        }
    }
    pub fn audio(&mut self, chunk: &[f32]) {
        let mut a = [0i16; 320];
        for (i, s) in chunk.iter().enumerate() {
            a[i] = (*s * 32767.) as i16
        }
        let voiced = self.vad.is_voice_segment(&a).unwrap_or(false)
            && a.iter().any(|s| s.unsigned_abs() > 85);
        self.tick(voiced);
    }
    fn tick(&mut self, voiced: bool) {
        self.frames += 1;
        self.score = if voiced {
            (self.score + 1).min(15)
        } else {
            self.score.saturating_sub(2)
        };
        let gap = self.frames - self.last;
        if voiced && self.score >= if self.last == 0 { 10 } else { 3 } {
            if self.last > 0 && gap >= 30 {
                self.longest = self.longest.max(gap)
            }
            self.last = self.frames
        }
        // Split long dictations into short utterances, preferring natural silences.
        if self.frames - self.last_cut >= 1400
            || (self.frames - self.last_cut > 850 && self.frames - self.last == 18)
        {
            self.cuts.push(self.frames * 320);
            self.last_cut = self.frames;
        }
    }
    pub fn left(&self) -> usize {
        (self.base.max((self.longest + 60).min(self.base + 100)))
            .saturating_sub(self.frames - self.last)
            * 20
    }
    pub fn finished(&self) -> bool {
        self.last != 0 && self.left() == 0
    }
    pub fn thinking(&self) -> bool {
        self.last != 0 && self.frames - self.last > 35
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pauses() {
        let mut p = Endpoint::new(3200);
        for _ in 0..300 {
            p.tick(false)
        }
        assert!(!p.finished());
        assert_eq!(p.last, 0);
        for _ in 0..50 {
            p.tick(true)
        }
        for _ in 0..135 {
            p.tick(false)
        }
        assert!(!p.finished());
        for _ in 0..45 {
            p.tick(true)
        }
        for _ in 0..165 {
            p.tick(false)
        }
        assert!(!p.finished());
        for _ in 0..45 {
            p.tick(false)
        }
        assert!(p.finished())
    }
    #[test]
    fn click_is_not_a_phrase() {
        let mut p = Endpoint::new(3200);
        for _ in 0..6 {
            p.tick(true)
        }
        for _ in 0..400 {
            p.tick(false)
        }
        assert_eq!(p.last, 0)
    }
    #[test]
    fn real_speech_with_pause() {
        if let Ok(path) = std::env::var("SVARA_PCM") {
            let bytes = std::fs::read(path).unwrap();
            let pcm = bytes
                .chunks_exact(4)
                .map(|s| f32::from_le_bytes(s.try_into().unwrap()))
                .collect::<Vec<_>>();
            let mut p = Endpoint::new(3200);
            for _ in 0..2 {
                for f in pcm.chunks_exact(320) {
                    p.audio(f);
                    assert!(!p.finished())
                }
                for _ in 0..110 {
                    p.audio(&[0.; 320]);
                    assert!(!p.finished())
                }
            }
            for _ in 0..200 {
                p.audio(&[0.; 320])
            }
            assert!(p.finished())
        }
    }
}
