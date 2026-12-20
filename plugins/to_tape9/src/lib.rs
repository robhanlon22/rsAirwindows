//! ToTape9 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, math, tape};

type Clocked = airwindows_dsp::tape::Master<State, 9, 9>;
airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<Clocked,9,0b101111111>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    deck: tape::StereoDeck,
    // Flutter takes an extra random draw on each speed change. Keep
    // the clip thresholds on their own once-per-frame sequence.
    clip_noise: airwindows_dsp::noise::Stereo,
    left: Channel,
    right: Channel,
}

#[derive(Debug, Default)]
struct Channel {
    encoder: tape::Emphasis,
    saturation: tape::Saturation,
    decoder: tape::Emphasis,
    clip: clip::Lookahead,
}

impl Kernel<9> for State {
    fn reset(&mut self) {
        self.deck.reset();
        self.clip_noise = Default::default();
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
        let limits = clip::SlewLimits::clip_only3((scale as u32).clamp(1, 16));

        self.left.saturation.prepare(scale);
        self.right.saturation.prepare(scale);
        for (left, right) in left.iter_mut().zip(right) {
            let [l, r] = self.deck.noise.high_gain_input(*left, *right);
            let encoded = [
                eq.encode(l, &mut self.left.encoder),
                eq.encode(r, &mut self.right.encoder),
            ];
            let [mut l, mut r] = self.deck.record(encoded, &recording);

            l = self.left.saturation.hysteresis(l);
            r = self.right.saturation.hysteresis(r);
            l = self.left.saturation.saturate(l);
            r = self.right.saturation.saturate(r);
            l += self.deck.head.left(l);
            r += self.deck.head.right(r);

            l = eq.decode(l, &mut self.left.decoder);
            r = eq.decode(r, &mut self.right.decoder);
            l = self.left.clip.slew_clip(l, self.clip_noise.left, limits);
            r = self.right.clip.slew_clip(r, self.clip_noise.right, limits);
            self.clip_noise.advance();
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

#[test]
fn wider_averages_do_not_replay_old_audio_after_a_rate_change() {
    airwindows_validation::checks::assert_rate_return::<State, _>([
        0.5, 1., 0.5, 0., 0.5, 0.5, 0., 0.5, 0.5,
    ]);
}
