//! Cabs2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Cabs2",
    "rscab2",
    &[
        Parameter::new("Lowpass", 1.0),
        Parameter::new("Hipass", 0.0),
    ],
);

#[derive(Default, Clone, Copy)]
struct Pole {
    angle: f64,
    position: f64,
}

impl Pole {
    fn lowpass(&mut self, input: f64, rate: f64) -> f64 {
        self.angle = self.angle * (1.0 - rate) + (input - self.position) * rate;
        let predicted = (self.position + self.angle * rate) * (1.0 - rate);
        let output = predicted + input * rate;
        self.position = predicted + output * rate;
        output
    }
}

#[derive(Default)]
struct Channel {
    high: [Pole; 21],
    low: [Pole; 13],
    high_active: bool,
    low_active: bool,
}

impl Channel {
    fn process(&mut self, mut input: f64, high: f64, low: f64) -> f64 {
        if high > 0.0 {
            let mut bass = input;
            for stage in &mut self.high {
                bass = stage.lowpass(bass, high);
                input -= bass * (1.0 / 21.0);
            }
        } else if self.high_active {
            self.high.fill(Pole::default());
        }
        self.high_active = high > 0.0;
        if low < 1.0 {
            for stage in &mut self.low {
                input = stage.lowpass(input, low);
            }
        } else if self.low_active {
            self.low.fill(Pole::default());
        }
        self.low_active = low < 1.0;
        input
    }
}

#[derive(Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [low, high] = params.map(f64::from);
        let scale = math::scale(sample_rate);
        let low = low.max(0.002).powf(scale);
        let high = high.powf(scale + 2.0);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|ch| self.channels[ch].process(dry[ch], high, low));
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
