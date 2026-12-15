//! ToTape8 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, clip, math, noise, tape};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ToTape8",
    "rstotw",
    &[
        Parameter::new("Input", 0.5),
        Parameter::new("Tilt", 0.5),
        Parameter::new("Shape", 0.5),
        Parameter::new("Flutter", 0.5),
        Parameter::new("FlutSpd", 0.5),
        Parameter::new("Bias", 0.5),
        Parameter::new("HeadBmp", 0.5),
        Parameter::new("HeadFrq", 0.5)
            .curve(|x| x * x * 175.0 + 25.0)
            .unit("Hz"),
        Parameter::new("Output", 0.5),
    ],
)
.with_latency(1);

#[derive(Debug)]
struct State {
    transport: [tape::Transport; 2],
    head: tape::HeadBump,
    left: Channel,
    right: Channel,
    noise: noise::Stereo,
}

#[derive(Debug, Default)]
struct Channel {
    encoder: tape::Emphasis,
    bias: tape::BiasHistory,
    saturation: tape::SplitBand,
    decoder: tape::Emphasis,
    clip: clip::ClipOnly2,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            transport: [
                tape::Transport::initialize(old.as_deref_mut().map(|s| &mut s.transport[0])),
                tape::Transport::initialize(old.map(|s| &mut s.transport[1])),
            ],
            head: Default::default(),
            left: Default::default(),
            right: Default::default(),
            noise: Default::default(),
        }
    }
}

impl Kernel<9> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 9],
        left: &mut [f64],
        right: &mut [f64],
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
        let crossover = (f64::from(shape) * 0.618 + 0.382) / scale;
        let cutoff = (f64::from(bump) * std::f64::consts::PI).sin() * 0.008 / scale;
        let input_gain = (f64::from(drive) * 2.0).powf(2.0);
        let flutter = tape::Flutter::new(flutter, speed, scale);
        let bias = tape::Bias::new(bias, scale);
        let frequency = (f64::from(head_freq * head_freq) * 175.0 + 25.0) / sample_rate;
        self.head.tune(bump, frequency, scale);

        for (left, right) in left.iter_mut().zip(right) {
            let [mut l, mut r] = self.noise.input(*left, *right);
            l = self
                .left
                .encoder
                .encode(l * input_gain, encode_freq, encode);
            r = self
                .right
                .encoder
                .encode(r * input_gain, encode_freq, encode);

            [l, r] = flutter.stereo(&mut self.transport, [l, r], &mut self.noise);
            l = bias.process(l, &mut self.left.bias);
            r = bias.process(r, &mut self.right.bias);

            let [lows, highs] = self.left.saturation.saturate(l, crossover, cutoff);
            l = lows + highs + self.head.left(lows);
            let [lows, highs] = self.right.saturation.saturate(r, crossover, cutoff);
            r = lows + highs + self.head.right(lows);

            l = self.left.decoder.decode(l, decode_freq, decode) * output_gain;
            r = self.right.decoder.decode(r, decode_freq, decode) * output_gain;
            l = self.left.clip.process(l);
            r = self.right.clip.process(r);
            [*left, *right] = self.noise.output([l, r], precision);
        }
    }
}
