//! Staggered resonant band-passes around the HipCrush quantizer.
//! HipCrush uses three bands and ConsoleH adds a fourth.

use super::{Bandpass, Coefficients};
use crate::{biquad::TransposedState, quantize::excitation};

/// A fixed tuning uses the original transposed biquad. When tuning
/// changes, carry the two physical integrator values to the new poles.
#[derive(Debug, Default)]
struct Resonator {
    coefficients: Coefficients,
    channels: [TransposedState; 2],
}

impl Resonator {
    fn tune(&mut self, k: f64, previous_k: f64, resonance: f64) {
        let next = Coefficients::from_warped::<Bandpass>(k, resonance);
        let previous_gain = self.coefficients.feedforward[0];
        let next_gain = next.feedforward[0];
        if previous_k > 0.0 && (previous_k != k || previous_gain != next_gain) {
            // For g = tan(pi*f) and a = g/Q * norm, the trapezoidal
            // band and low integrator states are (z1-z2)*g/(2a) and
            // -(z1+z2)/(2a). Preserve both when changing g or Q.
            let sum_ratio = next_gain / previous_gain;
            let difference_ratio = sum_ratio * (previous_k / k);
            for state in &mut self.channels {
                state.retune_bandpass(sum_ratio, difference_ratio);
            }
        }
        self.coefficients = next;
    }

    #[inline]
    fn process(&mut self, sample: f64, channel: usize) -> f64 {
        let state = &mut self.channels[channel];
        let output = state.bandpass(sample, self.coefficients);
        // A closed quantizer can feed exact zero into this resonator
        // indefinitely. Retire both delays together after the tail.
        if state.z1.abs() + state.z2.abs() < 1e-30 {
            *state = TransposedState::default();
        } else {
            state.bound::<64>();
        }
        output
    }
}

#[derive(Debug, Default)]
struct Band {
    first: Resonator,
    second: Resonator,
    remaining: [f64; 2],
    previous_k: f64,
    level: f64,
    factor: f64,
    bias: f64,
}

impl Band {
    fn tune(&mut self, [frequency, drive, crush]: [f64; 3]) {
        let k = (std::f64::consts::PI * frequency).tan();
        let q = (drive + 0.6180339887498949).powf(2.0);
        self.first.tune(k, self.previous_k, q * 0.6180339887498949);
        self.second
            .tune(k, self.previous_k, q * std::f64::consts::GOLDEN_RATIO);
        self.previous_k = k;
        self.level = (1.0 - (1.0 - drive).powf(2.0)) * std::f64::consts::GOLDEN_RATIO;
        let bit = crush * 2.0 - 1.0;
        self.factor = if bit == 0.0 {
            0.0
        } else {
            2.0_f64.powf(((1.0 - bit.abs()) * 16.0).clamp(0.5, 16.0))
        };
        self.bias = if bit < 0.0 { 0.5 / self.factor } else { 0.0 };
    }

    #[inline]
    fn process(&mut self, sample: f64, channel: usize, input_drive: f64) -> f64 {
        let mut x = self.first.process(sample * self.level.abs(), channel);
        // A low band can take longer than the entire old hold and fade
        // to cross zero for the first time. Let a ringing first section
        // sustain its own quantizer, but never open an idle one. Taper
        // the extension between 1 and 2 ppm, above the input guard.
        let frames = &mut self.remaining[channel];
        let ringing = if *frames > 0. && input_drive < 1. {
            crate::math::smoothstep(x.abs() * 1e6 - 1.)
        } else {
            0.
        };
        *frames = (*frames - 1.).max(768. * input_drive.max(ringing));
        if self.factor != 0.0 {
            let drive = frames.min(512.) / 512. * excitation(x);
            x = (x * self.factor + self.bias).floor() / self.factor * drive;
        }
        self.second.process(x, channel) * self.level
    }
}

#[derive(Debug)]
pub struct Bank<const N: usize> {
    bands: [Band; N],
}

impl<const N: usize> Default for Bank<N> {
    fn default() -> Self {
        Self {
            bands: std::array::from_fn(|_| Band::default()),
        }
    }
}

impl<const N: usize> Bank<N> {
    /// ConsoleH bypasses the whole bank when CrossFd reaches zero.
    /// Advance the quantizer fade too. Even a tiny negative residual
    /// can otherwise produce a full step when the bank returns.
    pub(crate) fn release(&mut self, missed: [usize; 2]) {
        for (ch, frames) in missed.into_iter().enumerate() {
            if frames == 0 {
                continue;
            }
            let gain = crate::stages::release_gain(frames);
            for band in &mut self.bands {
                band.remaining[ch] = (band.remaining[ch] - frames as f64).max(0.);
                band.first.channels[ch].decay(gain);
                band.second.channels[ch].decay(gain);
            }
        }
    }

    /// Normalized cutoff, drive and crush for each band, highest first.
    pub fn tune(&mut self, settings: [[f64; 3]; N]) {
        for (band, setting) in self.bands.iter_mut().zip(settings) {
            band.tune(setting);
        }
    }

    /// Retune a single band without rebuilding the other resonators.
    pub(crate) fn tune_band(&mut self, index: usize, setting: [f64; 3]) {
        self.bands[index].tune(setting);
    }

    /// The positive Crush range turns a negative rounding error into a
    /// whole step. Key the quantizer from real samples, before the input
    /// guard. After a band falls quiet hold 256 frames, then fade the
    /// drive over 512 more. The second resonator decays naturally.
    #[inline]
    pub fn process(&mut self, input: [f64; 2], dry: [f64; 2]) -> [f64; 2] {
        std::array::from_fn(|ch| {
            let amount = excitation(dry[ch]);
            self.bands
                .iter_mut()
                .fold(0.0, |sum, band| sum + band.process(input[ch], ch, amount))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_closed_quantizer_does_not_leave_subnormal_feedback() {
        let mut bank = Bank::<1>::default();
        bank.tune([[0.1, 1., 1.]]);
        bank.process([0.9, -0.9], [0.9, -0.9]);
        for _ in 0..16_384 {
            bank.process([0.; 2], [0.; 2]);
        }
        let band = &bank.bands[0];
        for stage in [&band.first, &band.second] {
            assert_eq!(stage.channels, [TransposedState::default(); 2]);
        }
    }

    #[test]
    fn retunes_follow_two_independent_integrators() {
        // Direct trapezoidal state-variable recurrence, as derived by
        // Andrew Simper (https://cytomic.com/files/dsp/SvfLinearTrapezoidalSin.pdf).
        let mut section = Resonator::default();
        let mut previous = 0.0;
        let (mut band, mut low) = (0.0, 0.0);
        for i in 0..12_000 {
            let cutoff = [20. / 192000., 0.08, 17000. / 44100., 0.02][(i / 32) % 4];
            let q = [0.25, 1., 4.][(i / 13) % 3];
            let k = (std::f64::consts::PI * cutoff).tan();
            section.tune(k, previous, q);
            previous = k;
            let input = (i as f64 * 0.035).sin() * 0.6;
            let bp = (band + k * (input - low)) / (1.0 + k / q + k * k);
            let lp = low + k * bp;
            band = 2.0 * bp - band;
            low = 2.0 * lp - low;
            let actual = section.process(input, 0);
            assert!(
                (actual - bp / q).abs() < 1e-9,
                "frame {i} expected {}, got {actual}",
                bp / q
            );
            assert_eq!(section.process(0., 1), 0.);
        }
    }
}
