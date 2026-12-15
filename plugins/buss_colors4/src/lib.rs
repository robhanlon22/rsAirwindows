//! BussColors4 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Menu, Parameter, Precision, clip, math, noise};

const MODES: Menu = Menu::new(&[
    "Dark", "Rock", "Lush", "Vibe", "Holo", "Punch", "Steel", "Tube",
]);

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BussColors4",
    "rsbsc4",
    &[
        Parameter::new("Color", 0.0).menu(MODES),
        Parameter::new("Input Trim", 0.5)
            .linear(-18.0, 18.0)
            .unit("dB"),
        Parameter::new("Output Trim", 0.5)
            .linear(-18.0, 18.0)
            .unit("dB"),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

use airwindows_dsp::convolution::{Tap, consoles};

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
    console: &'static Console,
    input_gain: f64,
    output_gain: f64,
    window: usize,
    delays: [usize; 33],
    history_length: usize,
}

impl Settings {
    fn new(rate: f64, color: f32, input: f32, output: f32) -> Self {
        let console = &CONSOLES[MODES.index(color)];
        let scale = math::scale(rate).clamp(1.0, 4.5);
        let gain = |db: f64| 10.0_f64.powf(db / 14.0);
        Self {
            console,
            input_gain: gain(console.input_db) * gain(f64::from(input) * 36.0 - 18.0),
            output_gain: gain(console.output_db) * gain(f64::from(output) * 36.0 - 18.0 + 3.3),
            window: (console.window as f64 * scale) as usize,
            delays: std::array::from_fn(|i| ((i + 1) as f64 * scale) as usize),
            history_length: (34.0 * scale) as usize,
        }
    }
}

struct Channel {
    history: [f64; 154], // the direct sample plus 34 taps at 4.5x spacing
    envelope: [f64; 89],
    position: usize,
    control: f64,
    slow_level: f64,
}

impl Default for Channel {
    fn default() -> Self {
        Self {
            history: [0.0; 154],
            envelope: [0.0; 89],
            position: 0,
            control: 0.0,
            slow_level: 0.0,
        }
    }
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

    // Keep the original inclusive 44..0 traversal, including the shared
    // endpoint of the mirrored level history.
    fn response_level(&mut self, sample: f64, window: usize) -> f64 {
        let i = self.position;
        self.envelope[i] = sample.abs();
        self.envelope[i + 44] = self.envelope[i];
        self.control += self.envelope[i] / window as f64;
        self.control -= self.envelope[i + window] / window as f64;
        self.control = (self.control - 1e-6).clamp(0.0, 100.0);
        self.position = i.checked_sub(1).unwrap_or(44);
        self.control / window as f64 * (2.5 + self.slow_level)
    }

    fn convolve(&mut self, sample: f64, level: f64, settings: &Settings) -> f64 {
        self.history.copy_within(..settings.history_length, 1);
        self.history[0] = sample;
        let mut output = sample;
        for (&delay, &tap) in settings.delays.iter().zip(settings.console.response) {
            output += self.history[delay] * tap.gain(level);
        }
        output
    }

    fn process(&mut self, sample: f64, settings: &Settings) -> f64 {
        let driven = self.drive(sample * settings.input_gain);
        let level = self.response_level(driven, settings.window);
        let colored = self.convolve(driven, level, settings);
        let correction = 1.0 - colored.abs().cos();
        let shaped = if colored > 0.0 {
            colored - correction
        } else {
            colored + correction
        };
        shaped * settings.output_gain
    }
}

#[derive(Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[color, input, output, wet] = params;
        let settings = Settings::new(rate, color, input, output);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let processed = std::array::from_fn(|i| self.channels[i].process(dry[i], &settings));
            let mixed = math::mix(dry, processed, f64::from(wet));
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}
