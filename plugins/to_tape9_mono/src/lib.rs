//! ToTape9Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, MonoKernel, Parameter, Precision, clip, math, noise, tape};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::mono::<State, _>(
    "ToTape9Mono",
    "rstt9m",
    &[
        Parameter::new("Input", 0.5),
        Parameter::new("Tilt", 0.5),
        Parameter::new("Shape", 0.5),
        Parameter::new("Flutter", 0.5),
        Parameter::new("FlutSpd", 0.5),
        Parameter::new("Bias", 0.5),
        Parameter::new("HeadBmp", 0.5),
        Parameter::new("HeadFrq", 0.142_857_15)
            .linear(25.0, 200.0)
            .unit("Hz"),
        Parameter::new("Output", 0.5),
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
    encoder: tape::Emphasis,
    bias: tape::BiasHistory,
    saturation: tape::Saturation,
    decoder: tape::Emphasis,
    clip: clip::Lookahead,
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

impl MonoKernel<9> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render_mono(
        &mut self,
        _precision: Precision,
        sample_rate: f64,
        params: &[f32; 9],
        samples: &mut [f64],
    ) {
        let &[
            drive,
            tilt,
            shape,
            flutter,
            speed,
            bias,
            bump,
            head_freq,
            output,
        ] = params;
        let scale = math::scale(sample_rate);
        let encode = f64::from(tilt) * 2.0;
        let decode = ((1.0 - f64::from(tilt)) * -2.0).max(-1.0);
        let encode_freq = (1.0 - f64::from(shape)) / scale;
        let decode_freq = f64::from(shape) / scale;
        let output_gain = f64::from(output) * 2.0;
        let limits = clip::SlewLimits::clip_only3((scale as u32).clamp(1, 16));
        let input_gain = (f64::from(drive) * 2.0).powf(2.0);
        let flutter = tape::Flutter::new(flutter, speed, scale);
        let bias = tape::Bias::new(bias, scale);
        let frequency = f64::from((25.0 + f64::from(head_freq) * 175.0) as f32) / sample_rate;
        self.head.tune(bump, frequency, scale);

        for sample in samples {
            let mut input = noise::denormal(*sample, self.seed);
            input = self
                .channel
                .encoder
                .encode(input * input_gain, encode_freq, encode);

            input = flutter.mono(&mut self.transport, input, self.seed);
            input = bias.process(input, &mut self.channel.bias);

            input = self.channel.saturation.hysteresis(input);
            // ToTape9Mono applies drive a second time after hysteresis.
            input *= input_gain;
            input = self.channel.saturation.saturate(input, scale);
            input += self.head.left(input);

            input = self.channel.decoder.decode(input, decode_freq, decode) * output_gain;
            input = self.channel.clip.slew_clip(input, self.seed, limits);
            noise::xorshift(&mut self.seed);
            noise::dither(&mut input, self.seed, 5.5e-36);
            *sample = input;
        }
    }
}
