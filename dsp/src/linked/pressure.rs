use super::{Dynamics, control, peak};
use std::f64::consts::FRAC_PI_2;

#[derive(Debug, Clone, Copy)]
pub struct Envelope {
    speed: f64,
    gain: f64,
}

impl Envelope {
    const INITIAL_SPEED: f64 = 10000.;

    pub fn track(&mut self, power: f64, threshold: f64, release: f64, fastest: f64) -> f64 {
        let target = (power > threshold).then(|| (threshold / power).max(threshold));
        self.follow(power, target, release, fastest);
        // With fixed controls this converges to power * release + fastest.
        // Allow twice full scale at Pressure's maximum 20x makeup. The
        // moving thresholds in BlockParty and PurestSquish use follow directly.
        let longest = (40. * release + fastest).max(Self::INITIAL_SPEED);
        self.speed = self.speed.min(longest);
        self.gain
    }

    pub(super) fn gain(&self) -> f64 {
        self.gain
    }

    /// A fixed detector and a moving limiter can request different attack
    /// targets for the same input level. Both release towards unity.
    pub(super) fn follow(
        &mut self,
        power: f64,
        target: Option<f64>,
        release: f64,
        fastest: f64,
    ) -> f64 {
        self.smooth(target);
        let speed = self.speed;
        // At high sample rates and maximum Speed, the target can be below one
        // sample. Negative smoothing weights then amplify previous gain errors.
        let next = speed * (speed - 1.0) + power * release + fastest;
        // One peak can increase this duration by orders of magnitude.
        // The original release can only remove one frame per update.
        self.speed = (next / speed).clamp(1., speed + Self::INITIAL_SPEED);
        self.gain
    }

    fn smooth(&mut self, target: Option<f64>) {
        let speed = self.speed;
        if let Some(target) = target {
            let attack = speed.sqrt();
            self.gain = (self.gain * (attack - 1.0) + target) / attack;
        } else {
            let release = speed * speed;
            self.gain = (self.gain * (release - 1.0) + 1.0) / release;
        }
    }

    pub fn pop2() -> Self {
        Self {
            speed: 1000.0,
            gain: 1.0,
        }
    }

    /// Pop2 uses the release setting above threshold and caps the speed
    /// only on that branch. Quieter samples use the attack setting.
    pub fn track_pop2(&mut self, level: f64, threshold: f64, attack: f64, release: f64) -> f64 {
        let target = (level > threshold).then(|| (threshold / level).max(threshold));
        self.smooth(target);
        let next = self.speed * (self.speed - 1.0);
        self.speed = if target.is_some() {
            ((next + release) / self.speed).min(release * 4.0)
        } else {
            (next + attack) / self.speed
        };
        self.gain
    }
}

impl Default for Envelope {
    fn default() -> Self {
        Self {
            speed: Self::INITIAL_SPEED,
            gain: 1.0,
        }
    }
}

#[derive(Debug, Default)]
pub struct Pressure4 {
    detectors: [Envelope; 2],
    lane: usize,
}
#[derive(Debug)]
pub struct PressureSettings {
    threshold: f64,
    makeup: f64,
    release: f64,
    fastest: f64,
    character: f64,
    output: f64,
}

pub fn shape_gain(gain: f64, character: f64) -> f64 {
    let shaped = if character >= 0.0 {
        gain.powf(2.0)
    } else {
        gain.sqrt()
    };
    let amount = character.abs();
    shaped * amount + gain * (1.0 - amount)
}

impl PressureSettings {
    fn saturate(&self, wet: f64) -> f64 {
        let signal = wet * self.output;
        let magnitude = if signal.abs() > crate::clip::SINE_LIMIT {
            1.0
        } else {
            signal.abs().sin()
        };
        if signal > 0.0 { magnitude } else { -magnitude }
    }
}

impl Dynamics<4> for Pressure4 {
    type Settings = PressureSettings;
    fn prepare<const N: usize>(
        &mut self,
        rate: f64,
        &[pressure, speed, character, output]: &[f32; 4],
    ) -> PressureSettings {
        let threshold = 1.0 - f64::from(pressure) * 0.95;
        let release = (1.28 - f64::from(speed)).powf(5.0) * 32768.0 / crate::math::scale(rate);
        let character = control::<N>(f64::from(character) * 2.0 - 1.0);
        PressureSettings {
            threshold,
            makeup: 1.0 / threshold,
            release,
            fastest: release.sqrt(),
            character,
            output: f64::from(output),
        }
    }
    fn process<const N: usize>(&mut self, dry: [f64; N], s: &PressureSettings) -> [f64; N] {
        let driven = dry.map(|x| x * s.makeup);
        let gain = self.detectors[self.lane].track(peak(driven), s.threshold, s.release, s.fastest);
        // Only the original mono path alternates its two detectors.
        if N == 1 {
            self.lane ^= 1;
        }
        let gain = shape_gain(gain, s.character);
        driven.map(|x| s.saturate(x * gain))
    }
}

#[derive(Debug)]
pub struct Pressure6 {
    compression: f64,
    speed: f64,
}
impl Default for Pressure6 {
    fn default() -> Self {
        Self {
            compression: 1.0,
            speed: 100.0,
        }
    }
}
#[derive(Debug)]
pub struct Settings {
    threshold: f64,
    adj_spd: f64,
    wet: f64,
}
impl Pressure6 {
    fn track_gain(&mut self, level: f64, threshold: f64) -> f64 {
        if level > threshold {
            self.compression *= self.speed;
            if threshold / level < threshold {
                self.compression += threshold * level;
            } else {
                self.compression -= threshold / level;
            }
            self.compression /= self.speed;
        } else {
            self.compression *= self.speed * self.speed;
            self.compression += 1.1 + threshold - level;
            self.compression /= self.speed * self.speed;
        }
        self.compression = self.compression.clamp(threshold, 1.0);
        self.compression * self.compression
    }
    fn follow_speed(&mut self, level: f64, speed: f64) {
        let next = (self.speed * (self.speed - 1.0) + (level * speed).abs()) / self.speed;
        self.speed = next.clamp(speed, speed * 2.0);
    }
}
impl Dynamics<2> for Pressure6 {
    type Settings = Settings;
    fn prepare<const N: usize>(&mut self, sample_rate: f64, params: &[f32; 2]) -> Settings {
        let &[control_compres, control_ratio] = params;
        let overallscale = crate::math::scale(sample_rate);
        let threshold: f64 = 1.0 - f64::powf(f64::from(control_compres) * 0.9, 3.0);
        let adj_spd = (f64::from(control_compres) * 92.0 + 92.0) * overallscale;
        let wet = f64::from(control_ratio) * 0.9;
        Settings {
            threshold,
            adj_spd,
            wet,
        }
    }

    fn process<const N: usize>(&mut self, dry: [f64; N], s: &Settings) -> [f64; N] {
        let drive = self.compression / s.threshold;
        let level = peak(dry) * drive;
        let gain = self.track_gain(level, s.threshold);
        self.follow_speed(level * gain, s.adj_spd);
        dry.map(|x| {
            let wet = (x * drive * gain * s.wet)
                .clamp(-FRAC_PI_2, FRAC_PI_2)
                .sin();
            x * (1.0 - s.wet * 1.1) + wet * s.wet
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Envelope;

    #[test]
    fn one_peak_cannot_freeze_either_gain_detector() {
        let mut active = Envelope::default();
        for _ in 0..16384 {
            active.track(0.3125, 0.05, 56., 56_f64.sqrt());
        }
        let mut other = active;
        active.track(20., 0.05, 112590., 112590_f64.sqrt());
        assert!(active.speed <= other.speed + Envelope::INITIAL_SPEED);
        for _ in 0..32768 {
            active.track(0., 0.05, 56., 56_f64.sqrt());
            other.track(0., 0.05, 56., 56_f64.sqrt());
        }
        assert!(active.gain() > 0.999999);
        assert_eq!(active.gain(), other.gain());
    }

    #[test]
    fn sustained_overload_cannot_stop_the_release_after_a_speed_change() {
        let mut detector = Envelope::default();
        for _ in 0..132 {
            detector.track(f64::from(f32::MAX).powi(2), 0.001, 33000., 33000_f64.sqrt());
        }
        for _ in 0..32768 {
            detector.track(0., 0.001, 1., 1.);
        }
        assert_eq!(detector.gain(), 1.);
    }
}
