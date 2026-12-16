//! ToTape7Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, MonoKernel, Precision, clip, math, tape};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::mono::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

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
