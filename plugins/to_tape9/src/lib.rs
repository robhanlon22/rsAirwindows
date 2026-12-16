//! ToTape9 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, clip, math, tape};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ToTape9",
    "rstot9",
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
    saturation: tape::Saturation,
    decoder: tape::Emphasis,
    clip: clip::Lookahead,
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
        let limits = clip::SlewLimits::clip_only3((scale as u32).clamp(1, 16));
        let recording = tape::Recording::new(flutter, speed, bias, scale);
        self.deck.tune(bump, head_freq, sample_rate, left.len());

        for (left, right) in left.iter_mut().zip(right) {
            let [l, r] = self.deck.noise.input(*left, *right);
            let encoded = [
                eq.encode(l, &mut self.left.encoder),
                eq.encode(r, &mut self.right.encoder),
            ];
            let [mut l, mut r] = self.deck.record(encoded, &recording);

            l = self.left.saturation.hysteresis(l);
            r = self.right.saturation.hysteresis(r);
            l = self.left.saturation.saturate(l, scale);
            r = self.right.saturation.saturate(r, scale);
            l += self.deck.head.left(l);
            r += self.deck.head.right(r);

            l = eq.decode(l, &mut self.left.decoder);
            r = eq.decode(r, &mut self.right.decoder);
            l = self.left.clip.slew_clip(l, self.deck.noise.left, limits);
            r = self.right.clip.slew_clip(r, self.deck.noise.right, limits);
            [*left, *right] = self.deck.noise.output([l, r], precision);
        }
    }
}
