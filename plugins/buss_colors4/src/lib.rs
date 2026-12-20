//! BussColors4 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, clip,
    convolution::{
        StereoHistory, Tap, consoles,
        preamp::{Colored, Transfer},
    },
    math, noise, ramp, sag,
};
use metadata::MODES;

airwindows_dsp::plugin!(stereo, Colored<State,Trim>, metadata::METADATA);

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

#[derive(Clone, Copy)]
struct Settings {
    model: usize,
    input_gain: f64,
    output_gain: f64,
}

impl Settings {
    fn new(color: f32, input: f32, output: f32) -> Self {
        let model = MODES.index(color);
        let console = &CONSOLES[model];
        let gain = |db: f64| 10.0_f64.powf(db / 14.0);
        Self {
            model,
            input_gain: gain(console.input_db) * gain(f64::from(input) * 36.0 - 18.0),
            output_gain: gain(console.output_db) * gain(f64::from(output) * 36.0 - 18.0 + 3.3),
        }
    }
}

#[derive(Default)]
struct Channel {
    slow_level: f64,
}

impl Channel {
    fn drive(&mut self, sample: f64) -> f64 {
        let magnitude = sample.abs();
        self.slow_level = (self.slow_level * 0.999 + magnitude).min(1.5);
        saturate(sample)
    }
}

// At the 44.1 kHz design clock each console observes 3 to 8 samples.
// Fork only the detector, since both models share the same driven input
// and convolution history. Changing the old model's divisor at the start
// of a fade would jump its gain before the new response is audible.
#[derive(Default, Clone)]
struct Detector {
    window: usize,
    envelopes: [sag::Envelope<8>; 2],
}

impl Detector {
    fn levels(&mut self, samples: [f64; 2], channels: &[Channel; 2], window: usize) -> [f64; 2] {
        if self.window != window {
            for env in &mut self.envelopes {
                env.resize(self.window, window);
            }
            self.window = window;
        }
        std::array::from_fn(|ch| {
            let value = self.envelopes[ch].response(samples[ch], window, 1e-6, 100.);
            value / window as f64 * (2.5 + channels[ch].slow_level)
        })
    }
}

fn saturate(sample: f64) -> f64 {
    let magnitude = sample.abs();
    let shaped = if magnitude > clip::SINE_LIMIT {
        1.
    } else {
        magnitude.sin()
    };
    if sample > 0. { shaped } else { -shaped }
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
struct Trim {
    gains: ramp::Levels<3>,
    quiet: usize,
    target: Option<([f32; 3], Settings)>,
}

impl Trim {
    fn follow(&mut self, raw: [f64; 2], params: &[f32; 4], rate: f64) -> (Settings, f64, bool) {
        let &[color, input, output, wet] = params;
        let key = [color, input, output];
        let mut fresh = false;
        let mut s = match self.target {
            Some((old, s)) if old == key => s,
            _ => {
                let s = Settings::new(color, input, output);
                // On a new attack after a full impulse of silence a
                // different model starts at its calibration gains.
                if self.quiet >= (rate * 0.001).ceil() as usize
                    && self.target.is_some_and(|(_, old)| old.model != s.model)
                {
                    self.gains = Default::default();
                    fresh = true;
                }
                self.target = Some((key, s));
                s
            }
        };
        self.quiet = if raw[0].abs().max(raw[1].abs()) < 1e-8 {
            self.quiet.saturating_add(1)
        } else {
            0
        };
        let targets = [s.input_gain, s.output_gain, f64::from(wet)];
        let [input, output, wet] = self.gains.follow(targets, rate);
        s.input_gain = input;
        s.output_gain = output;
        (s, wet, fresh)
    }
}
impl Transfer for Trim {
    fn sample(&mut self, input: [f64; 2], params: &[f32; 4], rate: f64) -> [f64; 2] {
        let (s, wet, _) = self.follow(input, params, rate);
        let driven = input.map(|x| shape(saturate(x * s.input_gain)) * s.output_gain);
        math::mix(input, driven, wet)
    }
}

#[derive(Default)]
struct State {
    trim: Trim,
    colors: ramp::Crossfade<usize>,
    detectors: [Detector; 2],
    channels: [Channel; 2],
    history: StereoHistory<33>,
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
        for (l, r) in left.iter_mut().zip(right) {
            let (s, wet, fresh) = self.trim.follow([*l, *r], params, rate);
            if fresh {
                self.colors = Default::default();
            }
            let dry = self.noise.high_gain_input(*l, *r);
            let driven = std::array::from_fn(|ch| self.channels[ch].drive(dry[ch] * s.input_gain));
            let colored = self.colors.render_shaped(
                s.model,
                rate,
                &mut self.detectors,
                math::smoothstep,
                |model, detector| {
                    let console = &CONSOLES[model];
                    let level = detector.levels(driven, &self.channels, console.window);
                    self.history.colored(driven, level, console.response)
                },
            );
            self.history.record(driven);
            let output = colored.map(|x| shape(x) * s.output_gain);
            [*l, *r] = self.noise.output(math::mix(dry, output, wet), precision);
        }
    }
}

#[test]
fn changing_the_sample_rate_cannot_restore_old_audio() {
    airwindows_validation::checks::assert_rate_return::<Colored<State, Trim>, _>([
        0., 0.5, 0.5, 1.,
    ]);
}
