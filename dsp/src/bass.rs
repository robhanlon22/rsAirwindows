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
        let previous_peak = self.peak;
        self.damping = math::quiet_release(&mut self.peak, input, scale);
        if self.damping == 0.0 {
            return;
        }
        let keep = 1.0 - self.damping;
        let fade = |value: &mut f64| *value = noise::flush_tiny(*value * keep);
        if self.peak == 0.0 && previous_peak != 0.0 {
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
pub fn extract(sample: f64, stages: &mut [f64]) -> f64 {
    extract_at(sample, stages, 0.)
}

/// Substitute an all-pass delay for one design sample in the bass
/// feedback path. Its direct term feeds the sine, so solve for the
/// delayed sample before updating either state or output. For q <= 0
/// and 0 < g <= 1 the derivative is bounded below by one. The 96 kHz
/// console at the minimum host rate has q <= 0.371. Even at g = 1
/// the derivative there stays above 0.25.
#[inline]
fn delayed(input: f64, memory: f64, gain: f64, warp: f64) -> f64 {
    if warp == 0. {
        return memory;
    }
    let a = 1. - warp * gain;
    let b = warp * gain * gain;
    // Start at the small-signal solution. A fixed iteration bound
    // keeps work predictable even for large finite input faults.
    let mut state = (memory - b * input) / (a - b);
    let d = state - input;
    if d.abs() < 0.02 {
        // One Newton step about the linear solution. The first omitted
        // term in sin(d) is below 3e-16 throughout this interval.
        let d2 = d * d;
        let residual = b * d * d2 * (d2 / 120. - 1. / 6.);
        return state + residual / (a - b * (1. - 0.5 * d2));
    }
    if d.abs() > 1. {
        // The sine term is bounded even for a full-scale float fault.
        state = memory / a;
    }
    for _ in 0..5 {
        let error = state - input;
        let (s, c) = error.sin_cos();
        let change = (a * state - memory - b * s) / (a - b * c);
        state -= change;
        if change.abs() < 1e-13 {
            break;
        }
    }
    state
}

#[inline]
pub fn extract_at(mut sample: f64, stages: &mut [f64], warp: f64) -> f64 {
    for state in stages {
        // A large return must not turn the stored state into a growing
        // feedback loop. A zero trim can leave it decaying without dither.
        let gain = (0.5 + (sample * 0.5).abs()).min(1.0);
        let previous = delayed(sample, *state, gain, warp);
        sample = previous + (previous - sample).sin() * gain;
        let next = sample * gain - warp * previous;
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

pub fn warp(scale: f64) -> f64 {
    (1. - scale) / (1. + scale)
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
    pub fn at_rate(&mut self, input: [f64; 2], trim: f64, warp: f64) -> [f64; 2] {
        std::array::from_fn(|i| extract_at(input[i] * trim, &mut self.0[i], warp) * 16.)
    }

    #[inline]
    pub fn subtract_at(&mut self, input: [f64; 2], trim: f64, warp: f64) -> [f64; 2] {
        let sub = self.at_rate(input, trim, warp);
        std::array::from_fn(|i| input[i] - sub[i])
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
