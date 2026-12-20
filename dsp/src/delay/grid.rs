//! Fractional reads for filters whose coefficients refer to a 44.1 kHz
//! history. Record every host frame, even when taps are far apart.

/// A causal four-point Lagrange read. The shortest design lag is one
/// sample, so the most recent point can be the current input.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FractionalTap {
    whole: usize,
    weights: [f64; 4],
}

impl Default for FractionalTap {
    fn default() -> Self {
        Self::new(1.)
    }
}

impl FractionalTap {
    pub fn new(age: f64) -> Self {
        let whole = (age as usize).max(1);
        let f = age - whole as f64;
        let weights = [
            -f * (1. - f) * (2. - f) / 6.,
            (1. + f) * (1. - f) * (2. - f) * 0.5,
            (1. + f) * f * (2. - f) * 0.5,
            -(1. + f) * f * (1. - f) / 6.,
        ];
        Self { whole, weights }
    }

    #[inline]
    pub fn read(&self, at: impl Fn(usize) -> f64) -> f64 {
        let i = self.whole;
        let [a, b, c, d] = self.weights;
        if c == 0. {
            return at(i);
        }
        at(i - 1) * a + at(i) * b + at(i + 1) * c + at(i + 2) * d
    }
}

/// The longest lag is 63 * 192000 / 44100, plus two interpolation points.
#[derive(Debug)]
pub struct FirHistory {
    samples: [[f64; 2]; 512],
    position: usize,
    taps: [FractionalTap; 63],
    scale: f64,
}

impl Default for FirHistory {
    fn default() -> Self {
        let mut state = Self {
            samples: [[0.; 2]; 512],
            position: 0,
            taps: [FractionalTap::default(); 63],
            scale: 0.,
        };
        state.prepare(1.);
        state
    }
}

impl FirHistory {
    pub fn prepare(&mut self, scale: f64) {
        if self.scale != scale {
            self.scale = scale;
            for (i, tap) in self.taps.iter_mut().enumerate() {
                *tap = FractionalTap::new((i + 1) as f64 * scale);
            }
        }
    }

    pub fn reset(&mut self) {
        self.position = 0;
        self.samples.fill([0.; 2]);
    }

    /// Start with the tap one design sample behind the input.
    #[inline]
    pub fn process(&mut self, input: [f64; 2], taps: &[f64]) -> [f64; 2] {
        self.position = (self.position + 511) % 512;
        self.samples[self.position] = input;
        let mut sum = [0.; 2];
        for (tap, &weight) in self.taps.iter().zip(taps) {
            let frame: [f64; 2] =
                std::array::from_fn(|ch| tap.read(|i| self.samples[(self.position + i) % 512][ch]));
            sum[0] += frame[0] * weight;
            sum[1] += frame[1] * weight;
        }
        sum
    }
}

#[derive(Default, Debug)]
pub struct Hull([[[f64; 2]; 16]; 3]);

impl Hull {
    /// Delay each of the four design taps by its physical time. The
    /// three identical stages share coefficients but keep separate inputs.
    #[inline]
    pub fn process(&mut self, mut x: [f64; 2], taps: &[FractionalTap; 3]) -> [f64; 2] {
        for stage in &mut self.0 {
            stage.copy_within(..15, 1);
            stage[0] = x;
            x = std::array::from_fn(|ch| {
                let [one, two, three] = taps.map(|tap| tap.read(|i| stage[i][ch]));
                let recent = x[ch] * 0.5 + one * 0.5;
                recent + recent * 0.125 - two * 0.0625 - three * 0.0625
            });
        }
        x
    }

    pub fn taps(scale: f64) -> [FractionalTap; 3] {
        std::array::from_fn(|i| FractionalTap::new((i + 1) as f64 * scale))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_fractional_lag_preserves_dc_and_cubic_time() {
        for rate in [44100., 48000., 88199., 96000., 132300., 176399., 192000.] {
            let scale = rate / 44100.;
            for n in 1..=63 {
                let age = f64::from(n) * scale;
                let tap = FractionalTap::new(age);
                for power in 0..=3 {
                    let y = tap.read(|i| (i as f64 / 300.).powi(power));
                    assert!((y - (age / 300.).powi(power)).abs() < 1e-14);
                }
            }
        }
    }

    #[test]
    fn last_resonance_tap_crosses_wrap_without_omitting_input_phases() {
        let mut h = FirHistory::default();
        let mut taps = [0.; 63];
        taps[62] = 1.;
        for rate in [44100., 48000., 88200., 96000., 132300., 176400., 192000.] {
            h.reset();
            h.prepare(rate / 44100.);
            for n in 0..1050 {
                let y = h.process([f64::from(n), -0.5], &taps);
                if n > 280 {
                    assert!((y[0] - (f64::from(n) - 63. * rate / 44100.)).abs() < 1e-10);
                    assert!((y[1] + 0.5).abs() < 1e-14);
                }
            }
        }
    }
}
