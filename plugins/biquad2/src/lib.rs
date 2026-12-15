//! Biquad2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision, biquad,
    filters::{classic::Mode, limits::Direct},
    math, noise,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Biquad2",
    "rsbiqe",
    &[
        Parameter::new("Type", 1.0).curve(biquad::filter_type),
        Parameter::new("Freq", 0.5).curve(|x| x * x * 0.9999 + 0.0001),
        Parameter::new("Q", 0.5).curve(|x| x * x * 49.99 + 0.01),
        Parameter::new("Output", 1.0),
        Parameter::new("Inv/Wet", 1.0).linear(-1.0, 1.0),
    ],
);

struct Controls {
    frequency: f64,
    resonance: f64,
    output: f64,
    wet: f64,
}

impl Default for Controls {
    fn default() -> Self {
        Self {
            frequency: 0.0015,
            resonance: 0.001,
            output: 1.0,
            wet: 1.0,
        }
    }
}

impl Controls {
    fn approach(&mut self, target: &Self, scale: f64) {
        let speed = if self.frequency < target.frequency {
            500000.0
        } else {
            50000.0
        };
        let slow = speed / self.resonance * scale;
        self.frequency = (self.frequency * slow + target.frequency) / (slow + 1.0);
        let fast = 1000.0 * scale;
        let chase = |current: f64, next: f64| (current * fast + next) / (fast + 1.0);
        self.resonance = chase(self.resonance, target.resonance);
        self.output = chase(self.output, target.output);
        self.wet = chase(self.wet, target.wet);
    }
}

#[derive(Default)]
struct State {
    controls: Controls,
    filter: Direct,
    history: [[f64; 10]; 2],
    noise: noise::Stereo,
}

fn smooth(history: &mut [f64; 10], sample: f64, weights: &[f64; 10]) -> f64 {
    history.copy_within(..9, 1);
    history[0] = sample.clamp(-1.0, 1.0);
    let mut result = history[0] * weights[0];
    for i in 1..10 {
        result += history[i] * weights[i];
    }
    result.clamp(-1.0, 1.0).asin().clamp(-1.0, 1.0)
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[mode, frequency, q, output, mix] = params;
        let scale = math::scale(sample_rate);
        let mode = Mode::from_control(mode);
        let amount = f64::from(frequency * frequency);
        let resonance = (f64::from(q * q) * 49.99 + 0.01).max(1.0);
        let target = Controls {
            frequency: (amount * 0.39 / scale).max(0.0015 / scale),
            resonance,
            output: if matches!(mode, Mode::Lowpass | Mode::Highpass) {
                f64::from(output) / resonance.sqrt()
            } else {
                f64::from(output)
            },
            wet: f64::from(mix) * 2.0 - 1.0,
        };
        let length = if matches!(mode, Mode::Lowpass | Mode::Bandpass) {
            1.0
        } else {
            (1.0 - amount) * 10.0
        };
        let weights =
            std::array::from_fn(|i| (length - i as f64).clamp(0.0, 1.0) / length.max(1.0));
        let controls = &mut self.controls;
        let mut tuning = mode.tune(controls.frequency, controls.resonance);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let old_frequency = controls.frequency;
            let old_resonance = controls.resonance;
            controls.approach(&target, scale);
            // Normalization depends on both K and Q. Reusing the old
            // denominator after Q settles can put the poles outside the unit circle.
            if controls.frequency != old_frequency || controls.resonance != old_resonance {
                tuning = mode.tune(controls.frequency, controls.resonance);
            }
            let filtered = self.filter.filter(dry.map(f64::sin), tuning);
            let frame = std::array::from_fn(|ch| {
                let sample = smooth(&mut self.history[ch], filtered[ch], &weights);
                let level = sample * controls.output;
                if controls.wet < 1.0 {
                    level * controls.wet + dry[ch] * (1.0 - controls.wet.abs())
                } else {
                    level
                }
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DESCRIPTOR;

    #[test]
    fn rising_cutoff_with_settled_resonance_cannot_poison_feedback() {
        for single in [false, true] {
            let mut processor = (DESCRIPTOR.create)();
            let mut run = |frequency, level: f64, len| {
                let params = [0.25, frequency, 1.0, 1.0, 1.0];
                let mut left = vec![level; len];
                let mut right = vec![-level; len];
                if single {
                    processor.process_f32(44_100.0, &params, &mut left, &mut right);
                } else {
                    processor.process(44_100.0, &params, &mut left, &mut right);
                }
                let mut peak = 0.0_f64;
                for (frame, (l, r)) in left.iter().zip(&right).enumerate() {
                    assert!(
                        l.is_finite() && r.is_finite(),
                        "single={single} frame={frame}: {l}, {r}"
                    );
                    peak = peak.max(l.abs()).max(r.abs());
                }
                peak
            };
            // Wait until Q rounds to the same value on every sample. A
            // long block then lets cutoff move far from its initial value.
            for _ in 0..64 {
                run(0.0, 0.03, 1024);
            }
            run(1.0, 0.125, 8192);
            run(1.0, 0.0, 8192);
            let tail = run(1.0, 0.0, 1024);
            assert!(tail < 1.0e-5, "single={single} tail={tail}");
        }
    }
}
