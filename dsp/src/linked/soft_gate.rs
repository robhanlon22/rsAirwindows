use super::{Dynamics, peak};
#[derive(Debug)]
pub struct SoftGate {
    previous: [f64; 2],
    gate: f64,
}
impl Default for SoftGate {
    fn default() -> Self {
        Self {
            previous: [0.0; 2],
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
        recovery /= overallscale;
        let baseline = f64::powf(f64::from(control_silence), 6.0);
        let invrec: f64 = 1.0 - recovery;
        Settings {
            threshold,
            recovery,
            baseline,
            invrec,
        }
    }

    fn process<const N: usize>(&mut self, dry: [f64; N], s: &Settings) -> [f64; N] {
        let diff: [f64; N] = std::array::from_fn(|i| dry[i] - self.previous[i]);
        self.follow(dry, peak(diff), s);
        std::array::from_fn(|i| {
            if self.gate < 1.0 {
                self.previous[i] += diff[i] * self.gate;
                dry[i] * self.gate + self.previous[i] * (1.0 - self.gate)
            } else {
                self.previous[i] = dry[i];
                dry[i]
            }
        })
    }
}
