//! Short FIRs on a fixed time grid. Move the weights when tuning instead
//! of interpolating every sample of every delay line during playback.
use super::FractionalTap;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

/// One set of coefficients shared by channels and stages. N includes
/// interpolation support at the highest supported host rate.
#[derive(Debug, Clone)]
pub struct Weights<const N: usize> {
    values: [f64; N],
    length: usize,
}

impl<const N: usize> Default for Weights<N> {
    fn default() -> Self {
        Self {
            values: [0.; N],
            length: 1,
        }
    }
}

impl<const N: usize> Weights<N> {
    // Seven-point trigonometric interpolation with causal support.
    // Match three frequency pairs plus DC, even when the first tap
    // is less than one host frame old.
    fn basis(rate: f64) -> (f64, [f64; 7]) {
        // The MCI grid covers 5.12, 10.24 and 15.36 kHz. Each barycentric
        // denominator is a signed product of distances to both sides.
        let omega = std::f64::consts::PI * 5120. / rate;
        let mut products = [1.; 7];
        for j in 1..7 {
            products[j] = products[j - 1] * (omega * j as f64).sin();
        }
        (
            omega,
            std::array::from_fn(|i| {
                let sign = if i % 2 == 0 { 1. } else { -1. };
                sign / (products[i] * products[6 - i])
            }),
        )
    }

    fn paired(&mut self, age: f64, gain: f64, (omega, basis): &(f64, [f64; 7])) {
        let start = (age as usize).saturating_sub(3);
        let offset = age - start as f64;
        if offset.fract() == 0. {
            self.values[age as usize] += gain;
            self.length = self.length.max(age as usize + 1);
            return;
        }
        let factors: [_; 7] = std::array::from_fn(|i| ((offset - i as f64) * omega).sin());
        let mut product = gain;
        for factor in factors {
            product *= factor;
        }
        for j in 0..7 {
            self.values[start + j] += product * basis[j] / factors[j];
        }
        self.length = self.length.max(start + 7);
    }

    /// Project a causal impulse response. A direct sample stays direct,
    /// even when the design interval is shorter than one host frame.
    pub fn new(scale: f64, coeffs: impl IntoIterator<Item = f64>) -> Self {
        let basis = (44100. / 96000. ..1.)
            .contains(&scale)
            .then(|| Self::basis(scale * 96000.));
        Self::project(scale, coeffs, basis)
    }

    /// Fit the design response at 0, 5120, 10240 and 15360 Hz. Short
    /// cascaded windows need the phase as well as the level of each
    /// tap, particularly at rates just above the design frequency.
    /// Reserve seven host frames from the start of the last tap.
    pub fn audio(rate: f64, reference: f64, coeffs: impl IntoIterator<Item = f64>) -> Self {
        let scale = rate / reference;
        let basis = (scale.fract() != 0.).then(|| Self::basis(rate));
        Self::project(scale, coeffs, basis)
    }

    fn project(
        scale: f64,
        coeffs: impl IntoIterator<Item = f64>,
        basis: Option<(f64, [f64; 7])>,
    ) -> Self {
        let mut out = Self::default();
        for (i, gain) in coeffs.into_iter().enumerate() {
            if gain == 0. {
                continue;
            }
            if i == 0 {
                out.values[0] = gain;
            } else if let Some(ref grid) = basis {
                out.paired(i as f64 * scale, gain, grid);
            } else {
                let tap = FractionalTap::new(i as f64 * scale);
                out.length = tap.support().end;
                tap.add_to(&mut out.values, gain);
            }
        }
        while out.length > 1 && out.values[out.length - 1] == 0. {
            out.length -= 1;
        }
        out
    }
}

/// Record samples even when only a short prefix of the history is audible.
#[derive(Debug)]
pub struct Fir<const N: usize, const CHANNELS: usize = 2> {
    samples: [[f64; CHANNELS]; N],
    head: usize,
}

impl<const N: usize, const C: usize> Default for Fir<N, C> {
    fn default() -> Self {
        const { assert!(N.is_power_of_two()) }
        Self {
            samples: [[0.; C]; N],
            head: 0,
        }
    }
}

impl<const N: usize, const C: usize> Fir<N, C> {
    pub fn attenuate(&mut self, gain: f64) {
        for x in self.samples.iter_mut().flatten() {
            *x = crate::noise::flush_tiny(*x * gain);
        }
    }

    #[inline]
    pub fn process(&mut self, input: [f64; C], kernel: &Weights<N>) -> [f64; C] {
        self.head = (self.head + N - 1) % N;
        self.samples[self.head] = input;
        let mut result = [0.; C];
        for (i, &w) in kernel.values[..kernel.length].iter().enumerate() {
            let frame = self.samples[(self.head + i) % N];
            for c in 0..C {
                result[c] += w * frame[c];
            }
        }
        result
    }
}

#[derive(Debug)]
pub struct Window<const N: usize> {
    history: Fir<N>,
    current: Weights<N>,
    target: Weights<N>,
    key: Option<[f64; 3]>,
    remaining: usize,
}

impl<const N: usize> Default for Window<N> {
    fn default() -> Self {
        Self {
            history: Fir::default(),
            current: Weights::default(),
            target: Weights::default(),
            key: None,
            remaining: 0,
        }
    }
}

impl<const N: usize> Window<N> {
    pub fn tune(
        &mut self,
        rate: f64,
        reference: f64,
        [a, b]: [f64; 2],
        length: usize,
        coefficient: impl FnMut(usize) -> f64,
    ) {
        let key = [rate, a, b];
        if self.key == Some(key) {
            return;
        }
        self.target = Weights::new(rate / reference, (0..length).map(coefficient));
        if self.key.replace(key).is_none() {
            self.current.clone_from(&self.target);
        } else {
            self.current.length = self.current.length.max(self.target.length);
            self.remaining = ((rate * 0.002) as usize).max(1);
        }
    }

    #[inline]
    pub fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        if self.remaining == 1 {
            self.current.clone_from(&self.target);
            self.remaining = 0;
        } else if self.remaining > 1 {
            let step = 1. / self.remaining as f64;
            for (v, &target) in self.current.values[..self.current.length]
                .iter_mut()
                .zip(&self.target.values)
            {
                *v += (target - *v) * step;
            }
            self.remaining -= 1;
        }
        self.history.process(input, &self.current)
    }
}

/// At 96 kHz the MCI resonator averages the samples at 2i and 2i−1.
/// The last read at 192 kHz is at age 252 plus interpolation support.
pub type MidPeak = Window<256>;
impl MidPeak {
    pub fn peak(&mut self, rate: f64, frequency: f64, amount: f64) {
        let length = (amount * 63. + 1.) as usize;
        let mut paired = 0.;
        self.tune(rate, 96000., [frequency, amount], length * 2 - 1, |age| {
            if age == 0 {
                return (1.5 - amount).min(1.);
            }
            if age % 2 == 1 {
                let i = age.div_ceil(2);
                let phase = i as f64 * frequency;
                let wave = if phase < FRAC_PI_4 {
                    (phase * 4.).sin()
                } else {
                    phase.cos()
                };
                let window = ((length - i) as f64 / length as f64 * FRAC_PI_2).sin();
                paired = wave * frequency * window * amount * 0.5;
            }
            paired
        });
    }
}
