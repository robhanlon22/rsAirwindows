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

    // Match the *difference* with the direct signal. This is not
    // a general-purpose delay for use inside a feedback loop.
    pub(crate) fn difference(rate: f64) -> Self {
        let age = crate::math::scale(rate);
        if age.fract() == 0. {
            return Self::new(age);
        }
        let whole = age as usize;
        let weights = if age < 2. {
            // Factor 1 - z^age into (1 - z)(a + b z + c z²).
            // Fit the second factor's power as a quadratic in
            // sin²(w/2) through DC and two points in the top octaves.
            let power = age * age;
            let slope = |hz: f64| {
                let x = std::f64::consts::PI * hz / rate;
                let y = x.sin().powi(2);
                (y, ((x * age).sin().powi(2) / y - power) / y)
            };
            let (low, u) = slope(12200.);
            let (high, v) = slope(19250.);
            let curvature = (v - u) / (high - low);
            // a + b + c = age, a - b + c = magnitude at Nyquist,
            // 16ac = curvature. Put the larger tap first.
            let edge = (power + u + (1. - low) * curvature).max(0.).sqrt();
            let sum = (age + edge) * 0.5;
            let b = age - sum;
            let a = (sum + (sum * sum - curvature * 0.25).max(0.).sqrt()) * 0.5;
            let c = sum - a;
            [1. - a, a - b, b - c, c]
        } else {
            // With two or more host frames, match phase as well as
            // level at 18 kHz. Add two second differences to the
            // linear read, preserving the DC value and first moment.
            let f = age - whole as f64;
            let w = std::f64::consts::TAU * 18000. / rate;
            let (s, c) = w.sin_cos();
            let (x, y) = (w * f).sin_cos();
            let norm = 2. * (c - 1.);
            let b = (x / s - f) / norm;
            let a = (y - 1. + f * (1. - c)) / norm - b * c;
            [a, 1. - f - 2. * a + b, f + a - 2. * b, b]
        };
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

    /// Apply the same interpolation at consecutive frames. Each frame
    /// after the first reuses the previous three overlapping reads.
    #[inline]
    pub(crate) fn consecutive<const N: usize>(
        &self,
        at: impl Fn(usize, usize) -> [f64; 2],
    ) -> [[f64; 2]; N] {
        let i = self.whole;
        let [a, b, c, d] = self.weights;
        if c == 0. && b == 1. {
            return std::array::from_fn(|k| at(i, k));
        }
        let mut y = at(i, 0);
        let mut z = at(i + 1, 0);
        let mut w = at(i + 2, 0);
        std::array::from_fn(|k| {
            let x = at(i - 1, k);
            let out = std::array::from_fn(|ch| x[ch] * a + y[ch] * b + z[ch] * c + w[ch] * d);
            (y, z, w) = (x, y, z);
            out
        })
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
pub struct Hull([HullStage; 3]);

#[derive(Default, Debug)]
struct HullStage {
    history: [[f64; 2]; 16],
    outputs: [[[f64; 2]; 2]; 3],
}

/// Three delay heads with a common phase calibration.
#[derive(Debug, Clone, Copy)]
pub struct HullTaps([HullTap; 3]);

#[derive(Debug, Clone, Copy)]
struct HullTap {
    offset: usize,
    first: f64,
    second: f64,
}

impl HullTap {
    /// Match the group delay at DC and the phase two thirds of the
    /// way to the design Nyquist. An all-pass keeps each tap's gain
    /// intact for fractional lags, including the shortest 48 kHz tap.
    fn new(age: f64, angle: f64) -> Self {
        let whole = age.floor();
        if whole == age {
            return Self {
                offset: whole as usize,
                first: 0.,
                second: 0.,
            };
        }
        let delay = 1. + age.fract();
        let ratio = (2. / delay - angle.sin() / (delay * angle * 0.5).tan()) / (1. - angle.cos());
        let second = (ratio - 1.) / (ratio + 1.);
        let first = 2. * (1. - second) / delay - 1. - second;
        Self {
            offset: whole as usize - 1,
            first,
            second,
        }
    }

    fn read(self, history: &[[f64; 2]; 16], y: &mut [[f64; 2]; 2]) -> [f64; 2] {
        let i = self.offset;
        // Advance the state during exact integer reads too, so a live
        // rate change cannot restore a stale all-pass output.
        let frame = if self.first == 0. && self.second == 0. {
            history[i]
        } else {
            std::array::from_fn(|ch| {
                let a = history[i][ch] - y[1][ch];
                let b = history[i + 1][ch] - y[0][ch];
                crate::noise::flush_tiny(history[i + 2][ch] + b * self.first + a * self.second)
            })
        };
        y[1] = y[0];
        y[0] = frame;
        frame
    }
}

impl Hull {
    #[inline]
    pub fn process(&mut self, mut x: [f64; 2], taps: &HullTaps) -> [f64; 2] {
        for stage in &mut self.0 {
            stage.history.copy_within(..15, 1);
            stage.history[0] = x;
            let [one, two, three] =
                std::array::from_fn(|i| taps.0[i].read(&stage.history, &mut stage.outputs[i]));
            x = std::array::from_fn(|ch| {
                let recent = x[ch] * 0.5 + one[ch] * 0.5;
                recent + recent * 0.125 - two[ch] * 0.0625 - three[ch] * 0.0625
            });
        }
        x
    }

    pub fn taps(scale: f64) -> HullTaps {
        let scale = scale.clamp(1., 192_000. / 44_100.);
        let angle = std::f64::consts::TAU / (3. * scale);
        HullTaps(std::array::from_fn(|i| {
            HullTap::new((i + 1) as f64 * scale, angle)
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slew_response_preserves_ramps_and_the_top_octaves() {
        for hz in (44100..=192000)
            .step_by(137)
            .chain([44101, 48000, 88199, 88200, 88201, 96000, 192000])
        {
            let rate = f64::from(hz);
            let tap = FractionalTap::difference(rate);
            assert!((tap.read(|_| 1.) - 1.).abs() < 1e-12);
            assert!((tap.read(|i| i as f64) - rate / 44100.).abs() < 1e-12);
            for f in (100..=20000).step_by(100) {
                let w = std::f64::consts::TAU * f64::from(f) / rate;
                let re = 1. - tap.read(|i| (w * i as f64).cos());
                let im = tap.read(|i| (w * i as f64).sin());
                let expected = 2. * (std::f64::consts::PI * f64::from(f) / 44100.).sin();
                let db = 20. * (re.hypot(im) / expected).log10();
                assert!(db.abs() < 0.042, "{hz}, {f} Hz, {db} dB");
            }
        }
    }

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
