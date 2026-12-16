//! ToTape8 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, clip, math, tape};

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

#[derive(Debug, Default)]
struct State {
    deck: tape::StereoDeck,
    left: Channel,
    right: Channel,
}

#[derive(Debug, Default)]
struct Channel {
    encoder: tape::Emphasis,
    saturation: tape::SplitBand,
    decoder: tape::Emphasis,
    clip: clip::ClipOnly2,
}

impl Kernel<9> for State {
    fn reset(&mut self) {
        self.deck.reset();
        self.left = Default::default();
        self.right = Default::default();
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
        let eq = tape::Tilt::new(drive, tilt, shape, output, scale);
        let split = tape::Split::new(shape, bump, scale);
        let recording = tape::Recording::new(flutter, speed, bias, scale);
        self.deck.tune(bump, head_freq, sample_rate, left.len());

        for (left, right) in left.iter_mut().zip(right) {
            let [l, r] = self.deck.noise.input(*left, *right);
            let encoded = [
                eq.encode(l, &mut self.left.encoder),
                eq.encode(r, &mut self.right.encoder),
            ];
            let [mut l, mut r] = self.deck.record(encoded, &recording);

            let [lows, highs] = self.left.saturation.saturate(l, &split);
            l = lows + highs + self.deck.head.left(lows);
            let [lows, highs] = self.right.saturation.saturate(r, &split);
            r = lows + highs + self.deck.head.right(lows);

            l = eq.decode(l, &mut self.left.decoder);
            r = eq.decode(r, &mut self.right.decoder);
            l = self.left.clip.process(l);
            r = self.right.clip.process(r);
            [*left, *right] = self.deck.noise.output([l, r], precision);
        }
    }
}
