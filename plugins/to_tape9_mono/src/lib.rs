//! ToTape9Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{MonoKernel, Precision, clip, math, tape};

type Clocked = airwindows_dsp::tape::Master<State, 9, 9>;
airwindows_dsp::plugin!(mono, airwindows_dsp::ramp::Continuous<Clocked,9,0b101111111>, metadata::METADATA);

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
        let &[drive, tilt, shape, transport @ .., output] = params;
        let scale = math::scale(sample_rate);
        let recording = self.deck.prepare(transport, drive, sample_rate, samples);
        let eq = tape::Tilt::new(drive, tilt, shape, output, scale);
        let limits = clip::SlewLimits::clip_only3((scale as u32).clamp(1, 16));

        self.channel.saturation.prepare(scale);
        for sample in samples {
            let input = self.deck.input(*sample);
            let encoded = eq.encode(input, &mut self.channel.encoder);
            let mut input = self.deck.record(encoded, &recording);

            input = self.channel.saturation.hysteresis(input);
            input = self.channel.saturation.saturate(input);
            input += self.deck.bump(input);

            input = eq.decode(input, &mut self.channel.decoder);
            input = self.channel.clip.slew_clip(input, self.deck.seed, limits);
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

#[test]
fn wider_averages_do_not_replay_old_audio_after_a_rate_change() {
    airwindows_validation::checks::assert_rate_return::<airwindows_dsp::Dual<State>, _>([
        0.5, 1., 0.5, 0., 0.5, 0.5, 0., 0.5, 0.5,
    ]);
}
