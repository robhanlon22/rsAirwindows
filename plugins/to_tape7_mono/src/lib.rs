//! ToTape7Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, MonoKernel, Parameter, Precision, clip, math, noise, tape};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::mono::<State, _>(
    "ToTape7Mono",
    "rstt7m",
    &[
        Parameter::new("EncAmt", 0.5),
        Parameter::new("EncFreq", 0.5),
        Parameter::new("TapeDrv", 0.5),
        Parameter::new("Flutter", 0.5),
        Parameter::new("FlutSpd", 0.5),
        Parameter::new("Bias", 0.5),
        Parameter::new("HeadBmp", 0.5),
        Parameter::new("HeadFrq", 0.142_857_15)
            .linear(25.0, 200.0)
            .unit("Hz"),
        Parameter::new("DecAmt", 0.5),
        Parameter::new("DecFreq", 0.5),
    ],
)
.with_latency(1);

#[derive(Debug)]
struct State {
    transport: tape::Transport,
    head: tape::HeadBump,
    channel: Channel,
    seed: u32,
}

#[derive(Debug, Default)]
struct Channel {
    encoder: f64,
    bias: tape::BiasHistory,
    saturation: tape::SplitBand,
    decoder: f64,
    clip: clip::ClipOnly2,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(old: Option<&mut Self>) -> Self {
        Self {
            transport: tape::Transport::initialize(old.map(|s| &mut s.transport)),
            head: Default::default(),
            channel: Default::default(),
            seed: 123_456_789,
        }
    }
}

impl MonoKernel<10> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render_mono(
        &mut self,
        _precision: Precision,
        sample_rate: f64,
        params: &[f32; 10],
        samples: &mut [f64],
    ) {
        let &[
            enc_amount,
            enc_freq,
            drive,
            flutter,
            speed,
            bias,
            bump,
            head_freq,
            dec_amount,
            dec_freq,
        ] = params;
        let scale = math::scale(sample_rate);
        let encode = f64::from(enc_amount).powf(3.0) * 0.105468;
        let decode = f64::from(dec_amount).powf(3.0) * 0.109744;
        let encode_freq = f64::from(enc_freq) / scale;
        let decode_freq = f64::from(dec_freq) / scale;
        let crossover = (f64::from(enc_freq) * 0.618 + 0.382) / scale;
        let cutoff = (f64::from(bump) * std::f64::consts::PI).sin() * 0.008 / scale;
        let input_gain = (f64::from(drive) * 2.0).powf(2.0);
        let flutter = tape::Flutter::new(flutter, speed, scale);
        let bias = tape::Bias::new(bias, scale);
        let frequency = f64::from((25.0 + f64::from(head_freq) * 175.0) as f32) / sample_rate;
        self.head.tune(bump, frequency, scale);

        for sample in samples {
            let mut input = noise::denormal(*sample, self.seed);
            if encode > 0.0 {
                input += tape::log_highs(input, &mut self.channel.encoder, encode_freq) * encode;
            }
            input *= input_gain;

            input = flutter.mono(&mut self.transport, input, self.seed);
            input = bias.process(input, &mut self.channel.bias);

            let [lows, highs] = self.channel.saturation.saturate(input, crossover, cutoff);
            input = lows + highs + self.head.left(lows);

            if decode > 0.0 {
                input -= tape::log_highs(input, &mut self.channel.decoder, decode_freq) * decode;
            }
            input = self.channel.clip.process(input);
            noise::xorshift(&mut self.seed);
            noise::dither(&mut input, self.seed, 5.5e-36);
            *sample = input;
        }
    }
}
