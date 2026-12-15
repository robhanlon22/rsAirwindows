//! SubTight · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "SubTight",
    "rssbtg",
    &[Parameter::new("Trim", 0.3), Parameter::new("Steep", 0.5)],
);

#[derive(Default)]
struct State {
    sub: [[f64; 16]; 2],
    noise: noise::Stereo,
}

fn remove_sub(input: f64, stages: &mut [f64], trim: f64) -> f64 {
    let mut sub = input * trim;
    for stage in stages.iter_mut() {
        sub = math::bass_stage(stage, sub);
    }
    if stages.len() % 2 == 1 {
        sub = -sub;
    }
    input - sub.clamp(-0.25, 0.25) * 16.0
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
        let [trim, steep] = params.map(f64::from);
        let slope = steep.powf(2.0);
        let stages = ((slope * 16.0) as usize).max(1);
        let trim = (trim * 0.3 + slope * 0.2).powf(stages as f64) / math::scale(rate);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame =
                std::array::from_fn(|i| remove_sub(input[i], &mut self.sub[i][..stages], trim));
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
