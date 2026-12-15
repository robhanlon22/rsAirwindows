//! Biquad2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, biquad, filters, math, noise};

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
    filter: filters::sections::MovingFilter,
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
        let mode = biquad::filter_type(f64::from(mode)) as i32;
        let amount = f64::from(frequency * frequency);
        let resonance = (f64::from(q * q) * 49.99 + 0.01).max(1.0);
        let target = Controls {
            frequency: (amount * 0.39 / scale).max(0.0015 / scale),
            resonance,
            output: if mode < 3 {
                f64::from(output) / resonance.sqrt()
            } else {
                f64::from(output)
            },
            wet: f64::from(mix) * 2.0 - 1.0,
        };
        let length = if matches!(mode, 1 | 3) {
            1.0
        } else {
            (1.0 - amount) * 10.0
        };
        let weights =
            std::array::from_fn(|i| (length - i as f64).clamp(0.0, 1.0) / length.max(1.0));
        let controls = &mut self.controls;
        let mut k = (std::f64::consts::PI * controls.frequency).tan();
        let mut norm = 1.0 / (1.0 + k / controls.resonance + k * k);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let old_frequency = controls.frequency;
            let old_resonance = controls.resonance;
            controls.approach(&target, scale);
            if controls.frequency != old_frequency {
                k = (std::f64::consts::PI * controls.frequency).tan();
            }
            // The original refreshes normalization at block start and when Q moves.
            if controls.resonance != old_resonance {
                norm = 1.0 / (1.0 + k / controls.resonance + k * k);
            }
            let filtered =
                self.filter
                    .process(dry.map(f64::sin), mode, k, controls.resonance, norm);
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
