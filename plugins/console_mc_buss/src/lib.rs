//! ConsoleMCBuss · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, console::m, math, noise, ramp};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("ConsoleMCBuss", "rscmcb", &[Parameter::new("Master", 1.0)]);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    sub: m::SubFilter<4>,
    master: m::Master,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = math::scale(sample_rate);
        self.master.prepare(params[0], scale);
        let trim = 0.001 / scale;
        for (l, r, ramp) in ramp::frames(left, right) {
            let input = self.noise.input(*l, *r);
            let sub = self.sub.process(input, trim);
            let input = std::array::from_fn(|i| input[i] - sub[i]);
            let output = self.master.process(input, ramp);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
