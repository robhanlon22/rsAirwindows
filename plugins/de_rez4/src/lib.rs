//! DeRez4 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    de_rez::{Clock, Signal, Stereo, Tone},
    noise,
    ramp::Switch,
    stages::StereoSilence,
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::resample::Serial<State, 4, 44100>;

#[derive(Default)]
struct State {
    filters: Stereo,
    held: [Signal; 2],
    capture: Switch,
    controls: airwindows_dsp::ramp::Controls<2>,
    previous: f64,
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
        let tone = Tone::new(bright, bass);
        let output = f64::from(output);
        let clock = Clock::new(f64::from(down_rez).powf(3.));
        self.filters.prepare(&tone, clock.step > 0., left.len());
        self.silence.visit(left, right, |l, r, quiet| {
            let [output, trim] = self.controls.follow([output, clock.trim], sample_rate);
            let raw = [*l, *r];
            let dry = self.noise.input(*l, *r);
            let level = self.capture.advance(clock.step > 0., sample_rate);
            let processed = self
                .filters
                .process(raw, quiet, dry, &tone, |ch, points, x| {
                    if clock.step > 0. {
                        points.shorten(self.held[ch], self.previous, clock.step);
                        points.advance(x, clock.step);
                        let mut reduced = points.interpolate(trim, clock.step);
                        reduced.sample /= trim;
                        self.held[ch] = points.transition(reduced);
                    }
                    if level == 0. {
                        Signal::default()
                    } else {
                        let mut grain = self.held[ch];
                        grain.sample *= level;
                        grain
                    }
                })
                .map(|x| x * output);
            self.previous = clock.step;
            [*l, *r] = self.noise.output_decorrelated(processed, precision);
        });
    }
}

#[test]
fn repeated_short_gaps_release_bassis_and_the_sample_clock() {
    let flat = [1., 1., 0., 1.];
    for (on, off) in [
        ([1., 1., 0.5, 1.], flat),
        ([0.25, 1., 0., 1.], [0., 1., 0., 1.]),
    ] {
        airwindows_validation::checks::assert_sparse_release::<Effect, _>(on, off);
    }
}
