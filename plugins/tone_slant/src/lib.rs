//! ToneSlant · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    filter: airwindows_dsp::delay::Window<512, true>,
    noise: noise::Stereo,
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
        let [voicing, highs] = params.map(f64::from);
        let width = voicing * 99. + 1.;
        let amount = highs * 2. - 1.;
        self.filter
            .tune(rate, 44100., [width, amount], width.ceil() as usize, |i| {
                let weight = (1. - i as f64 / width) / width;
                if i == 0 {
                    1. + (1. - 2. * weight) * amount
                } else {
                    -2. * weight * amount
                }
            });
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = self.filter.process(input);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
