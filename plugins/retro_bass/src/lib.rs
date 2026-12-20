//! RetroBass · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 1>, metadata::METADATA);

use airwindows_dsp::console::strip::RetroBass;

#[derive(Default)]
struct State {
    channels: [RetroBass<airwindows_dsp::clip::TimedCompensation>; 2],
    noise: noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let amount = math::Lowpass::new((f64::from(params[0]) * 0.5).powf(2.0), rate);
        for lane in &mut self.channels {
            lane.prepare(rate);
        }
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| self.channels[i].process_at(input[i], amount));
            [*l, *r] = self.noise.output_decorrelated(frame, precision);
        }
    }
}
