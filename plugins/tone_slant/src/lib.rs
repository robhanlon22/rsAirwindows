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
        let (l, lt) = left.as_chunks_mut::<2>();
        let (r, rt) = right.as_chunks_mut::<2>();
        for (l, r) in l.iter_mut().zip(r) {
            let mut next = self.noise.clone();
            next.advance();
            let dry = [self.noise.input(l[0], r[0]), next.input(l[1], r[1])];
            for (i, frame) in self.filter.process_pair(dry).into_iter().enumerate() {
                [l[i], r[i]] = self.noise.output(frame, precision);
            }
        }
        for (l, r) in lt.iter_mut().zip(rt) {
            let input = self.noise.input(*l, *r);
            let frame = self.filter.process(input);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
