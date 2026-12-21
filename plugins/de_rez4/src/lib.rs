//! DeRez4 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    de_rez::{Signal, Stereo, Tone, period},
    math, noise,
    ramp::{Control, Crossfade},
    stages::{Resume, StereoSilence},
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::resample::Serial<State, 4, 44100>;

#[derive(Default)]
struct State {
    filters: Stereo<[Capture; 2]>,
    change: Crossfade<usize>,
    period: usize,
    output: Control,
    silence: StereoSilence,
    noise: noise::Stereo,
}

/// Two points define a straight segment. Count ticks exactly even at
/// the slowest settings, where summing 1 / period can slip a sample.
#[derive(Default, Clone, Copy)]
struct Capture {
    previous: [Signal; 2],
    current: [Signal; 2],
    age: usize,
    period: usize,
}

impl Capture {
    fn resume(heads: &mut [Self; 2], change: &Resume) {
        for head in heads {
            match change {
                Resume::Reset => *head = Self::default(),
                Resume::Release(quiet) => {
                    for (ch, &missed) in quiet.iter().enumerate() {
                        if missed > 0 {
                            head.previous[ch] = Signal::default();
                            head.current[ch] = Signal::default();
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn tick(&mut self, input: [Signal; 2], period: usize) -> [Signal; 2] {
        if self.period != period {
            // Keep the progress of the copied clock on the new grid.
            self.age = (self.age as u64 * period as u64 / self.period.max(1) as u64) as usize;
            self.period = period;
        }
        self.age += 1;
        if self.age == period {
            self.previous = std::mem::replace(&mut self.current, input);
            self.age = 0;
        }
        let trim = 1. / (1. + 1. / period as f64);
        let weight = self.age as f64 / period as f64 * trim;
        std::array::from_fn(|ch| {
            let mut x = self.previous[ch].segment(self.current[ch], weight);
            x.sample /= trim;
            x
        })
    }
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
        let requested = period(f64::from(down_rez).powf(3.));
        let amount = airwindows_dsp::ramp::engagement(f64::from(down_rez));
        self.filters
            .prepare(&tone, amount, left.len(), Capture::resume);
        self.silence.visit(left, right, |l, r, quiet| {
            if self.filters.retune() {
                self.period = requested;
            }
            let output = self.output.at_rate(output, sample_rate);
            let raw = [*l, *r];
            let dry = self.noise.input(*l, *r);
            let processed = self
                .filters
                .process(raw, quiet, dry, &tone, |heads, input, level| {
                    if level == 0. {
                        self.change = Crossfade::default();
                        return [Signal::default(); 2];
                    }
                    // A one-tick edit must not move all later captures.
                    // Keep both sets of points live until one clock wins.
                    let (a, b, mix) = self.change.prepare(self.period, sample_rate, heads);
                    let mut frame = heads[0].tick(input, a);
                    if a != b {
                        let next = heads[1].tick(input, b);
                        let mix = math::smoothstep(mix);
                        for (x, y) in frame.iter_mut().zip(next) {
                            *x = x.mix(y, mix);
                        }
                    }
                    for x in &mut frame {
                        x.sample *= level;
                    }
                    frame
                })
                .map(|x| x * output);
            [*l, *r] = self.noise.output_decorrelated(processed, precision);
        });
    }
}

#[test]
fn adjacent_capture_divisions_keep_their_distinct_points_and_gain() {
    for (rate, expected) in [
        (0.79, [0., 0., 1., 3., 4., 6.]),
        (0.83, [0., 2., 4., 6., 8., 10.]),
    ] {
        let mut state = State::default();
        let mut left = [1., 2., 3., 4., 5., 6.].map(|x| x / 16.);
        let mut right = left.map(|x| -x);
        state.render(
            Precision::Double,
            44100.,
            &[rate, 1., 0., 1.],
            &mut left,
            &mut right,
        );
        assert_eq!(left, expected.map(|x| x / 16.));
        assert_eq!(right, left.map(|x| -x));
    }
}

#[test]
fn a_reversed_one_tick_edit_keeps_the_running_capture_in_phase() {
    let edge = 0.5_f32.cbrt();
    for [old, other] in [
        [edge.next_down(), edge.next_up()],
        [edge.next_up(), edge.next_down()],
    ] {
        let mut fixed = State::default();
        let mut edited = State::default();
        for i in 0..512 {
            let x = 0.25 * (std::f64::consts::TAU * 9793. * f64::from(i) / 44100.).sin();
            let sample = |state: &mut State, rate| {
                let mut left = [x];
                state.render(
                    Precision::Double,
                    44100.,
                    &[rate, 1., 0., 1.],
                    &mut left,
                    &mut [-x],
                );
                left[0]
            };
            let a = sample(&mut fixed, old);
            let b = sample(&mut edited, if i == 200 { other } else { old });
            if i == 200 {
                assert!((a - b).abs() < 0.0005);
            } else {
                assert_eq!(a, b);
            }
        }
    }
}

#[test]
fn the_longest_interval_never_loses_a_tick() {
    let mut capture = Capture::default();
    for _ in 0..2 {
        for _ in 1..999999 {
            capture.tick([Signal::default(); 2], 999999);
        }
        assert_eq!(capture.age, 999998);
        capture.tick([Signal::default(); 2], 999999);
        assert_eq!(capture.age, 0);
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
