//! ToTape7 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, clip, math, tape};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ToTape7",
    "rstotv",
    &[
        Parameter::new("EncAmt", 0.5),
        Parameter::new("EncFreq", 0.5),
        Parameter::new("TapeDrv", 0.5),
        Parameter::new("Flutter", 0.5),
        Parameter::new("FlutSpd", 0.5),
        Parameter::new("Bias", 0.5),
        Parameter::new("HeadBmp", 0.5),
        Parameter::new("HeadFrq", 0.5)
            .curve(|x| x * x * 175.0 + 25.0)
            .unit("Hz"),
        Parameter::new("DecAmt", 0.5),
        Parameter::new("DecFreq", 0.5),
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
    encoder: f64,
    saturation: tape::SplitBand,
    decoder: f64,
    clip: clip::ClipOnly2,
}

impl Kernel<10> for State {
    fn reset(&mut self) {
        self.deck.reset();
        self.left = Default::default();
        self.right = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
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
        let eq = tape::LogCurve::new(enc_amount, enc_freq, drive, dec_amount, dec_freq, scale);
        let split = tape::Split::new(enc_freq, bump, scale);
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
