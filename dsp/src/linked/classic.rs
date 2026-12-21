//! Original Dynamics gain computer and zero-crossing gate.
use super::Dynamics;
use crate::{gate::ZeroCrossing, stages::SilentFrames};

#[derive(Debug)]
struct Channel {
    target: [f64; 2],
    gain: [[f64; 2]; 2],
    gate: ZeroCrossing,
    silence: SilentFrames,
}
impl Default for Channel {
    fn default() -> Self {
        Self {
            target: [1.0; 2],
            gain: [[1.0; 2]; 2],
            gate: ZeroCrossing::default(),
            silence: SilentFrames::default(),
        }
    }
}
impl Channel {
    #[inline]
    fn compress(&mut self, dry: f64, lane: usize, s: &Settings) -> f64 {
        let x = dry * s.drive;
        let sides = [(x + 1.0).max(0.0), (-x + 1.0).max(0.0)];
        for (target, value) in self.target.iter_mut().zip(sides) {
            // A one-sided input can leave the unused detector decaying
            // into subnormals. Its next active update adds at least
            // s.speed, enough to round away this floor.
            *target = (*target * (1.0 - s.speed) + value * value * s.speed).max(1e-30);
        }
        let index = usize::from(x <= 0.0);
        let gain = &mut self.gain[lane];
        // Sparse sign reversals can add almost one to the same gain
        // on every visit. Bound the stored multiplier as in ButterComp.
        gain[index] =
            (gain[index] * (1.0 - s.speed) + (1.0 / self.target[index]) * s.speed).min(4.);
        // The positive denormal guard would otherwise leave the
        // other gain frozen during silence.
        if self.silence.past_hold() {
            let idle = index ^ 1;
            gain[idle] = gain[idle] * (1.0 - s.speed) + (1. / self.target[idle].max(1.)) * s.speed;
        }

        let [positive, negative] = sides.map(|level| (level / 2.0).min(1.0));
        x * (gain[0] * positive + gain[1] * negative) / s.drive
    }
}
#[derive(Debug, Default)]
pub struct Classic {
    speed: super::Pole,
    channels: [Channel; 2],
    lane: usize,
}
#[derive(Debug)]
pub struct Settings {
    drive: f64,
    speed: f64,
    scale: f64,
    gate: f64,
    wet: f64,
}
impl Settings {
    fn drive(value: f32) -> f64 {
        f64::from(value).powf(5.0) * 35.0 + 1.0
    }
}

impl Dynamics<4> for Classic {
    type Settings = Settings;
    fn observe_input<const N: usize>(&mut self, raw: [f64; N]) {
        for (channel, sample) in self.channels.iter_mut().zip(raw) {
            channel.silence.advance(sample);
        }
    }

    fn prepare<const N: usize>(
        &mut self,
        rate: f64,
        &[drive, speed, gate, wet]: &[f32; 4],
    ) -> Settings {
        Settings {
            drive: Settings::drive(drive),
            speed: self.speed.at(
                f64::from(speed).powf(4.0) * 0.01 + 0.0005,
                crate::math::scale(rate),
            ),
            scale: crate::math::scale(rate),
            gate: f64::from(gate).powf(3.0) / 3.0 + 0.00018,
            wet: f64::from(wet),
        }
    }
    fn edit<const N: usize>(
        &mut self,
        rate: f64,
        old: &[f32; 4],
        p: &[f32; 4],
        s: &mut Self::Settings,
    ) {
        if old[1..3] == p[1..3] {
            s.drive = Settings::drive(p[0]);
            s.wet = f64::from(p[3]);
        } else {
            *s = self.prepare::<N>(rate, p);
        }
    }
    fn process<const N: usize>(&mut self, dry: [f64; N], s: &Settings) -> [f64; N] {
        let lane = self.lane;
        self.lane ^= 1;
        std::array::from_fn(|i| {
            let channel = &mut self.channels[i];
            let compressed = channel.compress(dry[i], lane, s);
            channel.gate.track_at(dry[i], s.gate, s.scale);
            let gated = channel.gate.apply(compressed);
            if s.wet == 1.0 {
                gated
            } else {
                gated * s.wet + dry[i] * (1.0 - s.wet)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_rare_sign_change_cannot_charge_one_gain_forever() {
        let mut comp = Classic::default();
        let settings = comp.prepare::<2>(44100., &[1., 1., 0., 1.]);
        for _ in 0..64 {
            for _ in 0..1023 {
                comp.process([0.75, -0.75], &settings);
            }
            comp.process([-0.0002, 0.0002], &settings);
        }
        for (i, channel) in comp.channels.iter().enumerate() {
            assert_eq!(channel.gain[1][1 - i], 4.);
        }
        for _ in 0..65536 {
            comp.observe_input([0.; 2]);
            comp.process([5e-8; 2], &settings);
        }
        for channel in &comp.channels {
            for gain in channel.gain.iter().flatten() {
                assert!((gain - 1.).abs() < 1e-5, "{gain}");
            }
        }
    }

    #[test]
    fn signals_below_the_guard_level_are_still_input() {
        let mut comp = Classic::default();
        for _ in 0..4096 {
            comp.observe_input([1e-12, 0.]);
        }
        assert!(!comp.channels[0].silence.past_hold());
        assert!(comp.channels[1].silence.past_hold());
    }

    #[test]
    fn the_unused_detector_stays_normal_without_changing_the_next_reciprocal() {
        let mut comp = Classic::default();
        for rate in [44100., 192000.] {
            let settings = comp.prepare::<2>(rate, &[1., 0., 0., 1.]);
            let mut ch = Channel {
                target: [f64::MIN_POSITIVE; 2],
                ..Channel::default()
            };
            ch.compress(0.75, 0, &settings);
            assert!(ch.target[1].is_normal());
            ch.compress(-1e-20, 1, &settings);
            assert_eq!(ch.target[1], settings.speed);
        }
    }
}
