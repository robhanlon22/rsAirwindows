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

/// Read a tap set in whole design frames on a native-rate delay.
/// Keep the original effect's own interpolation as a separate step.
/// Fit DC, 5.12, 10.24 and 15.36 kHz with seven causal samples. This
/// also works for very short delays without delaying the dry path.
#[derive(Debug)]
pub struct AudioGrid {
    scale: f64,
    omega: f64,
    cosine: f64,
    basis: [f64; 7],
}

impl AudioGrid {
    pub fn new(rate: f64) -> Self {
        Self::with_scale(rate, crate::math::scale(rate))
    }

    pub(crate) fn with_scale(rate: f64, scale: f64) -> Self {
        let omega = std::f64::consts::PI * 5120. / rate;
        let mut grid = Self {
            scale,
            omega,
            cosine: 0.,
            basis: [0.; 7],
        };
        if scale.fract() != 0. {
            let mut products = [1.; 7];
            for j in 1..7 {
                products[j] = products[j - 1] * (omega * j as f64).sin();
            }
            grid.cosine = 2. * omega.cos();
            grid.basis = std::array::from_fn(|i| {
                let sign = if i % 2 == 0 { 1. } else { -1. };
                sign / (products[i] * products[6 - i])
            });
        }
        grid
    }

    /// A sliding pitch head also needs the exact first moment. Correct
    /// the group delay at DC using a centered difference smoothed by
    /// four two-point averages, so the correction vanishes at Nyquist.
    pub fn moving(&self, age: usize) -> AudioTap {
        let mut tap = self.tap(age);
        if let Some(weights) = &mut tap.weights {
            let center = age as f64 * self.scale - tap.start as f64;
            let moment = weights
                .iter()
                .enumerate()
                .map(|(i, w)| i as f64 * w)
                .sum::<f64>();
            let shift = (center - moment) / 32.;
            for (w, derivative) in weights.iter_mut().zip([-1., -4., -5., 0., 5., 4., 1.]) {
                *w += derivative * shift;
            }
        }
        tap
    }

    pub fn tap(&self, age: usize) -> AudioTap {
        let frames = age as f64 * self.scale;
        if frames.fract() == 0. {
            return AudioTap {
                start: frames as usize,
                weights: None,
            };
        }
        let start = (frames as usize).saturating_sub(3);
        let x = (frames - start as f64) * self.omega;
        // Sine recurrence and prefix/suffix products avoid dividing by
        // a small sine as a moving head approaches a whole host frame.
        let mut factors = [0.; 7];
        factors[0] = x.sin();
        factors[1] = (x - self.omega).sin();
        for i in 2..7 {
            factors[i] = self.cosine * factors[i - 1] - factors[i - 2];
        }
        let mut weights = [1.; 7];
        for i in 1..7 {
            weights[i] = weights[i - 1] * factors[i - 1];
        }
        let mut suffix = 1.;
        for i in (0..7).rev() {
            weights[i] *= suffix * self.basis[i];
            suffix *= factors[i];
        }
        AudioTap {
            start,
            weights: Some(weights),
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct AudioTap {
    start: usize,
    weights: Option<[f64; 7]>,
}
impl AudioTap {
    #[inline]
    pub fn read(&self, at: impl Fn(usize) -> f64) -> f64 {
        let Some(weights) = &self.weights else {
            return at(self.start);
        };
        weights
            .iter()
            .enumerate()
            .map(|(i, w)| w * at(self.start + i))
            .sum()
    }
}

/// Cache the two endpoint kernels of a crossfaded delay bank. Only
/// recompute when a new endpoint is accepted, even during a sweep.
#[derive(Debug, Clone)]
pub struct TapBank<const N: usize, const K: usize> {
    key: Option<(f64, f64)>,
    taps: [[AudioTap; K]; N],
}

impl<const N: usize, const K: usize> Default for TapBank<N, K> {
    fn default() -> Self {
        Self {
            key: None,
            taps: [[AudioTap::default(); K]; N],
        }
    }
}
impl<const N: usize, const K: usize> TapBank<N, K> {
    #[inline]
    pub fn tune(
        &mut self,
        grid: &AudioGrid,
        param: f64,
        ages: impl FnOnce() -> [[usize; K]; N],
    ) -> &[[AudioTap; K]; N] {
        let key = Some((grid.scale, param));
        if self.key != key {
            self.taps = ages().map(|row| row.map(|i| grid.tap(i)));
            self.key = key;
        }
        &self.taps
    }
}

impl<const N: usize> Weights<N> {
    fn paired(&mut self, age: usize, gain: f64, grid: &AudioGrid) {
        let AudioTap { start, weights } = grid.tap(age);
        if let Some(weights) = weights {
            for (j, w) in weights.into_iter().enumerate() {
                self.values[start + j] += gain * w;
            }
            self.length = self.length.max(start + 7);
        } else {
            self.values[start] += gain;
            self.length = self.length.max(start + 1);
        }
    }

    /// Project a causal impulse response. A direct sample stays direct,
    /// even when the design interval is shorter than one host frame.
    pub fn new(scale: f64, coeffs: impl IntoIterator<Item = f64>) -> Self {
        let basis = (44100. / 96000. ..1.)
            .contains(&scale)
            .then(|| AudioGrid::with_scale(scale * 96000., scale));
        Self::project(scale, coeffs, basis.as_ref())
    }

    /// Fit the design response at 0, 5120, 10240 and 15360 Hz. Short
    /// cascaded windows need the phase as well as the level of each
    /// tap, particularly at rates just above the design frequency.
    /// Reserve seven host frames from the start of the last tap.
    pub fn audio(rate: f64, reference: f64, coeffs: impl IntoIterator<Item = f64>) -> Self {
        let scale = rate / reference;
        let basis = (scale.fract() != 0.).then(|| AudioGrid::with_scale(rate, scale));
        Self::project(scale, coeffs, basis.as_ref())
    }

    fn project(
        scale: f64,
        coeffs: impl IntoIterator<Item = f64>,
        basis: Option<&AudioGrid>,
    ) -> Self {
        let mut out = Self::default();
        for (i, gain) in coeffs.into_iter().enumerate() {
            if gain == 0. {
                continue;
            }
            if i == 0 {
                out.values[0] = gain;
            } else if let Some(grid) = basis {
                out.paired(i, gain, grid);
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
