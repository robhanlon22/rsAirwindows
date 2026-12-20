//! SlewSonic · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    filters::{
        Lowpass,
        sections::{Slew, Tuning},
    },
    math, noise,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    filter: Slew,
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
        let [mute, bright] = params.map(f64::from);
        let scale = math::scale(sample_rate);
        let frequency = ((mute * 20000.0 + 5000.0) / sample_rate).min(0.499);
        let tuning = Tuning::new::<Lowpass>(frequency, [2.2469796, 0.80193774, 0.55495813, 0.5]);
        let levels = math::stage_mix(bright);
        self.filter.prepare(&tuning, levels, [left, right]);
        if bright == 0. {
            for (l, r) in left.iter_mut().zip(right) {
                let input = self.noise.input(*l, *r);
                [*l, *r] = self
                    .noise
                    .output(input.map(|x| x.clamp(-1., 1.)), precision);
            }
            return;
        }
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = self.filter.process_at(input, scale);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
