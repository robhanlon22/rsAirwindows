//! ChimeyGuitar · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, bezi, guitar, math, noise, ramp};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

#[derive(Debug, Default)]
struct Channel {
    detectors: [bezi::Envelope; 9],
    speaker: guitar::Speaker,
}

struct Settings {
    gains: [f64; 10],
    poles: usize,
    frequency: f64,
    high: f64,
    low: f64,
    output: f64,
}

#[derive(Debug, Default)]
struct State {
    eq: guitar::Stack<9>,
    channels: [Channel; 2],
    speed: ramp::Targets<1>,
    noise: noise::Stereo,
}

const INITIAL_SPEED: f64 = 0.0002;

impl State {
    fn compress(&mut self, mut frame: [f64; 2], step: f64, settings: &Settings) -> [f64; 2] {
        // Each band detector follows every stage on its channel. Carry
        // the total across stages and start over on each new frame.
        let mut levels = [0.0; 2];
        for stage in 0..settings.poles {
            frame = self.eq.shape(
                stage,
                frame,
                &settings.gains,
                settings.frequency,
                0.618033988749894,
                |ch, band, partial| {
                    levels[ch] += self.channels[ch].detectors[band].track(partial.abs(), step);
                    partial * (1.0 - (levels[ch] * 0.01).min(1.0))
                },
            );
        }
        std::array::from_fn(|ch| {
            self.channels[ch]
                .speaker
                .process(frame[ch].sin(), settings.low, settings.high)
                * settings.output
        })
    }
}
impl Kernel<10> for State {
    fn reset(&mut self) {
        self.eq.clear();
        self.channels = Default::default();
        self.noise = Default::default();
        self.speed = Default::default();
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
        let step = ((f64::from(params[8]).powf(4.0) * 0.5 + INITIAL_SPEED) / scale).min(1.0);
        self.eq.prepare(settings.poles, left.len(), |_| {});
        let speed = self.speed.update([step]);
        for (l, r, ramp) in ramp::frames(left, right) {
            let [step] = speed.at(ramp);
            let input = self.noise.input(*l, *r);
            let output = self.compress(input, step, &settings);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
