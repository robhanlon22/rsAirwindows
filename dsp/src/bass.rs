//! Sub-bass extraction and synthesis.

use crate::{math, noise};

pub mod resonance;

/// High-pass cascade used by BassAmp, Deckwrecka and the tape stages.
/// Accumulate the removed bass into any prior correction, then subtract
/// once. Returning the last residual instead would change the rounding.
#[inline]
pub fn subtract_low(input: f64, history: &mut [f64], amount: f64, correction: f64) -> f64 {
    cascade(input, history, amount, 1.0 - amount, correction)
}

#[inline]
fn cascade(
    input: f64,
    history: &mut [f64],
    amount: f64,
    feedback: f64,
    mut correction: f64,
) -> f64 {
    let mut residual = input;
    for low in history {
        *low = *low * feedback + residual * amount;
        residual -= *low;
        correction += *low;
    }
    input - correction
}

#[derive(Debug, Default)]
pub struct Subsonic {
    poles: [f64; 26],
    peak: f64,
    damping: f64,
}

impl Subsonic {
    /// Call once before the resonators and the cut on each input sample.
    /// Fade the stored bias and its source together after the input decays.
    /// A 12 ms peak detector rides over zero crossings. Below one 16-bit
    /// step the additional damping grows smoothly, leaving new input live.
    #[inline]
    pub fn release<const N: usize>(&mut self, input: f64, scale: f64, banks: [&mut [f64; 3]; N]) {
        const QUIET: f64 = 1.0 / 32768.0;
        let decay = self.peak * (1.0 - 1.0 / (512.0 * scale));
        self.peak = noise::flush_tiny(decay.max(input.abs().min(1.0)));
        if self.peak >= QUIET {
            self.damping = 0.0;
            return;
        }
        let depth = 1.0 - self.peak / QUIET;
        self.damping = depth * depth / (128.0 * scale);
        let keep = 1.0 - self.damping;
        let fade = |value: &mut f64| *value = noise::flush_tiny(*value * keep);
        if self.peak == 0.0 && decay != 0.0 {
            // The detector reaches the noise floor long after the faster
            // release has settled. Clear the poles before subnormal decay.
            self.poles.fill(0.);
        }
        for bank in banks {
            bank.iter_mut().for_each(fade);
        }
    }

    /// Only variable cutoffs can trap a previous, much higher cutoff.
    /// The fixed subsonic filters use their original long time constants.
    #[inline]
    pub fn remove_variable(&mut self, input: f64, amount: f64) -> f64 {
        if amount == 0.0 {
            // At full Weight the input no longer drives any pole.
            let mut correction = 0.0;
            for low in &mut self.poles {
                *low = math::release(*low) * (1.0 - self.damping);
                correction += *low;
            }
            return input - correction;
        }
        if amount < math::NEAR_DC {
            for low in &mut self.poles {
                *low = math::release_near_dc(*low, amount);
            }
        }
        self.remove(input, amount, 0.)
    }

    #[inline]
    pub fn remove(&mut self, input: f64, amount: f64, correction: f64) -> f64 {
        // Fold the quiet release into the existing feedback multiply.
        let feedback = (1.0 - amount) * (1.0 - self.damping);
        cascade(input, &mut self.poles, amount, feedback, correction)
    }
}

/// Each stage inverts the lowest frequencies. The caller chooses polarity
/// and gain for the bass path before mixing it with the original signal.
#[inline]
pub fn extract(mut sample: f64, stages: &mut [f64]) -> f64 {
    for state in stages {
        // A large return must not turn the stored state into a growing
        // feedback loop. A zero trim can leave it decaying without dither.
        let gain = (0.5 + (sample * 0.5).abs()).min(1.0);
        sample = *state + (*state - sample).sin() * gain;
        let next = sample * gain;
        // Reserve 16 exponent bits for a depth change in SubTight.
        // A float-sized floor would also change the dither on quiet tails.
        *state = if next.abs() < f64::MIN_POSITIVE * 65536.0 {
            0.0
        } else {
            next
        };
    }
    sample.clamp(-0.25, 0.25)
}

/// Fixed stereo cascade with the 24 dB boost used by ConsoleLA, ConsoleMC
/// and ClearCoat.
#[derive(Debug)]
pub struct Filter<const N: usize>([[f64; N]; 2]);

impl<const N: usize> Default for Filter<N> {
    fn default() -> Self {
        Self([[0.; N]; 2])
    }
}

impl<const N: usize> Filter<N> {
    #[inline]
    pub fn process(&mut self, input: [f64; 2], trim: f64) -> [f64; 2] {
        std::array::from_fn(|i| extract(input[i] * trim, &mut self.0[i]) * 16.)
    }
    #[inline]
    pub fn subtract(&mut self, input: [f64; 2], trim: f64) -> [f64; 2] {
        let sub = self.process(input, trim);
        std::array::from_fn(|i| input[i] - sub[i])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_undriven_pole_settles_before_subnormals() {
        let mut state = [0.125];
        for _ in 0..4096 {
            extract(0., &mut state);
        }
        assert_eq!(state, [0.]);
    }
    #[test]
    fn more_stages_double_the_low_frequency_gain_and_flip_polarity() {
        let mut stages = [0.; 4];
        for len in 1..=stages.len() {
            let mut sample = 0.;
            for _ in 0..512 {
                sample = extract(1e-9, &mut stages[..len]);
            }
            let expected = 1e-9 * (-2_f64).powi(len as i32);
            assert!((sample - expected).abs() < 1e-14);
        }
    }
}
