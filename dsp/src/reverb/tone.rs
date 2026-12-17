//! The Infinity and modulated networks low-pass the input before the tank,
//! then filter its return on both sides of the arcsine decoder.
use crate::{biquad::Stereo, filters::Lowpass};

/// Room compensation moves over a narrow 7–10 kHz range. Keep its
/// response intact. A user sweep can traverse several octaves per block.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum Cutoff {
    Room(f64),
    Swept(f64),
}

#[derive(Debug, Default)]
pub(super) struct Filters {
    input: Stereo,
    before_decode: Stereo,
    after_decode: Stereo,
}

impl Filters {
    pub(super) fn tune(&mut self, cutoff: Cutoff, input_q: f64, return_q: f64) {
        // The final low-pass can ring past four times full scale even
        // when decoding a bounded return. Leave headroom for those tails.
        for (filter, resonance) in [
            (&mut self.input, input_q),
            (&mut self.before_decode, return_q),
            (&mut self.after_decode, 0.5),
        ] {
            match cutoff {
                Cutoff::Room(frequency) => filter.retune_lowpass::<8, 16>(frequency, resonance),
                Cutoff::Swept(frequency) => filter.retune::<Lowpass>(frequency, resonance),
            }
        }
    }

    #[inline]
    pub(super) fn input(&mut self, frame: [f64; 2]) -> [f64; 2] {
        self.input.frame(frame)
    }

    #[inline]
    pub(super) fn decode(&mut self, frame: [f64; 2]) -> [f64; 2] {
        let filtered = self.before_decode.frame(frame);
        let decoded = filtered.map(|x| x.clamp(-1.0, 1.0).asin());
        self.after_decode.frame(decoded)
    }
}
