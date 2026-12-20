//! DeRez4 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    de_rez::{Clock, Signal, Stereo, Tone},
    noise,
    stages::StereoSilence,
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::resample::Serial<State, 4, 44100>;

#[derive(Default)]
struct State {
    filters: Stereo<Signal>,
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
        let amount = airwindows_dsp::ramp::engagement(f64::from(down_rez));
        self.filters
            .prepare_with(&tone, amount, left.len(), |held, _| {
                *held = Signal::default();
            });
        self.silence.visit(left, right, |l, r, quiet| {
            let speed = if self.filters.retune() {
                clock.step
            } else {
                self.previous
            };
            let [output, trim] = self
                .controls
                .follow([output, Clock::new(speed).trim], sample_rate);
            let raw = [*l, *r];
            let dry = self.noise.input(*l, *r);
            let processed = self
                .filters
                .process(raw, quiet, dry, &tone, |_, points, held, x, level| {
                    if level == 0. {
                        self.previous = 0.;
                        return Signal::default();
                    }
                    points.shorten(*held, self.previous, speed);
                    points.advance(x, speed);
                    let mut reduced = points.interpolate(trim, speed);
                    reduced.sample /= trim;
                    *held = points.transition(reduced);
                    let mut grain = *held;
                    grain.sample *= level;
                    grain
                })
                .map(|x| x * output);
            if amount > 0. {
                self.previous = speed;
            }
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
