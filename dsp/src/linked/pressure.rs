use super::{control, peak, Dynamics};
use std::f64::consts::FRAC_PI_2;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Envelope {
    speed: f64,
    gain: f64,
}

impl Envelope {
    pub(crate) fn track(&mut self, power: f64, threshold: f64, release: f64, fastest: f64) -> f64 {
        let speed = self.speed;
        if power > threshold {
            let attack = speed.sqrt();
            let target = (threshold / power).max(threshold);
            self.gain = (self.gain * (attack - 1.0) + target) / attack;
        } else {
            let release = speed * speed;
            self.gain = (self.gain * (release - 1.0) + 1.0) / release;
        }
        // At high sample rates and maximum Speed, the target can be below one
        // sample. Negative smoothing weights then amplify previous gain errors.
        let next = speed * (speed - 1.0) + power * release + fastest;
        self.speed = (next / speed).max(1.0);
        self.gain
    }
}

impl Default for Envelope {
    fn default() -> Self {
        Self {
            speed: 10000.0,
            gain: 1.0,
        }
    }
}

#[derive(Default)]
pub(crate) struct Pressure4 {
    detectors: [Envelope; 2],
    lane: usize,
}
pub(crate) struct PressureSettings {
    threshold: f64,
    makeup: f64,
    release: f64,
    fastest: f64,
    character: f64,
    output: f64,
}

impl PressureSettings {
    fn shape_gain(&self, gain: f64) -> f64 {
        let shaped = if self.character >= 0.0 {
            gain.powf(2.0)
        } else {
            gain.sqrt()
        };
        let amount = self.character.abs();
        shaped * amount + gain * (1.0 - amount)
    }
    fn saturate(&self, wet: f64) -> f64 {
        let signal = wet * self.output;
        let magnitude = if signal.abs() > crate::clip::SINE_LIMIT {
            1.0
        } else {
            signal.abs().sin()
        };
        if signal > 0.0 {
            magnitude
        } else {
            -magnitude
        }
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
        let gain = s.shape_gain(gain);
        driven.map(|x| s.saturate(x * gain))
    }
}

pub(crate) struct Pressure6 {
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
pub(crate) struct Settings {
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
