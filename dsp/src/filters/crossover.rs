//! SmoothEQ splits one band at a time from the top down. Each pass
//! remixes from bass to treble before feeding the next crossover.
use super::{Coefficients, Lowpass, Section};

pub(crate) fn cubic_gain(control: f32) -> f64 {
    let gain = (f64::from(control) - 0.5) * 2.0;
    1.0 + gain * gain.abs() * gain.abs()
}

pub(crate) fn pole(frequency: f64) -> f64 {
    let k = 2.0 - (std::f64::consts::TAU * frequency).cos();
    -(k * k - 1.0).sqrt() + k
}

pub(crate) struct Tuning<const N: usize>([Coefficients; N]);
impl<const N: usize> Tuning<N> {
    pub(crate) fn new(frequencies: [f64; N], resonances: [f64; N]) -> Self {
        Self(std::array::from_fn(|i| {
            Coefficients::tune::<Lowpass>(frequencies[i], resonances[i])
        }))
    }
}

pub(crate) struct Crossover<const N: usize> {
    filters: [Section; N],
}

impl<const N: usize> Default for Crossover<N> {
    fn default() -> Self {
        Self {
            filters: std::array::from_fn(|_| Default::default()),
        }
    }
}
impl<const N: usize> Crossover<N> {
    pub(crate) fn split<const BOUND: bool>(
        &mut self,
        frame: [f64; 2],
        tuning: &Tuning<N>,
    ) -> Bands<N> {
        separate(frame, |i, signal| {
            let section = &mut self.filters[i];
            let out = section.filter::<false>(signal, tuning.0[i]);
            if BOUND {
                for channel in &mut section.history {
                    crate::biquad::bound_history::<16>(channel, 0);
                }
            }
            out
        })
    }
}

pub(crate) struct OnePole<const N: usize> {
    memory: [[f64; 2]; N],
}

impl<const N: usize> Default for OnePole<N> {
    fn default() -> Self {
        Self {
            memory: std::array::from_fn(|_| Default::default()),
        }
    }
}
impl<const N: usize> OnePole<N> {
    pub(crate) fn split(&mut self, frame: [f64; 2], poles: [f64; N]) -> Bands<N> {
        separate(frame, |i, signal| {
            let pole = poles[i];
            self.memory[i] =
                std::array::from_fn(|ch| self.memory[i][ch] * pole + signal[ch] * (1.0 - pole));
            self.memory[i]
        })
    }
}

pub(crate) struct Bands<const N: usize> {
    upper: [[f64; 2]; N],
    bass: [f64; 2],
}

fn separate<const N: usize>(
    mut signal: [f64; 2],
    mut lowpass: impl FnMut(usize, [f64; 2]) -> [f64; 2],
) -> Bands<N> {
    let upper = std::array::from_fn(|i| {
        let low = lowpass(i, signal);
        let band = std::array::from_fn(|ch| signal[ch] - low[ch]);
        signal = low;
        band
    });
    Bands {
        upper,
        bass: signal,
    }
}

impl<const N: usize> Bands<N> {
    pub(crate) fn mix(self, levels: [f64; N], bass: f64) -> [f64; 2] {
        let mut sum = self.bass.map(|x| x * bass);
        for (band, gain) in self.upper.into_iter().zip(levels).rev() {
            sum = std::array::from_fn(|i| sum[i] + band[i] * gain);
        }
        sum
    }
}
