//! VariMu · Airwindows (MIT)
use crate::{math, Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "VariMu",
    "rsvari",
    &[
        Parameter::new("Intensty", 0.0),
        Parameter::new("Speed", 0.5),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

struct Envelope {
    speed: f64,
    gain: f64,
}

impl Envelope {
    fn update(&mut self, power: f64, settings: &Settings) -> f64 {
        let speed = self.speed;
        if power > settings.threshold {
            let attack = speed.sqrt();
            let target = (settings.threshold / power).max(settings.threshold);
            self.gain = (self.gain * (attack - 1.0) + target) / attack;
        } else {
            let release = speed * speed;
            self.gain = (self.gain * (release - 1.0) + 1.0) / release;
        }
        // At high sample rates and maximum Speed, the target can be below one
        // sample. Negative smoothing weights then amplify previous gain errors.
        let next = speed * (speed - 1.0) + power * settings.release + settings.fastest;
        self.speed = (next / speed).max(1.0);
        (self.gain + self.gain.powf(2.0)) / 2.0
    }
}

struct Settings {
    threshold: f64,
    makeup: f64,
    release: f64,
    fastest: f64,
    output: f64,
    wet: f64,
}

impl Settings {
    fn new(rate: f64, params: &[f32]) -> Self {
        let threshold = 1.001 - (1.0 - (1.0 - f64::from(params[0])).powf(3.0));
        let gain = (1.0 / threshold).sqrt();
        let makeup = ((gain + gain.sqrt()) / 2.0).sqrt();
        let release = (1.15 - f64::from(params[1])).powf(5.0) * 32768.0 / (2.0 * math::scale(rate));
        Self {
            threshold,
            makeup,
            release,
            fastest: release.sqrt(),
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
    fn new(noise: i32, seed: u32) -> Self {
        Self {
            envelopes: std::array::from_fn(|_| Envelope {
                speed: 10000.0,
                gain: 1.0,
            }),
            previous: 0.0,
            noise,
            seed,
        }
    }

    fn process(
        &mut self,
        input: f64,
        lane: usize,
        settings: &Settings,
        precision: crate::Precision,
    ) -> f64 {
        let dry = crate::noise::residue(input, &mut self.noise);
        let level = dry.abs().min(self.previous.abs());
        self.previous = dry;
        let gain = self.envelopes[lane].update(level * level, settings);
        let wet = dry * settings.makeup * gain * settings.output;
        let mut output = dry * (1.0 - settings.wet) + wet * settings.wet;
        crate::noise::xorshift(&mut self.seed);
        if precision.is_single() {
            crate::noise::dither(&mut output, self.seed, 5.5e-36);
        }
        output
    }
}

struct State {
    left: Channel,
    right: Channel,
    lane: usize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            left: Channel::new(0, 123456789),
            right: Channel::new(850010, 987654321),
            lane: 0,
        }
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings::new(rate, params);
        for (l, r) in left.iter_mut().zip(right) {
            *l = self.left.process(*l, self.lane, &settings, precision);
            *r = self.right.process(*r, self.lane, &settings, precision);
            self.lane ^= 1;
        }
    }
}
