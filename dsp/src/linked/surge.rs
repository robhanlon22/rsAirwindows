use super::{Dynamics, Sidechain, peak};

#[derive(Debug, Clone, Copy)]
pub struct Settings {
    intensity: f64,
    attack: f64,
    decay: f64,
    rate: f64,
    wet: f64,
}
impl Settings {
    fn new(rate: f64, intensity: f64, speed: f64, wet: f32) -> Self {
        Self {
            intensity,
            attack: (speed + 0.1) * 0.0005,
            decay: (speed + 0.001) * 5e-5,
            rate,
            wet: f64::from(wet),
        }
    }
    fn drive(&self, x: f64) -> f64 {
        x * 8.0 * self.intensity
    }
    fn mix(&self, dry: f64, gain: f64) -> f64 {
        let processed = dry - self.drive(dry) * gain * self.intensity;
        dry * (1.0 - self.wet) + processed * self.wet
    }
}

#[derive(Debug, Default)]
struct Chase {
    acceleration: f64,
    velocity: f64,
}
impl Chase {
    fn advance(&mut self, target: f64, current: f64, s: &Settings) -> f64 {
        if current < target {
            self.acceleration += s.attack;
        }
        if current > target {
            self.acceleration -= s.decay;
        }
        self.acceleration = self.acceleration.clamp(-s.attack, s.decay);
        self.velocity = (self.velocity + self.acceleration).clamp(-s.attack, s.decay);
        self.velocity
    }
}

fn sense<const D: usize, const N: usize>(
    clock: &mut Sidechain<3>,
    input: [f64; N],
    s: &Settings,
) -> Option<([f64; D], Settings)> {
    let (frame, [intensity, attack, decay]) = clock.input(
        [input[0], input[N - 1]],
        s.rate,
        [s.intensity, s.attack, s.decay],
    )?;
    let timed = Settings {
        intensity,
        attack,
        decay,
        ..*s
    };
    const { assert!(D == 1 || D == N) }
    let targets = std::array::from_fn(|i| {
        timed.drive(if D == 1 {
            peak(frame)
        } else {
            peak([frame[i]])
        })
    });
    Some((targets, timed))
}

#[derive(Debug, Default)]
pub struct TideState {
    chase: Chase,
    level: f64,
}

#[derive(Debug, Default)]
pub struct SurgeState {
    chase: Chase,
    slope: f64,
    level: f64,
    // Keep the last maximum between detector ticks and across blocks.
    maximum: f64,
}

/// One analysis clock and control history. A stereo detector receives
/// the frame peak. Paired mono detectors each follow their own input.
#[derive(Debug)]
pub struct Bank<T, const D: usize> {
    clock: Sidechain<3>,
    detectors: [T; D],
}

impl<T: Default, const D: usize> Bank<T, D> {
    fn new(c: crate::Preparation) -> Self {
        Self {
            clock: Sidechain::prepared(c),
            detectors: std::array::from_fn(|_| T::default()),
        }
    }
    fn clear(&mut self) {
        self.clock.reset();
        self.detectors = std::array::from_fn(|_| T::default());
    }
}

impl<T: Default, const D: usize> Default for Bank<T, D> {
    fn default() -> Self {
        Self::new(Default::default())
    }
}

pub type Tide = Bank<TideState, 1>;
pub type TidePair = Bank<TideState, 2>;
pub type Surge = Bank<SurgeState, 1>;
pub type SurgePair = Bank<SurgeState, 2>;

impl<const D: usize> Dynamics<3> for Bank<TideState, D> {
    const MONO_PAIR: bool = D == 2;
    type Settings = Settings;
    fn prepared(c: crate::Preparation) -> Self {
        Self::new(c)
    }
    fn reset(&mut self) {
        self.clear();
    }
    fn prepare<const N: usize>(&mut self, rate: f64, &[node, speed, wet]: &[f32; 3]) -> Settings {
        Settings::new(rate, f64::from(node), f64::from(speed), wet)
    }
    #[inline(always)]
    fn process<const N: usize>(&mut self, dry: [f64; N], s: &Settings) -> [f64; N] {
        if let Some((targets, timed)) = sense::<D, N>(&mut self.clock, dry, s) {
            for (d, target) in self.detectors.iter_mut().zip(targets) {
                d.level = (d.level + d.chase.advance(target, d.level, &timed)).clamp(0.0, 1.0);
            }
        }
        std::array::from_fn(|i| s.mix(dry[i], self.detectors[if D == 1 { 0 } else { i }].level))
    }
}

impl<const D: usize> Dynamics<2> for Bank<SurgeState, D> {
    const MONO_PAIR: bool = D == 2;
    type Settings = Settings;
    fn prepared(c: crate::Preparation) -> Self {
        Self::new(c)
    }
    fn reset(&mut self) {
        self.clear();
    }
    fn prepare<const N: usize>(&mut self, rate: f64, &[surge, wet]: &[f32; 2]) -> Settings {
        let intensity = (1.0 - (1.0 - f64::from(surge)).powf(2.0)) * 0.7;
        Settings::new(rate, intensity, intensity, wet)
    }
    #[inline(always)]
    fn process<const N: usize>(&mut self, dry: [f64; N], s: &Settings) -> [f64; N] {
        if let Some((targets, timed)) = sense::<D, N>(&mut self.clock, dry, s) {
            for (d, target) in self.detectors.iter_mut().zip(targets) {
                d.slope = (d.slope + d.chase.advance(target, d.maximum, &timed))
                    .clamp(-timed.attack, timed.decay);
                d.level = (d.level + d.slope).clamp(0.0, 1.0);
                d.maximum = d
                    .chase
                    .acceleration
                    .max(d.chase.velocity)
                    .max(d.slope)
                    .max(d.level);
            }
        }
        std::array::from_fn(|i| s.mix(dry[i], self.detectors[if D == 1 { 0 } else { i }].maximum))
    }
}
