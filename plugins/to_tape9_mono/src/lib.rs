//! ToTape9Mono · Airwindows (MIT)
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
    encoder: tape::Emphasis,
    saturation: tape::Saturation,
    decoder: tape::Emphasis,
    clip: clip::Lookahead,
}

impl MonoKernel<9> for State {
    fn reset(&mut self) {
        self.deck.reset();
        self.channel = Default::default();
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
        let eq = tape::Tilt::new(drive, tilt, shape, output, scale);
        let limits = clip::SlewLimits::clip_only3((scale as u32).clamp(1, 16));
        let recording = tape::Recording::new(flutter, speed, bias, scale);
        self.deck.tune(bump, head_freq, sample_rate, samples.len());

        for sample in samples {
            let input = self.deck.input(*sample);
            let encoded = eq.encode(input, &mut self.channel.encoder);
            let mut input = self.deck.record(encoded, &recording);

            input = self.channel.saturation.hysteresis(input);
            input = self.channel.saturation.saturate(input, scale);
            input += self.deck.bump(input);

            input = eq.decode(input, &mut self.channel.decoder);
            input = self.channel.clip.slew_clip(input, self.deck.seed, limits);
            *sample = self.deck.output(input);
        }
    }
}
