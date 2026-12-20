//! ToTape8 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, math, tape};

type Clocked = airwindows_dsp::tape::Master<State, 9, 8>;
airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<Clocked,9,0b101111111>, metadata::METADATA);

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
        let &[drive, tilt, shape, transport @ .., output] = params;
        let scale = math::scale(sample_rate);
        let recording = self
            .deck
            .prepare(transport, drive, sample_rate, [left, right]);
        let eq = tape::Tilt::new(drive, tilt, shape, output, scale);
        let split = tape::Split::new(shape, recording.bump, scale);

        for (left, right) in left.iter_mut().zip(right) {
            let [l, r] = self.deck.noise.high_gain_input(*left, *right);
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

#[test]
fn bias_and_head_bump_release_after_repeated_short_gaps() {
    airwindows_validation::checks::tape::assert_tape_release::<State, _>([
        0.5, 0.5, 0.5, 0., 0.5, 0.5, 0., 0., 0.5,
    ]);
}
