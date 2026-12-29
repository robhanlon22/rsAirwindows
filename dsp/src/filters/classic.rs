//! Biquad, its cascaded versions, and the interleaved half-rate filter.
use super::retune::{History, Tuning};
use super::{Bandpass, Coefficients, Highpass, Lowpass, Notch, Section};
use crate::{Kernel, Precision, biquad, noise};

/// Width, cutoff and the interleaved image all follow host Nyquist.
/// MIRROR remains in the public type for compatibility. With no split
/// path to reconstruct, the alternating banks create their own image.
pub type Classic<T, const MIRROR: bool = false, R = ResponseChange> =
    crate::ramp::Continuous<super::menu::Crossfade<T>, 4, 0b1110, R>;

/// More time per step in a resonant cascade limits the combined change
/// of gain across all sections near their shared center frequency.
pub type Cascaded<const N: usize> = Classic<Cascade<N>, false, ResponseChange<4, Cascade<N>, true>>;

pub type HalfRate = Classic<Interleaved, true, ResponseChange<4>>;

impl<const N: usize> super::menu::Select for Cascade<N> {
    const MODES: crate::Menu = biquad::FILTER_TYPES;
}
impl super::menu::Select for Interleaved {
    const MODES: crate::Menu = biquad::FILTER_TYPES;
}

/// Only a switch to a different response needs the quiet tail transferred
/// at its final tuning. A zero crossing on a cutoff or Q edit alone must
/// not skip the glide. Use the same menu boundaries as the audio path.
#[derive(Debug, Default)]
pub struct ResponseChange<const LENGTH: u32 = 1, T = Cascade<1>, const CASCADED: bool = false> {
    selector: std::marker::PhantomData<T>,
    motion: crate::ramp::Reversible<{ u64::MAX }>,
    live: f64,
}
impl<
    const N: usize,
    const LENGTH: u32,
    T: super::menu::Select + Default + Send,
    const CASCADED: bool,
> crate::ramp::Retarget<N> for ResponseChange<LENGTH, T, CASCADED>
{
    const WATCH: u64 = 1;
    // Close to Nyquist one normalized cutoff step can move the
    // prewarped frequency by almost an octave. Allow more steps in
    // the alternating and nonlinear high-frequency filters.
    const DURATION_SCALE: f64 = LENGTH as f64;
    fn observe(&mut self, left: &[f64], right: &[f64]) {
        if let (Some(&l), Some(&r)) = (left.first(), right.first()) {
            self.live = crate::math::smoothstep(crate::math::peak([l, r]) * 32768.);
        }
    }
    fn retarget(&mut self, gains: &mut crate::ramp::Gains<N>, old: &[f32; N], new: &[f32; N]) {
        self.motion.retarget(gains, old, new);
        if N == 4 && self.live < 1. {
            if T::MODES.index(old[0]) != T::MODES.index(new[0]) {
                for index in [1, 2] {
                    if old[index] != new[index] {
                        let end = f64::from(new[index]);
                        gains.remap(index, |v| end + (v - end) * self.live);
                    }
                }
            } else if CASCADED && new[2] > old[2] && T::MODES.index(new[0]) == 1 {
                // A high-pass tail starts with the direct path missing.
                // Ease its stored charge into the Q increase, but never
                // project into a resonant boost. Bound the advance to
                // 1/32 of the current knob position, weighted by the
                // old center gain Q. Strongly damped poles need less.
                let q = f64::from(new[2]);
                let unity = (0.99_f64 / 29.99).cbrt();
                gains.remap(2, |v| {
                    let response = 0.01 + 29.99 * v * v * v;
                    v + (q.min(unity) - v).clamp(0., v * response / 32.) * (1. - self.live)
                });
            }
        }
    }
}

#[derive(Debug, Default)]
pub struct Through<const MIRROR: bool>;
impl<const MIRROR: bool> crate::resample::Direct<4> for Through<MIRROR> {
    fn direct(input: [f64; 2], p: &[f32; 4]) -> [f64; 2] {
        let pass = match Mode::from_control(p[0]) {
            Mode::Highpass => !MIRROR,
            Mode::Lowpass => MIRROR,
            Mode::Bandpass => false,
            Mode::Notch => true,
        };
        direct(input, f64::from(p[3]) * 2. - 1., pass)
    }
}

pub fn direct(input: [f64; 2], wet: f64, pass: bool) -> [f64; 2] {
    let amount = 1. - wet.abs() + if pass { wet } else { 0. };
    input.map(|x| x * amount)
}

/// The four responses shared by the Biquad family.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Mode {
    Lowpass,
    Highpass,
    Bandpass,
    Notch,
}

impl Mode {
    /// VST effects use the same rounding as the host display.
    pub fn from_control(value: f32) -> Self {
        Self::from_number(biquad::filter_type(f64::from(value)) as usize)
    }

    /// Original one-based filter number. The AU selects it from an indexed menu.
    pub fn from_number(number: usize) -> Self {
        match number {
            1 => Self::Lowpass,
            2 => Self::Highpass,
            3 => Self::Bandpass,
            _ => Self::Notch,
        }
    }

    pub fn tune(self, frequency: f64, resonance: f64) -> Coefficients {
        self.coefficients((std::f64::consts::PI * frequency).tan(), resonance)
    }

    /// Build a response from the prewarped cutoff `g = tan(π f)`.
    /// Swept filters also use this value to move the feedback history.
    pub fn coefficients(self, g: f64, resonance: f64) -> Coefficients {
        match self {
            Self::Lowpass => Coefficients::from_warped::<Lowpass>(g, resonance),
            Self::Highpass => Coefficients::from_warped::<Highpass>(g, resonance),
            Self::Bandpass => Coefficients::from_warped::<Bandpass>(g, resonance),
            Self::Notch => Coefficients::from_warped::<Notch>(g, resonance),
        }
    }
}

#[derive(Debug)]
pub struct Settings {
    coefficients: Coefficients,
    tuning: Tuning,
    wet: f64,
}

impl Settings {
    pub fn new(mode: Mode, frequency: f64, resonance: f64, wet: f64) -> Self {
        let f = (frequency * 0.499).max(0.0001);
        let q = resonance.max(0.0001);
        let tuning = Tuning::new(mode, f, q);
        Self {
            coefficients: tuning.coefficients(),
            tuning,
            wet,
        }
    }

    fn cubic([mode, frequency, q, wet]: [f32; 4]) -> Self {
        // The control cubes round to float before scaling to native units.
        Self::new(
            Mode::from_control(mode),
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

#[derive(Debug, Clone)]
pub struct Cascade<const STAGES: usize> {
    stages: [Section; STAGES],
    opening: usize,
    opening_span: usize,
    excitation: [f64; 2],
    history: History,
    noise: noise::Stereo,
}

impl<const N: usize> Default for Cascade<N> {
    fn default() -> Self {
        Self {
            stages: std::array::from_fn(|_| Section::default()),
            opening: 0,
            opening_span: 0,
            excitation: [0.; 2],
            history: History::default(),
            noise: noise::Stereo::default(),
        }
    }
}

impl<const N: usize> Cascade<N> {
    pub fn process(
        &mut self,
        precision: Precision,
        settings: &Settings,
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.process_at(precision, 44_100., settings, left, right);
    }

    fn process_at(
        &mut self,
        precision: Precision,
        rate: f64,
        settings: &Settings,
        left: &mut [f64],
        right: &mut [f64],
    ) {
        if N > 1 && self.history.changes_mode(settings.tuning) {
            self.opening = 0;
            self.opening_span = ((rate * 0.001) as usize).max(1);
            self.excitation = [0.; 2];
        }
        self.history.retune(settings.tuning, &mut self.stages);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = if N > 1 {
                self.noise.high_gain_input(*l, *r)
            } else {
                self.noise.input(*l, *r)
            };
            let mut signal = dry.map(f64::sin);
            if N > 1 && self.opening < self.opening_span {
                // The outgoing copy is still audible. An abrupt input
                // to the new cascade can excite all resonances at once,
                // even from a low note. Open its send over the first ms
                // while retaining quiet tails independently on each side.
                self.opening += 1;
                let remaining =
                    1. - crate::math::smoothstep(self.opening as f64 / self.opening_span as f64);
                for (ch, sample) in [*l, *r].into_iter().enumerate() {
                    // Check a second frame to cover a zero crossing.
                    if self.opening <= 2 {
                        let quiet = 1. - crate::math::smoothstep(sample.abs() * 32768.);
                        for stage in &mut self.stages {
                            stage.history[ch].decay(quiet);
                        }
                        self.excitation[ch] = 1. - (1. - self.excitation[ch]) * quiet;
                    }
                    signal[ch] *= 1. - self.excitation[ch] * remaining;
                }
            }
            for stage in &mut self.stages {
                signal = stage.filter(signal, settings.coefficients);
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
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.process_at(precision, rate, &Settings::cubic(*params), left, right);
    }
}

/// Two independent histories, each updated every other sample.
#[derive(Debug, Default, Clone)]
pub struct Interleaved {
    phases: [Section; 2],
    history: [History; 2],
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
        // A one-frame edit reaches only one phase. The other bank
        // must transition from the tuning it actually processed.
        for offset in 0..left.len().min(2) {
            let bank = self.phase ^ offset;
            self.history[bank].retune(
                settings.tuning,
                std::slice::from_mut(&mut self.phases[bank]),
            );
        }
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let signal = self.phases[self.phase].filter(dry.map(f64::sin), settings.coefficients);
            self.phases[self.phase].bound::<4096>();
            self.phase ^= 1;
            [*l, *r] = self.noise.output(settings.decode(signal, dry), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_other_phase_cannot_retune_a_stored_impulse() {
        let a = [0., 0.75, 0.75, 1.];
        let b = [0.625, 0.5, 1., 1.];
        for precision in [Precision::Single, Precision::Double] {
            for lead in 0..2 {
                let [plain, edited] = [a, b].map(|middle| {
                    let mut filter = Interleaved::default();
                    for _ in 0..lead {
                        filter.render(precision, 44100., &a, &mut [1e-20], &mut [1e-20]);
                    }
                    filter.render(precision, 44100., &a, &mut [0.125], &mut [-0.125]);
                    filter.render(precision, 44100., &middle, &mut [0.25], &mut [-0.25]);
                    let mut l = [1e-20; 32];
                    let mut r = l;
                    filter.render(precision, 44100., &a, &mut l, &mut r);
                    [l, r]
                });
                for (left, right) in plain.into_iter().zip(edited) {
                    assert!(left[0].abs() > 0.1);
                    assert_ne!(left[1], right[1]);
                    for i in (0..32).step_by(2) {
                        assert_eq!(left[i], right[i]);
                    }
                }
            }
        }
    }
}
