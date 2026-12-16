//! Shape · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, biquad, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

#[derive(Default)]
struct State {
    filter: biquad::Ultrasonic,
    noise: noise::Stereo,
}

struct Curve {
    shape: f64,
    gain: f64,
    offset: f64,
    compensation: f64,
}

impl Curve {
    fn new([amount, bias]: [f32; 2]) -> Self {
        let shape = -(f64::from(amount) * 2.0 - 1.0);
        let offset = f64::from(bias) * 2.0 - 1.0;
        let mut gain = shape.abs() + 0.01;
        let compensation = if shape > 0.0 {
            gain += 0.99;
            offset.sin()
        } else if shape < 0.0 {
            offset.asin()
        } else {
            0.0
        };
        Self {
            shape,
            gain,
            offset,
            compensation,
        }
    }

    fn apply(&self, input: f64, filtered: f64) -> f64 {
        let x = (filtered * self.gain + self.offset).clamp(-1.0, 1.0);
        let shaped = if self.shape > 0.0 {
            x.sin()
        } else if self.shape < 0.0 {
            x.asin()
        } else {
            x
        };
        let wet = self.shape.abs();
        (shaped - self.compensation) / self.gain * wet + input * (1.0 - wet)
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let curve = Curve::new(*params);
        self.filter.configure(rate);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let filtered = self.filter.process(input);
            let frame = std::array::from_fn(|i| curve.apply(input[i], filtered[i]));
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
