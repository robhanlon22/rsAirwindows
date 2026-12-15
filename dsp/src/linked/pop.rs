use super::{Dynamics, peak};
use std::f64::consts::FRAC_PI_2;

#[derive(Debug)]
pub struct Compression {
    threshold: f64,
    attack: f64,
    release: f64,
}
impl Compression {
    pub fn new(threshold: f32, attack: f32, release: f32, scale: f64) -> Self {
        Self {
            threshold: f64::from(threshold).powf(4.0),
            attack: 1.0 / ((f64::from(attack).powf(3.0) * 5000.0 + 500.0) * scale),
            release: 1.0 / ((f64::from(release).powf(5.0) * 50000.0 + 500.0) * scale),
        }
    }
}
#[derive(Debug)]
pub struct Compressor([f64; 2]);
impl Default for Compressor {
    fn default() -> Self {
        Self([1.0; 2])
    }
}
impl Compressor {
    pub fn gains<const N: usize>(&mut self, dry: [f64; N], s: &Compression) -> [f64; 2] {
        for (gain, x) in self.0.iter_mut().zip(dry) {
            if x.abs() > s.threshold {
                *gain -= *gain * s.attack;
                *gain += s.threshold / x.abs() * s.attack;
            } else {
                *gain = *gain * (1.0 - s.release) + s.release;
            }
        }
        if N == 2 {
            // Both tests intentionally run, even if the first gain crosses the second.
            let [l, r] = &mut self.0;
            if *l > *r {
                *l -= *l * s.attack;
            }
            if *r > *l {
                *r -= *r * s.attack;
            }
        }
        self.0 = self.0.map(|x| x.clamp(0.0, 1.0));
        self.0
    }
}
#[derive(Debug)]
pub struct Pop {
    compressor: Compressor,
    gate: f64,
}
impl Default for Pop {
    fn default() -> Self {
        Self {
            compressor: Default::default(),
            gate: 1.0,
        }
    }
}
#[derive(Debug)]
pub struct Settings {
    compressor: Compression,
    comp_ratio: f64,
    gate_thresh: f64,
    gate_ratio: f64,
    gate_sustain: f64,
    gate_release: f64,
}
impl Pop {
    fn gate_gain(&mut self, level: f64, s: &Settings) -> f64 {
        if level > s.gate_thresh {
            self.gate = s.gate_sustain;
        } else {
            self.gate *= 1.0 - s.gate_release;
        }
        self.gate = self.gate.max(0.0);
        if self.gate < FRAC_PI_2 {
            1.0 - s.gate_ratio + self.gate.sin() * s.gate_ratio
        } else {
            1.0
        }
    }
}
impl Dynamics<8> for Pop {
    type Settings = Settings;

    fn prepare<const N: usize>(&mut self, sample_rate: f64, params: &[f32; 8]) -> Settings {
        let &[
            threshold,
            ratio,
            attack,
            release,
            gate,
            gate_ratio,
            sustain,
            gate_release,
        ] = params;
        let scale = crate::math::scale(sample_rate);
        Settings {
            compressor: Compression::new(threshold, attack, release, scale),
            comp_ratio: 1.0 - (1.0 - f64::from(ratio)).powf(2.0),
            gate_thresh: f64::from(gate).powf(4.0),
            gate_ratio: 1.0 - (1.0 - f64::from(gate_ratio)).powf(2.0),
            gate_sustain: FRAC_PI_2 * (f64::from(sustain) + 1.0).powf(4.0),
            gate_release: 1.0 / ((f64::from(gate_release).powf(5.0) * 500000.0 + 500.0) * scale),
        }
    }
    fn process<const N: usize>(&mut self, dry: [f64; N], s: &Settings) -> [f64; N] {
        let gains = self.compressor.gains(dry, &s.compressor);
        let gate = self.gate_gain(peak(dry), s);
        std::array::from_fn(|i| dry[i] * (1.0 - s.comp_ratio + gains[i] * s.comp_ratio) * gate)
    }
}
