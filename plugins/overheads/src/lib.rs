//! Overheads · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, delay::History, math, noise, stages::SilentFrames};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug)]
struct State {
    noise: noise::Stereo,
    // The longest comparison is 70 frames at 192 kHz.
    history: History<[f64; 2], 128>,
    gain: f64,
    silence: SilentFrames,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: noise::Stereo::default(),
            history: History::default(),
            gain: 1.0,
            silence: SilentFrames::default(),
        }
    }
}

// The periodic detector response and the order of the two updates
// are audible. Clamp the shared gain only after the right channel.
fn detect(mut gain: f64, input: [f64; 2], delayed: [f64; 2], trim: f64) -> f64 {
    for (now, then) in input.into_iter().zip(delayed) {
        let change = ((now - then).abs() * (trim - 1.0) * 64.0).sin();
        gain *= 1.0 - change;
        gain += (1.0 - change) * change;
    }
    gain.clamp(0.0, 1.0)
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        self.history.reset();
        self.noise = noise::Stereo::default();
        self.gain = 1.;
        self.silence = SilentFrames::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [compression, sharp, wet] = params.map(f64::from);
        let drive = 1.0 + compression.powf(3.0);
        let trim = drive * drive;
        let offset = (sharp.powf(7.0) * 16.0 * math::scale(rate) + 1.0) as usize;
        for (l, r) in left.iter_mut().zip(right) {
            // The upstream noise guard can persist after the source stops.
            // Count frames below one 24-bit step on both channels before adding noise.
            let quiet = l.abs().max(r.abs()) < f64::from(f32::EPSILON);
            let past_hold = self.silence.advance_while(quiet) > 0;
            let dry = self.noise.input(*l, *r);
            let input = dry.map(|x| x * trim);
            self.history.push(input);
            // No difference can drive the detector at zero compression
            // or after sustained quiet input. Keep the delay current in both cases.
            self.gain = if trim == 1.0 || past_hold {
                math::release_to_unity(self.gain)
            } else {
                detect(self.gain, input, self.history.at(offset), trim)
            };
            let processed = input.map(|x| x * self.gain);
            [*l, *r] = self.noise.output(math::mix(dry, processed, wet), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_compression_releases_gain_while_recording_new_samples() {
        let mut state = State::default();
        state.render(
            Precision::Double,
            44_100.,
            &[1., 0., 1.],
            &mut [0.125],
            &mut [-0.125],
        );
        let reduced = state.gain;
        assert!(reduced < 0.02);
        state.render(
            Precision::Double,
            44_100.,
            &[0., 0., 1.],
            &mut [0.125],
            &mut [-0.125],
        );
        assert!((reduced..0.05).contains(&state.gain));
        for _ in 0..4 {
            state.render(
                Precision::Double,
                44_100.,
                &[0., 0., 1.],
                &mut [0.25; 1024],
                &mut [-0.25; 1024],
            );
        }
        assert_eq!(state.gain, 1.);
        assert_eq!(state.history.at(70), [0.25, -0.25]);
    }

    #[test]
    fn linked_gain_waits_for_both_channels_to_stay_quiet() {
        let mut state = State::default();
        let controls = [0.05, 0., 1.];
        state.render(
            Precision::Double,
            44_100.,
            &[1., 0., 1.],
            &mut [0.125],
            &mut [-0.125],
        );
        for _ in 0..8 {
            state.render(
                Precision::Double,
                44_100.,
                &controls,
                &mut [0.; 1024],
                &mut [0.125; 1024],
            );
        }
        assert!(state.gain < 0.1);
        state.render(
            Precision::Double,
            44_100.,
            &controls,
            &mut [0.; 2048],
            &mut [0.; 2048],
        );
        assert!(state.gain < 0.1);
        for _ in 0..4 {
            state.render(
                Precision::Double,
                44_100.,
                &controls,
                &mut [0.; 1024],
                &mut [0.; 1024],
            );
        }
        assert_eq!(state.gain, 1.);
    }

    #[test]
    fn a_quiet_detector_releases_after_the_last_active_sample_on_either_side() {
        let mut state = State::default();
        state.render(
            Precision::Double,
            44_100.,
            &[1., 0., 1.],
            &mut [0.125],
            &mut [-0.125],
        );
        let step = f64::from(f32::EPSILON);
        let controls = [0.05, 0., 1.];
        for _ in 0..4 {
            state.render(
                Precision::Double,
                44_100.,
                &controls,
                &mut [0.; 1024],
                &mut [-step; 1024],
            );
        }
        let mut gain_after_quiet_frames = |n| {
            let mut l = [step * 0.5; 1024];
            let mut r = [-step * 0.5; 1024];
            state.render(
                Precision::Double,
                44_100.,
                &controls,
                &mut l[..n],
                &mut r[..n],
            );
            assert!(l[..n].iter().all(|&x| x > 0.) && r[..n].iter().all(|&x| x < 0.));
            state.gain
        };
        gain_after_quiet_frames(1024);
        let held = gain_after_quiet_frames(1024);
        assert!(held < 0.1);
        assert!(gain_after_quiet_frames(1) > held + 0.001);
        for _ in 0..4 {
            gain_after_quiet_frames(1024);
        }
        assert_eq!(state.gain, 1.);
    }
}
