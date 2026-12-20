//! Fractional reads for filters whose coefficients refer to a design-rate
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

    /// The transpose of `read`. Accumulate a fractional coefficient once
    /// when tuning, then convolve the input at integer positions.
    #[inline]
    pub(crate) fn add_to(self, kernel: &mut [f64], gain: f64) {
        for (tap, w) in kernel[self.whole - 1..=self.whole + 2]
            .iter_mut()
            .zip(self.weights)
        {
            *tap += w * gain;
        }
    }

    pub(crate) fn support(self) -> std::ops::Range<usize> {
        self.whole - 1..self.whole + 3
    }

    #[inline]
    pub fn read(&self, at: impl Fn(usize) -> f64) -> f64 {
        let i = self.whole;
        let [a, b, c, d] = self.weights;
        if c == 0. && b == 1. {
            return at(i);
        }
        at(i - 1) * a + at(i) * b + at(i + 1) * c + at(i + 2) * d
    }
}

/// Keep one continuous input timeline per channel. At 192 kHz,
/// 115 design lags plus interpolation support fit in 512 frames.
#[derive(Debug)]
pub struct TapHistory<const N: usize, const C: usize = 2, const CAPACITY: usize = 512> {
    samples: [[f64; C]; CAPACITY],
    position: usize,
    taps: [FractionalTap; N],
    scale: f64,
}

impl<const N: usize, const C: usize, const CAPACITY: usize> Default for TapHistory<N, C, CAPACITY> {
    fn default() -> Self {
        const { assert!(N > 0 && C > 0 && N * 192000 / 44100 + 2 < CAPACITY) }
        let mut state = Self {
            samples: [[0.; C]; CAPACITY],
            position: 0,
            taps: [FractionalTap::default(); N],
            scale: 0.,
        };
        state.prepare(1.);
        state
    }
}

impl<const N: usize, const C: usize, const CAPACITY: usize> TapHistory<N, C, CAPACITY> {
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
        self.samples.fill([0.; C]);
    }

    #[inline]
    pub fn push(&mut self, input: [f64; C]) {
        self.position = (self.position + CAPACITY - 1) % CAPACITY;
        self.samples[self.position] = input;
    }

    /// Tap one starts one design sample behind the current input.
    #[inline]
    pub fn frames(&self) -> impl Iterator<Item = [f64; C]> + '_ {
        self.taps.iter().map(|tap| {
            std::array::from_fn(|ch| tap.read(|i| self.samples[(self.position + i) % CAPACITY][ch]))
        })
    }
}

impl<const N: usize> TapHistory<N> {
    #[inline]
    pub fn filter(&mut self, input: [f64; 2], direct: f64, taps: &[f64]) -> [f64; 2] {
        self.push(input);
        let mut sum = input.map(|x| x * direct);
        for (frame, &weight) in self.frames().zip(taps) {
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
        let mut h = TapHistory::<63>::default();
        let mut taps = [0.; 63];
        taps[62] = 1.;
        for rate in [44100., 48000., 88200., 96000., 132300., 176400., 192000.] {
            h.reset();
            h.prepare(rate / 44100.);
            for n in 0..1050 {
                let y = h.filter([f64::from(n), -0.5], 0., &taps);
                if n > 280 {
                    assert!((y[0] - (f64::from(n) - 63. * rate / 44100.)).abs() < 1e-10);
                    assert!((y[1] + 0.5).abs() < 1e-14);
                }
            }
        }
    }
}
