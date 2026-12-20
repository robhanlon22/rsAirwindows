//! ToTape8Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{clip, math, tape};

type Processor<T> = airwindows_dsp::ramp::Continuous<tape::Master<T, 9, 8>, 9, 0b101111111>;
airwindows_dsp::plugin!(
    paired,
    Processor<State>,
    metadata::METADATA,
    Processor<State<2>>
);

type State<const C: usize = 1> = tape::Tracks<Channel, C>;

#[derive(Debug, Default)]
struct Channel {
    encoder: tape::Emphasis,
    saturation: tape::SplitBand,
    decoder: tape::Emphasis,
    clip: clip::ClipOnly2,
}

impl tape::MonoTrack<9> for Channel {
    fn render<const C: usize>(
        deck: &mut tape::MonoDeck<C>,
        channels: &mut [Self; C],
        sample_rate: f64,
        params: &[f32; 9],
        mut audio: [&mut [f64]; C],
    ) {
        let &[drive, tilt, shape, transport @ .., output] = params;
        let scale = math::scale(sample_rate);
        let recording = deck.prepare(
            transport,
            drive,
            sample_rate,
            audio.each_ref().map(|a| &a[..]),
        );
        let eq = tape::Tilt::new(drive, tilt, shape, output, scale);
        let split = tape::Split::new(shape, recording.bump, scale);

        for i in 0..audio[0].len() {
            let encoded = std::array::from_fn(|ch| {
                let input = deck.input(audio[ch][i]);
                eq.encode(input, &mut channels[ch].encoder)
            });
            let recorded = deck.record(encoded, &recording);
            let frame = std::array::from_fn(|ch| {
                let channel = &mut channels[ch];
                let mut input = recorded[ch];

                let [lows, highs] = channel.saturation.saturate(input, &split);
                input = lows + highs + deck.bump(ch, lows);

                input = eq.decode(input, &mut channel.decoder);
                channel.clip.process(input)
            });
            for (samples, value) in audio.iter_mut().zip(deck.output(frame)) {
                samples[i] = value;
            }
        }
    }
}

#[test]
fn bias_and_head_bump_release_after_repeated_short_gaps() {
    let parameters = [0.5, 0.5, 0.5, 0., 0.5, 0.5, 0., 0., 0.5];
    airwindows_validation::checks::tape::assert_tape_release::<airwindows_dsp::Dual<State>, _>(
        parameters,
    );
    airwindows_validation::checks::tape::assert_tape_release::<State<2>, _>(parameters);
}
