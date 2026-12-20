//! Air4 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, air, console, math, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Calibrated<State, 4, air::Foreground, 44100>,
        4,
    >,
    metadata::METADATA
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    channels: [air::Predictor; 2],
    previous: [f64; 2],
}

fn darken(x: f64, previous: &mut f64, threshold: f64, ratio: f64) -> f64 {
    let slew = threshold * (*previous * *previous).cos();
    let history = math::release_near_dc(*previous, threshold);
    *previous = console::channel::limit(x.clamp(-1.0, 1.0), history, slew).clamp(-1.0, 1.0);
    x * (1.0 - ratio) + *previous * ratio
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let gains = air::Gains::new(params[0], params[1], 1.);
        let threshold = f64::from(params[2]).powf(2.0);
        let ratio = f64::from(params[3]);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.high_gain_input(*l, *r);
            let output = std::array::from_fn(|i| {
                let sample = self.channels[i].process(input[i], &gains);
                darken(sample, &mut self.previous[i], threshold, ratio)
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
