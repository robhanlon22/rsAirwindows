//! Pressure5 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision, biquad, clip, linked::pressure, math, noise,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Pressure5",
    "rsprs5",
    &[
        Parameter::new("Pressre", 0.0),
        Parameter::new("Speed", 0.25),
        Parameter::new("Mewines", 1.0),
        Parameter::new("PawClaw", 0.5),
        Parameter::new("Output", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
)
.with_latency(1);

#[derive(Debug, Default)]
struct State {
    detectors: [pressure::Envelope; 2],
    active: usize,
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
        self.before.tune_lowpass(frequency, Q);
        self.after.tune_lowpass(frequency, Q);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let mut input = dry.map(|x| x * makeup);
            // The two lowpasses have distinct bypass thresholds near 48 kHz.
            if frequency < 0.4999 {
                input = [self.before.left(input[0]), self.before.right(input[1])];
            }
            let gain = self.gain(input, &settings);
            let mut frame = input.map(|x| x * gain * output);
            if frequency < 0.49999 {
                frame = [self.after.left(frame[0]), self.after.right(frame[1])];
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
