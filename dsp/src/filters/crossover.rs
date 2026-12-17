//! SmoothEQ splits one band at a time from the top down. Each pass
//! remixes from bass to treble before feeding the next crossover.
use super::{Coefficients, Lowpass, Section};

pub fn cubic_gain(control: f32) -> f64 {
    let gain = (f64::from(control) - 0.5) * 2.0;
    1.0 + gain * gain.abs() * gain.abs()
}

pub fn pole(frequency: f64) -> f64 {
    let k = 2.0 - (std::f64::consts::TAU * frequency).cos();
    -(k * k - 1.0).sqrt() + k
}

#[derive(Debug)]
pub struct Tuning<const N: usize>([Coefficients; N]);
impl<const N: usize> Tuning<N> {
    pub fn new(frequencies: [f64; N], resonances: [f64; N]) -> Self {
        Self(std::array::from_fn(|i| {
            Coefficients::tune::<Lowpass>(frequencies[i], resonances[i])
        }))
    }
}

#[derive(Debug)]
pub struct Crossover<const N: usize> {
    filters: [Section; N],
}

impl<const N: usize> Default for Crossover<N> {
    fn default() -> Self {
        Self {
            filters: std::array::from_fn(|_| Section::default()),
        }
    }
}
impl<const N: usize> Crossover<N> {
    /// Fixed crossovers use the stored poles without limiting them.
    pub fn split(&mut self, frame: [f64; 2], tuning: &Tuning<N>) -> Bands<N> {
        separate(frame, |i, signal| {
            self.filters[i].filter(signal, tuning.0[i])
        })
    }

    /// Moving crossovers can accumulate excess energy at a cutoff jump.
    /// Bound each pair of integrators after computing this frame's bands.
    pub fn split_bounded(&mut self, frame: [f64; 2], tuning: &Tuning<N>) -> Bands<N> {
        let bands = self.split(frame, tuning);
        for section in &mut self.filters {
            section.bound::<16>();
        }
        bands
    }
}

/// SmoothEQ and SmoothEQ2 mix three banks. SmoothEQ3 uses one,
/// whose poles move only on rate changes. Store the last denominators
/// separately to keep the sample loop's signal histories contiguous.
#[derive(Debug)]
pub struct MovingCrossovers<const N: usize, const PASSES: usize = 3> {
    stages: [Crossover<N>; PASSES],
    poles: [[super::Feedback; N]; PASSES],
}

impl<const N: usize, const PASSES: usize> Default for MovingCrossovers<N, PASSES> {
    fn default() -> Self {
        Self {
            stages: std::array::from_fn(|_| Crossover::default()),
            poles: std::array::from_fn(|_| std::array::from_fn(|_| super::Feedback::default())),
        }
    }
}

impl<const N: usize, const PASSES: usize> MovingCrossovers<N, PASSES> {
    pub fn retune(&mut self, tuning: &[Tuning<N>; PASSES]) -> &mut [Crossover<N>; PASSES] {
        for ((stage, poles), tuning) in self.stages.iter_mut().zip(&mut self.poles).zip(tuning) {
            for ((pole, filter), &next) in poles.iter_mut().zip(&mut stage.filters).zip(&tuning.0) {
                pole.retune(next, &mut filter.history);
            }
        }
        &mut self.stages
    }
}

#[derive(Debug)]
pub struct OnePole<const N: usize> {
    memory: [[f64; 2]; N],
}

impl<const N: usize> Default for OnePole<N> {
    fn default() -> Self {
        Self {
            memory: [[0.0; 2]; N],
        }
    }
}
impl OnePole<3> {
    /// The last SmoothEQ2 split can reach DC when both lower frequency
    /// controls close. The high and middle splits always stay open.
    pub fn split_moving(&mut self, frame: [f64; 2], poles: [f64; 3]) -> Bands<3> {
        let amount = 1.0 - poles[2];
        if amount < crate::math::NEAR_DC {
            for z in &mut self.memory[2] {
                *z = crate::math::release_near_dc(*z, amount);
            }
        }
        self.split(frame, poles)
    }
}

impl<const N: usize> OnePole<N> {
    pub fn split(&mut self, frame: [f64; 2], poles: [f64; N]) -> Bands<N> {
        separate(frame, |i, signal| {
            let pole = poles[i];
            self.memory[i] =
                std::array::from_fn(|ch| self.memory[i][ch] * pole + signal[ch] * (1.0 - pole));
            self.memory[i]
        })
    }
}

#[derive(Debug)]
pub struct Bands<const N: usize> {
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
    pub fn mix(self, levels: [f64; N], bass: f64) -> [f64; 2] {
        let mut sum = self.bass.map(|x| x * bass);
        for (band, gain) in self.upper.into_iter().zip(levels).rev() {
            sum = std::array::from_fn(|i| sum[i] + band[i] * gain);
        }
        sum
    }
}
