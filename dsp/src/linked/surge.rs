use super::{Dynamics, peak};
#[derive(Debug)]
pub struct Settings {
    intensity: f64,
    attack: f64,
    decay: f64,
    scale: f64,
    wet: f64,
}
impl Settings {
    fn new(rate: f64, intensity: f64, speed: f64, wet: f32) -> Self {
        let scale = crate::math::scale(rate);
        Self {
            intensity,
            attack: (speed + 0.1) * 0.0005 / scale,
            decay: (speed + 0.001) * 5e-5 / scale,
            scale,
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
        self.velocity = (self.velocity + self.acceleration / s.scale).clamp(-s.attack, s.decay);
        self.velocity / s.scale
    }
}

#[derive(Debug, Default)]
pub struct Tide {
    chase: Chase,
    level: f64,
}
impl Dynamics<3> for Tide {
    type Settings = Settings;
    fn prepare<const N: usize>(&mut self, rate: f64, &[node, speed, wet]: &[f32; 3]) -> Settings {
        Settings::new(rate, f64::from(node), f64::from(speed), wet)
    }
    fn process<const N: usize>(&mut self, dry: [f64; N], s: &Settings) -> [f64; N] {
        let target = s.drive(peak(dry));
        self.level = (self.level + self.chase.advance(target, self.level, s)).clamp(0.0, 1.0);
        dry.map(|x| s.mix(x, self.level))
    }
}

#[derive(Debug, Default)]
pub struct Surge {
    chase: Chase,
    slope: f64,
    level: f64,
    maximum: f64,
}
impl Dynamics<2> for Surge {
    type Settings = Settings;
    fn prepare<const N: usize>(&mut self, rate: f64, &[surge, wet]: &[f32; 2]) -> Settings {
        // Only the maximum starts over at a block boundary.
        self.maximum = 0.0;
        let intensity = (1.0 - (1.0 - f64::from(surge)).powf(2.0)) * 0.7;
        Settings::new(rate, intensity, intensity, wet)
    }
    fn process<const N: usize>(&mut self, dry: [f64; N], s: &Settings) -> [f64; N] {
        let target = s.drive(peak(dry));
        self.slope =
            (self.slope + self.chase.advance(target, self.maximum, s)).clamp(-s.attack, s.decay);
        self.level = (self.level + self.slope / s.scale).clamp(0.0, 1.0);
        self.maximum = self
            .chase
            .acceleration
            .max(self.chase.velocity)
            .max(self.slope)
            .max(self.level);
        dry.map(|x| s.mix(x, self.maximum))
    }
}
