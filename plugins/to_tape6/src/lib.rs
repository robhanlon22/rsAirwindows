//! ToTape6 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision,
    biquad::TransposedState,
    clip,
    filters::{Bandpass, Coefficients},
    math, noise,
    tape::{self, tone},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ToTape6",
    "rstotu",
    &[
        Parameter::new("Input", 0.5)
            .curve(|x| (x - 0.5) * 24.0)
            .unit("dB"),
        Parameter::new("Soften", 0.5),
        Parameter::new("Head B", 0.5),
        Parameter::new("Flutter", 0.5),
        Parameter::new("Output", 0.5)
            .curve(|x| (x - 0.5) * 24.0)
            .unit("dB"),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    transport: tape::LinkedFlutter<500>,
    channels: [Channel; 2],
    bank: usize,
    noise: noise::Stereo,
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
        const LIMIT: f64 = 0.99;
        let (_, current) =
            clip::soften_pair(self.previous, wet, LIMIT, 1.0 - 0.6180339887498949, || {});
        self.previous = current;
        current.clamp(-LIMIT, LIMIT)
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.transport.reset();
        self.channels = Default::default();
        self.bank = 0;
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
        let &[input, soften, head, flutter, output, wet] = params;
        let scale = math::scale(sample_rate);
        let gain = 10.0_f64.powf((f64::from(input) - 0.5) * 24.0 / 20.0);
        // Attenuate before flutter. Positive drive only hits the filtered signal.
        let trim = gain.min(1.0);
        let settings = Settings {
            gain: gain.max(1.0),
            roll: (1.0 - f64::from(soften).powf(2.0) * 0.45) / scale,
            depth: f64::from(head) * 0.25 * gain,
            damping: 0.12 / scale,
            resonance: Coefficients::tune::<Bandpass>(0.007 / scale, 0.0009),
            signal: Coefficients::tune::<Bandpass>(0.032 / scale, 0.0007),
            output: 10.0_f64.powf((f64::from(output) - 0.5) * 24.0 / 20.0),
        };
        let motion = tape::LinkedSettings::new(flutter, scale);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let input = self
                .transport
                .process(dry.map(|x| x * trim), self.noise.left, &motion);
            let frame =
                std::array::from_fn(|i| self.channels[i].process(input[i], self.bank, &settings));
            self.bank ^= 1;
            [*l, *r] = self
                .noise
                .output(math::mix(dry, frame, f64::from(wet)), precision);
        }
    }
}
