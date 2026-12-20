use super::{Dynamics, peak};
use crate::delay::{FractionalTap, Interval};
#[derive(Debug)]
pub struct SoftGate {
    previous: [f64; 2],
    history: [Interval; 2],
    memory: [f64; 2],
    gate: f64,
}
impl Default for SoftGate {
    fn default() -> Self {
        Self {
            previous: [0.0; 2],
            history: Default::default(),
            memory: [0.; 2],
            gate: 1.1,
        }
    }
}
#[derive(Debug)]
pub struct Settings {
    threshold: f64,
    recovery: f64,
    baseline: f64,
    invrec: f64,
    rate: f64,
    gap: FractionalTap,
}
impl SoftGate {
    fn follow<const N: usize>(&mut self, dry: [f64; N], slew: f64, s: &Settings) {
        if self.gate > 0.0 {
            self.gate = (self.gate - s.baseline) * s.invrec + s.baseline;
        }
        if slew > s.threshold {
            self.gate = 1.1;
        } else {
            self.gate *= s.invrec;
            if s.threshold > 0.0 {
                for x in dry {
                    self.gate += x.abs() / s.threshold * s.recovery;
                }
            }
        }
        self.gate = self.gate.max(0.0);
    }
}
impl Dynamics<3> for SoftGate {
    type Settings = Settings;
    fn prepare<const N: usize>(&mut self, sample_rate: f64, params: &[f32; 3]) -> Settings {
        let &[control_thresh, control_darken, control_silence] = params;
        let overallscale = crate::math::scale(sample_rate);
        let threshold = f64::powf(f64::from(control_thresh), 6.0);
        let mut recovery = f64::powf(f64::from(control_darken) * 0.5, 6.0);
        recovery = super::pole_rate(recovery, overallscale);
        let baseline = f64::powf(f64::from(control_silence), 6.0);
        let invrec: f64 = 1.0 - recovery;
        Settings {
            threshold,
            recovery,
            baseline,
            invrec,
            rate: sample_rate,
            gap: FractionalTap::new(overallscale - 1.),
        }
    }

    fn process<const N: usize>(&mut self, dry: [f64; N], s: &Settings) -> [f64; N] {
        let diff: [f64; N] =
            std::array::from_fn(|i| dry[i] - self.history[i].delay(self.previous[i], s.gap));
        self.follow(dry, peak(diff), s);
        std::array::from_fn(|i| {
            if self.gate < 1.0 {
                // The gate is also the low-pass coefficient. It can close
                // before the stored sample has followed the input to zero.
                self.previous[i] = if s.rate == 44100. && self.gate >= crate::math::NEAR_DC {
                    self.memory[i] = self.previous[i] + diff[i] * self.gate;
                    self.memory[i]
                } else {
                    crate::math::Lowpass::new(self.gate, s.rate)
                        .process(&mut self.memory[i], dry[i])
                };
                dry[i] * self.gate + self.previous[i] * (1.0 - self.gate)
            } else {
                self.previous[i] = dry[i];
                self.memory[i] = dry[i];
                dry[i]
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_decay<const N: usize>(input: [f64; N]) {
        for rate in [44_100., 192_000.] {
            for floor in [0.0_f64, 1e-8] {
                let mut gate = SoftGate::default();
                let settings = gate.prepare::<N>(rate, &[1., 1., 0.]);
                for _ in 0..(4096. * rate / 44100.) as usize {
                    gate.process(input, &settings);
                }
                let quiet = input.map(|x| floor.copysign(x));
                let initial = gate.process(quiet, &settings);
                assert!(initial.iter().all(|x| x.abs() > 0.01));
                for _ in 0..(4096. * rate / 44100.) as usize {
                    gate.process(quiet, &settings);
                }
                let tail = gate.process(quiet, &settings);
                for (sample, previous) in tail.into_iter().zip(gate.previous) {
                    assert!(sample.abs() < 1e-10, "{rate} Hz, floor {floor}, {tail:?}");
                    assert!(previous.abs() < 1e-10);
                }
                // A new change above threshold still opens the whole gate.
                let open = gate.prepare::<N>(rate, &[0.5, 1., 0.]);
                let mut step = quiet;
                step[0] = -0.25;
                assert_eq!(gate.process(step, &open), step);
            }
        }
    }

    #[test]
    fn closed_gate_releases_filtered_audio_in_mono_and_stereo() {
        check_decay([1. / 64.]);
        check_decay([1. / 64., -1. / 64.]);
    }

    #[test]
    fn partial_gate_preserves_the_original_smoothing_and_mix() {
        let mut gate = SoftGate {
            previous: [0.125, -0.25],
            gate: 0.5,
            ..Default::default()
        };
        let settings = gate.prepare::<2>(44_100., &[1., 0., 0.]);
        assert_eq!(gate.process([0.; 2], &settings), [0.03125, -0.0625]);
        assert_eq!(gate.previous, [0.0625, -0.125]);
    }
}
