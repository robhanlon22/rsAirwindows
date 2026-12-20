//! Pop · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    delay::{FractionalTap, History, TapHistory},
    linked::pressure::{Ballistics, Envelope},
    math, noise,
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 3>, metadata::METADATA);

const DELAY_AT_44100: usize = 1450;
const MAX_DELAY: usize = DELAY_AT_44100 * 192_000 / 44_100;

struct Channel {
    detectors: [Envelope; 2],
    history: TapHistory<5, 1, 32>,
    thicken: f64,
    punch: [f64; 5],
}
impl Default for Channel {
    fn default() -> Self {
        Self {
            detectors: Default::default(),
            history: TapHistory::default(),
            thicken: 1.0,
            punch: [1.; 5],
        }
    }
}
struct Settings {
    threshold: f64,
    makeup: f64,
    timing: Ballistics,
    age: f64,
    offset: f64,
    wet: f64,
}
impl Channel {
    fn quietest(&mut self, x: f64) -> f64 {
        self.history.push([x]);
        let mut history = self.history.frames();
        let [last] = history.next().unwrap_or([x]);
        let mut lowest = if x.abs() > last.abs() { last } else { x };
        for ([sample], divisor) in history.zip([1.99, 1.98, 1.97, 1.96]) {
            if lowest.abs() > sample.abs() {
                lowest = (lowest + sample) / divisor;
            }
        }
        lowest.abs()
    }
    fn process(&mut self, dry: f64, delayed: f64, lane: usize, s: &Settings) -> f64 {
        let x = dry * self.thicken + delayed * (1.0 - self.thicken);
        let quiet = self.quietest(x);
        let gain = self.detectors[lane].track_at(quiet, s.threshold, s.timing);
        let coefficient = s.offset + gain.powf(2.0);
        let driven = x * s.makeup;
        let punch = (0.95 - (driven * 0.08).abs()).max(0.65);
        // Feedback already incurs one host frame. Delay only the remainder.
        self.punch.copy_within(..4, 1);
        self.punch[0] = 1.0 - s.wet + s.wet * (coefficient / 5.0 + punch);
        let i = s.age as usize;
        let f = s.age.fract();
        self.thicken = self.punch[i] * (1. - f) + self.punch[i + 1] * f;
        saturate(driven * coefficient, coefficient)
    }
}
fn saturate(x: f64, gain: f64) -> f64 {
    let magnitude = x.abs().min(1.2533141373155);
    let shaped = (magnitude * magnitude).sin() / if magnitude == 0.0 { 1.0 } else { magnitude };
    if x > 0.0 {
        x * gain + shaped * (1.0 - gain)
    } else {
        x * gain - shaped * (1.0 - gain)
    }
}

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    channels: [Channel; 2],
    lane: usize,
    delay: History<[f64; 2], { MAX_DELAY + 3 }>,
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        self.noise = Default::default();
        self.channels = Default::default();
        self.lane = 0;
        self.delay.reset();
    }
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_intenst, control_output, control_dry_wet] = params;
        let overallscale = math::scale(sample_rate);
        let high_gain_offset = f64::powf(f64::from(control_intenst), 2.0) * 0.023;
        let threshold: f64 = 1.001 - (1.0 - f64::powf(1.0 - f64::from(control_intenst), 5.0));
        let mu_makeup_gain = f64::sqrt(1.0 / threshold);
        let release = f64::from(control_intenst) * 100000.0 + 300000.0;
        let delay = FractionalTap::new(DELAY_AT_44100 as f64 * overallscale);
        let output = f64::from(control_output);
        let wet = f64::from(control_dry_wet);

        for channel in &mut self.channels {
            channel.history.prepare(overallscale);
        }
        let settings = Settings {
            threshold,
            age: overallscale - 1.,
            makeup: mu_makeup_gain,
            timing: Ballistics::new(release, overallscale),
            offset: high_gain_offset,
            wet,
        };
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            self.delay.push(dry);
            let delayed: [f64; 2] = std::array::from_fn(|ch| delay.read(|i| self.delay.at(i)[ch]));
            let frame = std::array::from_fn(|i| {
                self.channels[i].process(dry[i], delayed[i], self.lane, &settings) * output
            });
            self.lane ^= 1;
            [*l, *r] = self.noise.output(math::mix(dry, frame, wet), precision);
        }
    }
}

#[test]
fn changing_the_sample_rate_cannot_restore_old_audio() {
    airwindows_validation::checks::assert_rate_return::<State, _>([0., 1., 1.]);
}
