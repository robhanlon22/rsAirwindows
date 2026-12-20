//! ToTape7Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{MonoKernel, Precision, clip, math, tape};

type Clocked = airwindows_dsp::tape::Master<State, 10, 7>;
airwindows_dsp::plugin!(mono, airwindows_dsp::ramp::Continuous<Clocked,10,0b1101111111>, metadata::METADATA);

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
            transport @ ..,
            dec_amount,
            dec_freq,
        ] = params;
        let scale = math::scale(sample_rate);
        let recording = self.deck.prepare(transport, drive, sample_rate, samples);
        let eq = tape::LogCurve::new(enc_amount, enc_freq, drive, dec_amount, dec_freq, scale);
        let split = tape::Split::new(enc_freq, recording.bump, scale);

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

#[test]
fn bias_and_head_bump_release_after_repeated_short_gaps() {
    airwindows_validation::checks::tape::assert_tape_release::<airwindows_dsp::Dual<State>, _>([
        0., 1., 0.5, 0., 0.5, 0.5, 0., 0., 0., 0.5,
    ]);
}
