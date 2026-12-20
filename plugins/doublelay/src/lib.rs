//! Doublelay · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, clip,
    delay::{PreparedHistory as Recording, emphasis},
    math, noise,
    pitch::detune::{Timing, Voice, speeds},
    ramp::{Control, Crossfade},
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

// One second at the highest supported host rate.
const DELAY_FRAMES: usize = 192_004;

#[derive(Debug, Default)]
struct Delay {
    history: Recording<[f64; 2], DELAY_FRAMES>,
    heads: [Crossfade<usize>; 2],
    banks: [[airwindows_dsp::delay::TapBank<1, 1>; 2]; 2],
}

impl Delay {
    fn reset(&mut self) {
        self.heads = Default::default();
        self.history.reset();
    }

    fn process(
        &mut self,
        input: [f64; 2],
        taps: [usize; 2],
        grid: &airwindows_dsp::delay::DelayGrid,
        rate: f64,
    ) -> [f64; 2] {
        self.history.push(input);
        std::array::from_fn(|ch| {
            let (a, b, mix) = self.heads[ch].advance(taps[ch], rate);
            let frames = self.history.recorded();
            let first = frames.channel(&self.banks[ch][0].sequence(grid, a)[0], ch);
            if a == b {
                first
            } else {
                first * (1. - mix)
                    + frames.channel(&self.banks[ch][1].sequence(grid, b)[0], ch) * mix
            }
        })
    }
}

#[derive(Debug, Default)]
struct Feedback {
    previous: [f64; 2],
    loop_delay: airwindows_dsp::pitch::FeedbackDelay,
    amount: Control,
    dc: [f64; 2],
}

impl Feedback {
    // Remove subsonic energy from the return. With both delays at zero,
    // full feedback otherwise integrates even a single unipolar impulse.
    fn returns(&mut self, dc_cut: f64, target: f64, rate: f64) -> [f64; 2] {
        let amount = self.amount.at_rate(target, rate);
        let direct = amount * 0.6180339887498949;
        let cross = amount * (1.0 - 0.6180339887498949);
        let previous = self.loop_delay.read(self.previous, rate);
        let [l, r] = std::array::from_fn(|ch| {
            self.dc[ch] = math::one_pole(self.dc[ch], previous[ch], dc_cut);
            previous[ch] - self.dc[ch]
        });
        // Apply the knee only to the signal recirculating in the loop.
        [l * direct + r * cross, r * direct + l * cross].map(|x| clip::soft_limit(x, 0.5))
    }
}

#[derive(Debug, Default)]
struct State {
    timing: Timing,
    emphasis: emphasis::Filter,
    voices: [Voice; 2],
    delay: Delay,
    feedback: Feedback,
    mix: Control,
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            timing: Default::default(),
            emphasis: Default::default(),
            voices: std::array::from_fn(|_| Voice::prepared(c)),
            delay: Delay {
                history: Recording::prepared(c),
                heads: Default::default(),
                banks: Default::default(),
            },
            feedback: Default::default(),
            mix: Default::default(),
            noise: Default::default(),
        }
    }
    fn reset(&mut self) {
        self.delay.reset();
        for voice in &mut self.voices {
            voice.reset();
        }
        self.feedback = Feedback::default();
        self.emphasis = Default::default();
        self.mix = Control::default();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[detune, left_time, right_time, feedback, wet] = params;
        // At 44.1 kHz the longest tap is 44,099 frames and the
        // unison voice supplies the last sample of the echo.
        let range = 44099.;
        let taps = [left_time, right_time].map(|t| (t * range) as usize);
        let timing = self.timing.retune(rate);
        let [speed_l, speed_r] = speeds(detune);
        let dc_cut = std::f64::consts::TAU * 5.0 / rate;
        let wet = f64::from(wet);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let [a, b] = self.emphasis.process(dry, &timing.emphasis);
            let [fl, fr] = self.feedback.returns(dc_cut, f64::from(feedback), rate);
            let input = [a + fl, b + fr];
            let [a, b] = self.delay.process(input, taps, &timing.grid, rate);
            self.feedback.previous = [
                self.voices[0].at_rate(a, speed_l, timing),
                self.voices[1].at_rate(b, speed_r, timing),
            ];
            let frame = math::mix(dry, self.feedback.previous, self.mix.at_rate(wet, rate));
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[test]
fn changing_a_tap_keeps_the_other_channel_and_the_recent_lap() {
    let mut delay = Delay::default();
    let grid = airwindows_dsp::delay::DelayGrid::new(44100.);
    for _ in 1..DELAY_FRAMES {
        delay.process([0.; 2], [0, 1], &grid, 44100.);
    }
    assert_eq!(delay.process([1., 2.], [0, 1], &grid, 44100.), [1., 0.]);
    let [l, r] = delay.process([3., 4.], [1, 1], &grid, 44100.);
    assert!(l > 2.97 && l < 3.);
    assert_eq!(r, 2.);
    assert_eq!(delay.process([5., 6.], [0, 1], &grid, 44100.), [5., 4.]);
    delay.reset();
    for _ in 0..DELAY_FRAMES {
        assert_eq!(
            delay.process([0.; 2], [DELAY_FRAMES - 1, 2], &grid, 44100.),
            [0.; 2]
        );
    }
}
