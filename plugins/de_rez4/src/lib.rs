//! DeRez4 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    de_rez::{Clock, Stereo, Tone},
    math, noise,
    stages::StereoSilence,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    filters: Stereo,
    silence: StereoSilence,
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
        self.silence.visit(left, right, |l, r, quiet| {
            let raw = [*l, *r];
            let dry = self.noise.input(*l, *r);
            let processed = self
                .filters
                .process(raw, quiet, dry, &tone, |_, points, x| {
                    if clock.step > 0. {
                        points.advance(x, clock.step);
                        let mut reduced = points.interpolate(clock.trim);
                        reduced.sample /= clock.trim;
                        reduced
                    } else {
                        Default::default()
                    }
                })
                .map(|x| x * output);
            [*l, *r] = self.noise.output_decorrelated(processed, precision);
        });
    }
}

#[test]
fn repeated_short_gaps_release_bright_bassis_and_the_sample_clock() {
    let flat = [1., 1., 0., 1.];
    for (on, off) in [
        ([1., 0., 0., 1.], flat),
        ([1., 1., 0.5, 1.], flat),
        ([0.25, 1., 0., 1.], [0., 1., 0., 1.]),
    ] {
        airwindows_validation::checks::assert_sparse_release::<State, _>(on, off);
    }
}
