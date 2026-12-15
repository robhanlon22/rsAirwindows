//! Original Dynamics gain computer and zero-crossing gate.
use super::Dynamics;
#[derive(Debug, Default)]
struct Gate {
    negative: bool,
    count: u32,
    hold: f64,
}
impl Gate {
    fn update(&mut self, dry: f64, threshold: f64) -> f64 {
        if dry > 0.0 {
            if self.negative {
                self.count = (220.9 * 0.3) as u32;
            }
            self.negative = false;
        } else {
            self.count = (self.count + 1).min(220);
            self.negative = true;
        }
        let duration = f64::from(self.count);
        let trigger = if self.hold == 0.0 {
            dry.abs() > threshold
        } else {
            dry.abs() > threshold * 1.1 && self.hold < duration
        };
        self.hold = if trigger {
            duration
        } else {
            (self.hold - 0.028331119964586).max(0.0)
        };
        self.hold.min(1.0)
    }
    fn apply(&mut self, dry: f64, wet: f64, threshold: f64) -> f64 {
        let gain = self.update(dry, threshold);
        if gain == 0.0 {
            return 0.0;
        }
        if gain == 1.0 {
            return wet;
        }
        let curved = 1.0 - wet.abs().cos();
        let signed = if wet > 0.0 { curved } else { -curved };
        wet * gain + signed * (1.0 - gain)
    }
}
#[derive(Debug)]
struct Channel {
    target: [f64; 2],
    gain: [[f64; 2]; 2],
    gate: Gate,
}
impl Default for Channel {
    fn default() -> Self {
        Self {
            target: [1.0; 2],
            gain: [[1.0; 2]; 2],
            gate: Default::default(),
        }
    }
}
impl Channel {
    fn compress(&mut self, dry: f64, lane: usize, s: &Settings) -> f64 {
        let x = dry * s.drive;
        let sides = [(x + 1.0).max(0.0), (-x + 1.0).max(0.0)];
        for (target, value) in self.target.iter_mut().zip(sides) {
            *target = *target * (1.0 - s.speed) + value * value * s.speed;
        }
        let index = usize::from(x <= 0.0);
        let gain = &mut self.gain[lane];
        gain[index] = gain[index] * (1.0 - s.speed) + (1.0 / self.target[index]) * s.speed;
        let [positive, negative] = sides.map(|level| (level / 2.0).min(1.0));
        x * (gain[0] * positive + gain[1] * negative) / s.drive
    }
}
#[derive(Debug, Default)]
pub struct Classic {
    channels: [Channel; 2],
    lane: usize,
}
#[derive(Debug)]
pub struct Settings {
    drive: f64,
    speed: f64,
    gate: f64,
    wet: f64,
}
impl Dynamics<4> for Classic {
    type Settings = Settings;
    fn prepare<const N: usize>(
        &mut self,
        rate: f64,
        &[drive, speed, gate, wet]: &[f32; 4],
    ) -> Settings {
        Settings {
            drive: f64::from(drive).powf(5.0) * 35.0 + 1.0,
            speed: (f64::from(speed).powf(4.0) * 0.01 + 0.0005) / crate::math::scale(rate),
            gate: f64::from(gate).powf(3.0) / 3.0 + 0.00018,
            wet: f64::from(wet),
        }
    }
    fn process<const N: usize>(&mut self, dry: [f64; N], s: &Settings) -> [f64; N] {
        let lane = self.lane;
        self.lane ^= 1;
        std::array::from_fn(|i| {
            let channel = &mut self.channels[i];
            let compressed = channel.compress(dry[i], lane, s);
            let gated = channel.gate.apply(dry[i], compressed, s.gate);
            if s.wet == 1.0 {
                gated
            } else {
                gated * s.wet + dry[i] * (1.0 - s.wet)
            }
        })
    }
}
