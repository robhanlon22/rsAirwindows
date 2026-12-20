//! ChimeyGuitar · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, bezi, guitar, math, noise, ramp};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct Channel {
    detectors: [bezi::Envelope; 9],
    speaker: guitar::Speaker,
}

struct Settings {
    gains: [f64; 10],
    poles: usize,
    rate: f64,
    frequency: f64,
    output: f64,
}

#[derive(Debug, Default)]
struct State {
    bands: airwindows_dsp::ramp::Controls<10>,
    levels: airwindows_dsp::ramp::Controls<1>,
    selection: airwindows_dsp::stages::Selection<20>,
    block_tail: usize,
    eq: guitar::Stack<9>,
    channels: [Channel; 2],
    speed: ramp::Targets<1>,
    noise: noise::Stereo,
}

const INITIAL_SPEED: f64 = 0.0002;

impl State {
    fn compress(&mut self, frame: [f64; 2], step: f64, settings: &Settings) -> [f64; 2] {
        // Each band detector follows every stage on its channel. Carry
        // the total across stages and start over on each new frame.
        let gains = self.bands.follow(settings.gains, settings.rate);
        let [output] = self.levels.follow([settings.output], settings.rate);
        let mut levels = [0.0; 2];
        let frame = self
            .selection
            .process(settings.poles, settings.rate, frame, |stage, frame| {
                self.eq.shape(
                    stage,
                    frame,
                    &gains,
                    settings.frequency,
                    0.618033988749894,
                    |ch, band, partial| {
                        levels[ch] += self.channels[ch].detectors[band].track(partial.abs(), step);
                        partial * (1.0 - (levels[ch] * 0.01).min(1.0))
                    },
                )
            });
        std::array::from_fn(|ch| self.channels[ch].speaker.process(frame[ch].sin()) * output)
    }
}
impl Kernel<10> for State {
    fn set_block_tail(&mut self, frames: usize) {
        self.block_tail = frames;
    }

    fn reset(&mut self) {
        self.bands = Default::default();
        self.levels = Default::default();
        self.selection = Default::default();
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
        let span = ramp::Span::take(&mut self.block_tail, left.len());
        let scale = math::scale(rate);
        let settings = Settings {
            gains: guitar::voicing(params),
            rate,
            poles: (f64::from(params[0]).powf(2.0) * 20.0) as usize,
            frequency: 0.9 / scale,
            output: f64::from(params[9]),
        };
        let step = ((f64::from(params[8]).powf(4.0) * 0.5 + INITIAL_SPEED) / scale).min(1.0);
        let quiet = self.eq.prepare(settings.poles, left, right, |stage| {
            // The stages share one detector per band. Retire those
            // detectors only after the entire stack has been idle.
            if stage == 0 {
                for channel in &mut self.channels {
                    channel.detectors = Default::default();
                }
            }
        });
        let high = f64::from(params[6]).powf(scale);
        let low = f64::from(params[7]).powf(scale + 3.);
        for (channel, silent) in self.channels.iter_mut().zip(quiet) {
            channel
                .speaker
                .prepare_at(low, high, left.len(), silent, rate);
        }
        let speed = self.speed.update_in(span, [step]);
        for (l, r, ramp) in span.frames(left, right) {
            let [step] = speed.at_or_hold(ramp);
            let input = self.noise.high_gain_input(*l, *r);
            let output = self.compress(input, step, &settings);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
