//! ToTape6 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    biquad::TransposedState,
    clip,
    direct::CleanKernel,
    filters::{Bandpass, Coefficients},
    noise,
    resample::FrameReturn,
    tape::{self, tone},
};

type Clocked = airwindows_dsp::resample::Return<State, 6, 5>;
type Effect = airwindows_dsp::ramp::Continuous<
    Clocked,
    6,
    0b111111,
    airwindows_dsp::ramp::Reversible<0b11100>,
>;
airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA; clean = Clean);

#[derive(Debug, Default)]
struct State {
    deck: Deck,
    noise: noise::Stereo,
}

#[derive(Debug, Default)]
struct Deck {
    transport: tape::LinkedFlutter,
    channels: [Channel; 2],
    bank: usize,
}

#[derive(Debug, Default)]
struct Channel {
    banks: [Bank; 2],
    previous: f64,
}

#[derive(Debug, Default)]
struct Bank {
    mid: f64,
    head: f64,
    resonance: TransposedState,
    signal: TransposedState,
}

struct Settings {
    trim: f64,
    motion: tape::LinkedSettings,
    gain: f64,
    roll: f64,
    depth: f64,
    damping: f64,
    resonance: Coefficients,
    signal: Coefficients,
    output: f64,
}

impl Bank {
    fn process(&mut self, input: f64, settings: &Settings) -> (f64, f64) {
        self.mid = self.mid * (1.0 - settings.roll) + input * settings.roll;
        self.head += input * 0.05;
        self.head -= self.head * self.head * self.head * settings.damping;
        self.head = self
            .resonance
            .filter(self.head.sin(), settings.resonance)
            .clamp(-1.0, 1.0)
            .asin();
        let signal = self
            .signal
            .filter(input.sin(), settings.signal)
            .clamp(-1.0, 1.0)
            .asin();
        (signal, input - self.mid)
    }

    fn suppress(&mut self, amount: f64) {
        if self.head > amount {
            self.head -= amount;
        }
        if self.head < -amount {
            self.head += amount;
        }
    }
}

fn saturate(input: f64) -> f64 {
    let sample = input.clamp(-1.0, 1.0);
    let drive = sample.abs().powf(0.25);
    if drive > 0.0 {
        (sample * drive * std::f64::consts::PI * 0.5).sin() / drive
    } else {
        sample
    }
}

impl Channel {
    fn process(&mut self, input: f64, active: usize, settings: &Settings) -> f64 {
        const LIMIT: f64 = 0.99;
        let (signal, highs) = self.banks[active].process(input, settings);
        let residual = input - signal;
        let mut softened = signal * settings.gain;
        if highs != 0.0 {
            softened -= tone::loss(highs);
        }
        for bank in &mut self.banks {
            bank.suppress((1.0 - softened.abs()) * 0.00013);
        }
        let head = (self.banks[0].head + self.banks[1].head) * settings.depth;
        let wet = (saturate(softened + head) + residual) * settings.output;
        let (_, current) =
            clip::soften_pair(self.previous, wet, LIMIT, 1.0 - 0.6180339887498949, || {});
        self.previous = current;
        current.clamp(-LIMIT, LIMIT)
    }
}

impl Settings {
    fn new(params: &[f32; 6]) -> Self {
        let &[input, soften, head, flutter, output, _] = params;
        let gain = 10.0_f64.powf((f64::from(input) - 0.5) * 24.0 / 20.0);
        // Attenuate before flutter. Apply positive drive only to the filtered signal.
        Self {
            trim: gain.min(1.0),
            motion: tape::LinkedSettings::new(flutter, 1.),
            gain: gain.max(1.0),
            roll: 1.0 - f64::from(soften).powf(2.0) * 0.45,
            depth: f64::from(head) * 0.25 * gain,
            damping: 0.12,
            resonance: Coefficients::tune::<Bandpass>(0.007, 0.0009),
            signal: Coefficients::tune::<Bandpass>(0.032, 0.0007),
            output: 10.0_f64.powf((f64::from(output) - 0.5) * 24.0 / 20.0),
        }
    }
}

impl Deck {
    fn reset(&mut self) {
        self.transport.reset();
        self.channels = Default::default();
        self.bank = 0;
    }

    fn process(&mut self, dry: [f64; 2], seed: u32, settings: &Settings) -> [f64; 2] {
        let input = self
            .transport
            .process(dry.map(|x| x * settings.trim), seed, &settings.motion);
        let frame =
            std::array::from_fn(|i| self.channels[i].process(input[i], self.bank, settings));
        self.bank ^= 1;
        frame
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.deck.reset();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        debug_assert_eq!(sample_rate, 44_100.);
        let settings = Settings::new(params);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.high_gain_input(*l, *r);
            let frame = self.deck.process(dry, self.noise.left, &settings);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

struct Clean {
    clock: FrameReturn<6, 5>,
    deck: Deck,
    initial: u32,
    seed: u32,
    settings: Option<([f32; 6], Settings)>,
}

impl CleanKernel<6> for Clean {
    const MIN_RATE: f64 = 8000.;
    const SEEDED: bool = true;
    const DRY: Option<(usize, f32)> = Some((5, 0.));

    fn prepare(rate: f64, seed: Option<u32>) -> Self {
        // Xorshift has an absorbing zero state.
        let initial = seed
            .filter(|&s| s != 0)
            .unwrap_or_else(|| noise::Stereo::default().left);
        Self {
            clock: FrameReturn::new(rate),
            deck: Deck::default(),
            initial,
            seed: initial,
            settings: None,
        }
    }

    fn reset(&mut self) {
        self.clock.reset();
        self.deck.reset();
        self.seed = self.initial;
        self.settings = None;
    }

    fn frame(&mut self, input: [f64; 2], controls: &[[f32; 2]; 6]) -> [f64; 2] {
        self.clock
            .process(input, controls.map(|pair| pair[0]), |dry, params| {
                let settings = match &self.settings {
                    Some((last, settings)) if last == params => settings,
                    _ => &self.settings.insert((*params, Settings::new(params))).1,
                };
                let wet = self.deck.process(dry, self.seed, settings);
                noise::xorshift(&mut self.seed);
                wet
            })
    }
}
