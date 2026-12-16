//! ToTape7Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, MonoKernel, Parameter, Precision, clip, math, tape};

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

#[derive(Debug, Default)]
struct State {
    deck: tape::MonoDeck,
    channel: Channel,
}

#[derive(Debug, Default)]
struct Channel {
    encoder: f64,
    saturation: tape::SplitBand,
    decoder: f64,
    clip: clip::ClipOnly2,
}

impl MonoKernel<10> for State {
    fn reset(&mut self) {
        self.deck.reset();
        self.channel = Default::default();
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
        let eq = tape::LogCurve::new(enc_amount, enc_freq, drive, dec_amount, dec_freq, scale);
        let split = tape::Split::new(enc_freq, bump, scale);
        let recording = tape::Recording::new(flutter, speed, bias, scale);
        self.deck.tune(bump, head_freq, sample_rate, samples.len());

        for sample in samples {
            let input = self.deck.input(*sample);
            let encoded = eq.encode(input, &mut self.channel.encoder);
            let mut input = self.deck.record(encoded, &recording);

            let [lows, highs] = self.channel.saturation.saturate(input, &split);
            input = lows + highs + self.deck.bump(lows);

            input = eq.decode(input, &mut self.channel.decoder);
            input = self.channel.clip.process(input);
            *sample = self.deck.output(input);
        }
    }
}
