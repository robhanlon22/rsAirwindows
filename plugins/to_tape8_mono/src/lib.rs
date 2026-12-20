//! ToTape8Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{MonoKernel, Precision, clip, math, tape};

type Clocked = airwindows_dsp::tape::Master<State, 9, 8>;
airwindows_dsp::plugin!(mono, airwindows_dsp::ramp::Continuous<Clocked,9,0b101111111>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    deck: tape::MonoDeck,
    channel: Channel,
}

#[derive(Debug, Default)]
struct Channel {
    encoder: tape::Emphasis,
    saturation: tape::SplitBand,
    decoder: tape::Emphasis,
    clip: clip::ClipOnly2,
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
        let &[drive, tilt, shape, transport @ .., output] = params;
        let scale = math::scale(sample_rate);
        let recording = self.deck.prepare(transport, drive, sample_rate, samples);
        let eq = tape::Tilt::new(drive, tilt, shape, output, scale);
        let split = tape::Split::new(shape, recording.bump, scale);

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
        0.5, 0.5, 0.5, 0., 0.5, 0.5, 0., 0., 0.5,
    ]);
}
