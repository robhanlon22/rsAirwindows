//! Shape · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, biquad, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Calibrated<State, 2, State, 96000>,
        2,
    >,
    metadata::METADATA
);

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

impl airwindows_dsp::resample::Direct<2> for State {
    fn direct(input: [f64; 2], p: &[f32; 2]) -> [f64; 2] {
        let dry = 1. - (2. * f64::from(p[0]) - 1.).abs();
        input.map(|x| x * dry)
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
            let input = self.noise.high_gain_input(*l, *r);
            let filtered = self.filter.process(input);
            let frame = std::array::from_fn(|i| curve.apply(input[i], filtered[i]));
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
