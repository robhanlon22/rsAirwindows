//! The Infinity and modulated networks low-pass the input before the tank,
//! then filter its return on both sides of the arcsine decoder.
use crate::biquad::Stereo;

#[derive(Debug, Default)]
pub(super) struct Filters {
    input: Stereo,
    before_decode: Stereo,
    after_decode: Stereo,
}

impl Filters {
    pub(super) fn tune(&mut self, cutoff: f64, input_q: f64, return_q: f64) {
        // The final low-pass can ring past four times full scale even
        // when decoding a bounded return. Leave headroom for those tails.
        for (filter, resonance) in [
            (&mut self.input, input_q),
            (&mut self.before_decode, return_q),
            (&mut self.after_decode, 0.5),
        ] {
            filter.retune_lowpass::<8, 16>(cutoff, resonance);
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
