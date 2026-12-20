//! Pressure5 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, biquad, clip, linked::pressure, math, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 6>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    detectors: [pressure::Envelope; 2],
    active: usize,
    frequency: f64,
    before: biquad::Stereo,
    after: biquad::Stereo,
    clips: [clip::ClipOnly2; 2],
    slew: f64,
    noise: noise::Stereo,
}

struct Settings {
    threshold: f64,
    release: f64,
    fastest: f64,
    character: f64,
    sensitivity: f64,
}

impl State {
    fn gain(&mut self, [l, r]: [f64; 2], s: &Settings) -> f64 {
        let level = l.abs().max(r.abs());
        let gain = self.detectors[self.active].track(level, s.threshold, s.release, s.fastest);
        self.active ^= 1;
        pressure::shape_gain(gain, (s.character + self.slew * s.sensitivity).sin())
    }

    fn limit(&mut self, [l, r]: [f64; 2]) -> [f64; 2] {
        let [left, right] = &mut self.clips;
        self.slew = (l - left.previous())
            .abs()
            .max((r - right.previous()).abs());
        [left.process(l), right.process(r)]
    }
}

impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        #[expect(
            clippy::approx_constant,
            reason = "Preserve the rounded Q used by Pressure5"
        )]
        const Q: f64 = 0.7071;
        let [pressure, speed, character, paw_claw, output, wet] = params.map(f64::from);
        let scale = math::scale(sample_rate);
        let threshold = 1.0 - pressure * 0.95;
        let makeup = 1.0 / threshold;
        let release = (1.28 - speed).powf(5.0) * 32768.0;
        let settings = Settings {
            threshold,
            release: release / scale,
            fastest: release.sqrt() / scale,
            character,
            sensitivity: -(paw_claw - 0.5) * 1.618033988749895,
        };
        let output = (output * 2.0).powf(2.0);
        let frequency = 24000.0 / sample_rate;
        // The two lowpasses have distinct bypass thresholds near 48 kHz.
        let before = frequency < 0.4999;
        let after = frequency < 0.49999;
        if self.frequency != frequency {
            for (filter, enabled) in [(&mut self.before, before), (&mut self.after, after)] {
                if enabled {
                    filter.retune::<airwindows_dsp::filters::Lowpass>(frequency, Q);
                } else {
                    *filter = biquad::Stereo::default();
                }
            }
            self.frequency = frequency;
        }
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let mut input = dry.map(|x| x * makeup);
            if before {
                input = self.before.frame(input);
            }
            let gain = self.gain(input, &settings);
            let mut frame = input.map(|x| x * gain * output);
            if after {
                frame = self.after.frame(frame);
            }
            let limited = self.limit(math::mix(dry, frame, wet));
            [*l, *r] = self.noise.output(limited, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_lowpasses_can_bypass_independently_near_nyquist() {
        let mut state = State::default();
        let mut l = [0.25];
        let mut r = l;
        let params = [0., 0., 0.5, 0.5, 0.5, 1.];
        state.render(Precision::Double, 96000., &params, &mut l, &mut r);
        state.render(Precision::Double, 48005., &params, &mut l, &mut r);
        assert_eq!(state.before.frame([0.; 2]), [0.; 2]);
        assert_ne!(state.after.frame([0.; 2]), [0.; 2]);
        state.render(Precision::Double, 48000., &params, &mut l, &mut r);
        assert_eq!(state.after.frame([0.; 2]), [0.; 2]);
    }

    #[test]
    fn dry_mix_still_updates_slew_and_passes_through_lookahead() {
        let mut state = State::default();
        let mut left = [0.25, 0.375];
        let mut right = [0.5, -0.5];
        state.render(Precision::Double, 48000.0, &[0.0; 6], &mut left, &mut right);
        assert_eq!(left, [0.0, 0.25]);
        assert_eq!(right, [0.0, 0.5]);
        assert_eq!(state.slew, 1.0);
    }
}

#[test]
fn impulse_response_decays_across_alternating_sample_rates() {
    airwindows_validation::checks::assert_rate_decay::<State, _>(
        &[0., 0., 0.5, 0.5, 0.5, 1.],
        [(49_000, 2), (192_000, 1)],
        1e-06,
    );
}
