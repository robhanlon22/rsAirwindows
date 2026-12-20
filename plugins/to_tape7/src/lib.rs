//! ToTape7 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, math, tape};

type Clocked = airwindows_dsp::tape::Master<State, 10, 7>;
airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<Clocked,10,0b1101111111>, metadata::METADATA);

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
            transport @ ..,
            dec_amount,
            dec_freq,
        ] = params;
        let scale = math::scale(sample_rate);
        let recording = self
            .deck
            .prepare(transport, drive, sample_rate, [left, right]);
        let eq = tape::LogCurve::new(enc_amount, enc_freq, drive, dec_amount, dec_freq, scale);
        let split = tape::Split::new(enc_freq, recording.bump, scale);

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
        0., 1., 0.5, 0., 0.5, 0.5, 0., 0., 0., 0.5,
    ]);
}
