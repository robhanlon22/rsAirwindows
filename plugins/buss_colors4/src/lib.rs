//! BussColors4 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, clip,
    convolution::{Tap, consoles},
    delay::History,
    math, noise, ramp, sag,
};
use metadata::MODES;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

struct Console {
    response: &'static [Tap],
    window: usize,
    input_db: f64,
    output_db: f64,
}

impl Console {
    const fn new(response: &'static [Tap], window: usize, input_db: f64, output_db: f64) -> Self {
        Self {
            response,
            window,
            input_db,
            output_db,
        }
    }
}

const CONSOLES: [Console; 8] = [
    Console::new(consoles::DARK, 4, -5.2, -0.3),
    Console::new(consoles::ROCK, 3, -6.2, 0.5),
    Console::new(consoles::LUSH, 5, -2.9, -0.7),
    Console::new(consoles::VIBE, 8, -1.1, -0.6),
    Console::new(consoles::HOLO, 5, -5.1, -0.2),
    Console::new(consoles::PUNCH, 7, -3.6, 0.3),
    Console::new(consoles::STEEL, 7, -2.3, 0.1),
    Console::new(consoles::TUBE, 6, -2.9, 0.9),
];

struct Settings {
    model: usize,
    input_gain: f64,
    output_gain: f64,
    window: usize,
    delays: [usize; 33],
}

impl Settings {
    fn new(rate: f64, color: f32, input: f32, output: f32) -> Self {
        let model = MODES.index(color);
        let console = &CONSOLES[model];
        let scale = math::scale(rate).clamp(1.0, 4.5);
        let gain = |db: f64| 10.0_f64.powf(db / 14.0);
        Self {
            model,
            input_gain: gain(console.input_db) * gain(f64::from(input) * 36.0 - 18.0),
            output_gain: gain(console.output_db) * gain(f64::from(output) * 36.0 - 18.0 + 3.3),
            window: (console.window as f64 * scale) as usize,
            delays: std::array::from_fn(|i| ((i + 1) as f64 * scale) as usize),
        }
    }
}

#[derive(Default)]
struct Channel {
    envelope: sag::Envelope<44>,
    slow_level: f64,
}

impl Channel {
    fn drive(&mut self, sample: f64) -> f64 {
        let magnitude = sample.abs();
        self.slow_level = (self.slow_level * 0.999 + magnitude).min(1.5);
        let shaped = if magnitude > clip::SINE_LIMIT {
            1.0
        } else {
            magnitude.sin()
        };
        if sample > 0.0 { shaped } else { -shaped }
    }

    fn response_level(&mut self, sample: f64, window: usize) -> f64 {
        let level = self.envelope.response(sample, window, 1e-6, 100.);
        level / window as f64 * (2.5 + self.slow_level)
    }
}

fn shape(colored: f64) -> f64 {
    let correction = 1.0 - colored.abs().cos();
    if colored > 0.0 {
        colored - correction
    } else {
        colored + correction
    }
}

#[derive(Default)]
struct State {
    gains: ramp::Gains<3>,
    colors: ramp::Crossfade<usize>,
    quiet: usize,
    last_model: usize,
    window: usize,
    channels: [Channel; 2],
    // Tap 33 reaches frame 148 at the maximum scale of 4.5. Write every frame
    // even at low rates so changing the tap spacing cannot revive old audio.
    history: History<[f64; 2], 149>,
    noise: noise::Stereo,
}

impl State {
    fn convolve(&mut self, input: [f64; 2], settings: &Settings, rate: f64) -> [f64; 2] {
        let driven =
            std::array::from_fn(|ch| self.channels[ch].drive(input[ch] * settings.input_gain));
        let level: [f64; 2] =
            std::array::from_fn(|ch| self.channels[ch].response_level(driven[ch], settings.window));
        self.history.push(driven);
        // Both responses read the same ordered history. Keep recording
        // and advancing the sag envelope only once during a model change.
        let output = self.colors.render(settings.model, rate, |model| {
            let mut output = driven;
            for (&delay, &tap) in settings.delays.iter().zip(CONSOLES[model].response) {
                let delayed = self.history.at(delay);
                for ch in 0..2 {
                    output[ch] += delayed[ch] * tap.gain(level[ch]);
                }
            }
            output
        });
        output.map(|x| shape(x) * settings.output_gain)
    }
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.gains = Default::default();
        self.colors = Default::default();
        self.quiet = 0;
        self.last_model = 0;
        self.window = 0;
        self.history.reset();
        self.channels = Default::default();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[color, input, output, wet] = params;
        let mut settings = Settings::new(rate, color, input, output);
        let targets = [settings.input_gain, settings.output_gain, f64::from(wet)];
        if self.window != settings.window {
            for channel in &mut self.channels {
                channel.envelope.resize(self.window, settings.window);
            }
            self.window = settings.window;
        }
        for (l, r) in left.iter_mut().zip(right) {
            // The longest tap is under one millisecond. Once both sides
            // have been quiet for that long a new attack belongs entirely
            // to the requested console, including its calibration gains.
            if self.quiet >= (rate * 0.001).ceil() as usize && self.last_model != settings.model {
                self.colors = Default::default();
                self.gains = Default::default();
            }
            self.last_model = settings.model;
            self.quiet = if l.abs().max(r.abs()) < 1e-8 {
                self.quiet.saturating_add(1)
            } else {
                0
            };
            let dry = self.noise.input(*l, *r);
            let [input_gain, output_gain, wet] = self.gains.follow(targets, rate);
            settings.input_gain = input_gain;
            settings.output_gain = output_gain;
            let processed = self.convolve(dry, &settings, rate);
            let mixed = math::mix(dry, processed, wet);
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}

#[test]
fn changing_the_sample_rate_cannot_restore_old_audio() {
    airwindows_validation::checks::assert_rate_return::<State, _>([0., 0.5, 0.5, 1.]);
}
