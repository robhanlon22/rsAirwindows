//! Biquad, its cascaded versions, and the interleaved half-rate filter.
use super::{Bandpass, Coefficients, Highpass, Lowpass, Notch, Section};
use crate::{Kernel, Precision, biquad, noise};

/// The four one-based response modes shared by the Biquad family.
pub fn tune(mode: usize, frequency: f64, resonance: f64) -> Coefficients {
    match mode {
        1 => Coefficients::tune::<Lowpass>(frequency, resonance),
        2 => Coefficients::tune::<Highpass>(frequency, resonance),
        3 => Coefficients::tune::<Bandpass>(frequency, resonance),
        _ => Coefficients::tune::<Notch>(frequency, resonance),
    }
}

#[derive(Debug)]
pub struct Settings {
    coefficients: Coefficients,
    wet: f64,
}

impl Settings {
    pub fn new(mode: usize, frequency: f64, resonance: f64, wet: f64) -> Self {
        let f = (frequency * 0.499).max(0.0001);
        let q = resonance.max(0.0001);
        let coefficients = tune(mode, f, q);
        Self { coefficients, wet }
    }

    fn cubic([mode, frequency, q, wet]: [f32; 4]) -> Self {
        // The control cubes round to float before scaling to native units.
        Self::new(
            biquad::filter_type(f64::from(mode)) as usize,
            f64::from(frequency * frequency * frequency) * 0.9999 + 0.0001,
            f64::from(q * q * q) * 29.99 + 0.01,
            f64::from(wet) * 2.0 - 1.0,
        )
    }

    fn decode(&self, frame: [f64; 2], dry: [f64; 2]) -> [f64; 2] {
        let decoded = frame.map(|s| s.clamp(-1.0, 1.0).asin());
        if self.wet == 1.0 {
            return decoded;
        }
        std::array::from_fn(|i| decoded[i] * self.wet + dry[i] * (1.0 - self.wet.abs()))
    }
}

#[derive(Debug)]
pub struct Cascade<const STAGES: usize> {
    stages: [Section; STAGES],
    noise: noise::Stereo,
}

impl<const N: usize> Default for Cascade<N> {
    fn default() -> Self {
        Self {
            stages: std::array::from_fn(|_| Section::default()),
            noise: noise::Stereo::default(),
        }
    }
}

impl<const N: usize> Cascade<N> {
    pub fn process(
        &mut self,
        precision: Precision,
        settings: Settings,
        left: &mut [f64],
        right: &mut [f64],
    ) {
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let mut signal = dry.map(f64::sin);
            for stage in &mut self.stages {
                signal = stage.filter::<false>(signal, settings.coefficients);
                stage.bound::<4096>();
            }
            [*l, *r] = self.noise.output(settings.decode(signal, dry), precision);
        }
    }
}

impl<const N: usize> Kernel<4> for Cascade<N> {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.process(precision, Settings::cubic(*params), left, right);
    }
}

/// Two independent histories, each updated every other sample.
#[derive(Debug, Default)]
pub struct Interleaved {
    phases: [Section; 2],
    phase: usize,
    noise: noise::Stereo,
}

impl Kernel<4> for Interleaved {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings::cubic(*params);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let signal =
                self.phases[self.phase].filter::<false>(dry.map(f64::sin), settings.coefficients);
            self.phases[self.phase].bound::<4096>();
            self.phase ^= 1;
            [*l, *r] = self.noise.output(settings.decode(signal, dry), precision);
        }
    }
}
