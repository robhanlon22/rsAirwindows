//! DeRez4 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    de_rez::{Clock, Stereo, Tone},
    math, noise,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    filters: Stereo,
    noise: noise::Stereo,
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[down_rez, bright, bass, output] = params;
        let scale = math::scale(sample_rate);
        let tone = Tone::new(bright, bass, scale);
        let output = f64::from(output);
        let clock = Clock::new(f64::from(down_rez).powf(2.0 + scale));
        self.filters.prepare(&tone, clock.step > 0., left.len());
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let processed = self
                .filters
                .process(dry, &tone, |_, points, x| {
                    if clock.step > 0. {
                        points.advance(x, clock.step);
                        points.interpolate(clock.trim) / clock.trim
                    } else {
                        0.
                    }
                })
                .map(|x| x * output);
            [*l, *r] = self.noise.output_decorrelated(processed, precision);
        }
    }
}
