//! ChimeyGuitar · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, bezi, guitar, math, noise, ramp};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ChimeyGuitar",
    "rscgtr",
    &[
        Parameter::new("Compres", 0.5),
        Parameter::new("Presnce", 0.8),
        Parameter::new("High", 0.7),
        Parameter::new("Mid", 0.5),
        Parameter::new("Low", 0.7),
        Parameter::new("Sub", 0.4),
        Parameter::new("HSpeakr", 0.8),
        Parameter::new("LSpeakr", 0.4),
        Parameter::new("Speed", 0.3),
        Parameter::new("Output", 1.0),
    ],
);

#[derive(Debug, Default)]
struct Channel {
    detectors: [bezi::Envelope; 9],
    speaker: guitar::Speaker,
}

impl Channel {
    fn compress(
        &mut self,
        eq: &mut guitar::Stack<9>,
        channel: usize,
        mut sample: f64,
        step: f64,
        settings: &Settings,
    ) -> f64 {
        // The detector for a band follows every stage. The sum carries across
        // stages but starts over for each new sample.
        let mut level = 0.0;
        for stage in 0..settings.poles {
            sample = eq.stage(channel, stage).shape(
                sample,
                &settings.gains,
                settings.frequency,
                0.618033988749894,
                |band, partial| {
                    level += self.detectors[band].track(partial.abs(), step);
                    partial * (1.0 - (level * 0.01).min(1.0))
                },
            );
        }
        self.speaker
            .process(sample.sin(), settings.low, settings.high)
            * settings.output
    }
}

struct Settings {
    gains: [f64; 10],
    poles: usize,
    frequency: f64,
    high: f64,
    low: f64,
    output: f64,
}

#[derive(Debug)]
struct State {
    eq: guitar::Stack<9>,
    channels: [Channel; 2],
    speed: f64,
    noise: noise::Stereo,
}

const INITIAL_SPEED: f64 = 0.0002;

impl Default for State {
    fn default() -> Self {
        Self {
            eq: Default::default(),
            channels: Default::default(),
            speed: INITIAL_SPEED,
            noise: Default::default(),
        }
    }
}

impl Kernel<10> for State {
    fn reset(&mut self) {
        self.eq.clear();
        self.channels = Default::default();
        self.noise = Default::default();
        self.speed = INITIAL_SPEED;
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = math::scale(rate);
        let settings = Settings {
            gains: guitar::voicing(params),
            poles: (f64::from(params[0]).powf(2.0) * 20.0) as usize,
            frequency: 0.9 / scale,
            high: f64::from(params[6]).powf(scale),
            low: f64::from(params[7]).powf(scale + 3.0),
            output: f64::from(params[9]),
        };
        let previous = self.speed;
        self.speed = ((f64::from(params[8]).powf(4.0) * 0.5 + INITIAL_SPEED) / scale).min(1.0);
        for (l, r, ramp) in ramp::frames(left, right) {
            let step = ramp.between(previous, self.speed);
            let input = self.noise.input(*l, *r);
            let output = std::array::from_fn(|ch| {
                self.channels[ch].compress(&mut self.eq, ch, input[ch], step, &settings)
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
