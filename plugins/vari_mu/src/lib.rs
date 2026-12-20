//! VariMu · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    linked::pressure::{Ballistics, Envelope},
    noise,
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 4>, metadata::METADATA);

#[derive(Clone, Copy)]
struct Settings {
    threshold: f64,
    makeup: f64,
    timing: Ballistics,
    output: f64,
    wet: f64,
}

impl Settings {
    fn new(params: &[f32]) -> Self {
        let threshold = 1.001 - (1.0 - (1.0 - f64::from(params[0])).powf(3.0));
        let gain = (1.0 / threshold).sqrt();
        let makeup = ((gain + gain.sqrt()) / 2.0).sqrt();
        let release = (1.15 - f64::from(params[1])).powf(5.0) * 32768.0 / 2.0;
        Self {
            threshold,
            makeup,
            timing: Ballistics::new(release, 1.),
            output: (makeup.sqrt() * f64::from(params[2])).min(1.0),
            wet: f64::from(params[3]),
        }
    }
}

struct Channel {
    // Two interleaved gain envelopes share a single peak detector.
    envelopes: [Envelope; 2],
    previous: f64,
    noise: i32,
    seed: u32,
}

impl Channel {
    fn stereo() -> [Self; 2] {
        [Self::new(0, 123456789), Self::new(850010, 987654321)]
    }

    fn new(noise: i32, seed: u32) -> Self {
        Self {
            envelopes: [Envelope::default(); 2],
            previous: 0.,
            noise,
            seed,
        }
    }

    fn process(
        &mut self,
        input: f64,
        lane: usize,
        settings: &Settings,
        output: Option<Precision>,
    ) -> f64 {
        let dry = noise::residue(input, &mut self.noise);
        let level = dry.abs().min(self.previous.abs());
        self.previous = dry;
        let gain =
            self.envelopes[lane].track_at(level * level, settings.threshold, settings.timing);
        let gain = (gain + gain.powf(2.0)) / 2.0;
        let Some(precision) = output else {
            return (settings.makeup * gain * settings.output - 1.) * settings.wet;
        };
        let wet = dry * settings.makeup * gain * settings.output;
        let mut output = dry * (1.0 - settings.wet) + wet * settings.wet;
        noise::xorshift(&mut self.seed);
        if precision.is_single() {
            noise::dither(&mut output, self.seed, 5.5e-36);
        }
        output
    }
}

struct State {
    left: Channel,
    right: Channel,
    lane: usize,
    detector: airwindows_dsp::resample::Parallel<Settings>,
}

impl Default for State {
    fn default() -> Self {
        let [left, right] = Channel::stereo();
        Self {
            left,
            right,
            lane: 0,
            detector: Default::default(),
        }
    }
}

impl Kernel<4> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        let [left, right] = Channel::stereo();
        Self {
            left,
            right,
            lane: 0,

            detector: airwindows_dsp::resample::Parallel::prepared(c),
        }
    }
    fn reset(&mut self) {
        [self.left, self.right] = Channel::stereo();
        self.lane = 0;
        self.detector.reset();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings::new(params);
        if rate == 44100. {
            for (l, r) in left.iter_mut().zip(right) {
                *l = self.left.process(*l, self.lane, &settings, Some(precision));
                *r = self
                    .right
                    .process(*r, self.lane, &settings, Some(precision));
                self.lane ^= 1;
            }
            return;
        }
        // Feed the interleaved envelope pair in each channel at the design
        // rate. Convert the gain change only, retaining full native audio.
        self.detector.start_at_zero(rate);
        for (l, r) in left.iter_mut().zip(right) {
            let input = [*l, *r];
            if let Some((samples, aligned)) = self.detector.capture(input, input, settings) {
                let s = &aligned;
                let gains = [
                    self.left.process(samples[0], self.lane, s, None),
                    self.right.process(samples[1], self.lane, s, None),
                ];
                self.lane ^= 1;
                self.detector.push(gains);
            }
            let (gain, dry) = self.detector.frame();
            *l = dry[0] * (1. + gain[0]);
            *r = dry[1] * (1. + gain[1]);
        }
    }
}
