//! Overheads · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, delay::History, math, noise, stages::SilentFrames};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug)]
struct State {
    noise: noise::Stereo,
    clock: airwindows_dsp::resample::Parallel<(f64, f64, f64, bool)>,
    levels: airwindows_dsp::ramp::Gains<2>,
    offset: airwindows_dsp::ramp::Crossfade<f64>,
    // The comparison spans up to 17 frames at 44.1 kHz.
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
            levels: Default::default(),
            offset: Default::default(),
            clock: Default::default(),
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
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            noise: noise::Stereo::default(),
            history: History::default(),
            gain: 1.0,
            levels: Default::default(),
            offset: Default::default(),

            clock: airwindows_dsp::resample::Parallel::prepared(c),
            silence: SilentFrames::default(),
        }
    }
    fn reset(&mut self) {
        self.history.reset();
        self.noise = noise::Stereo::default();
        self.gain = 1.;
        self.levels = Default::default();
        self.offset = Default::default();
        self.clock.reset();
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
        let offset = airwindows_dsp::stages::floor_depth(sharp.powf(7.0) * 16.0 + 1.0);
        self.clock.start_full_window(rate);
        for (l, r) in left.iter_mut().zip(right) {
            // The upstream noise guard can persist after the source stops.
            // Count frames below one 24-bit step on both channels before adding noise.
            let quiet = l.abs().max(r.abs()) < f64::from(f32::EPSILON);
            let [trim, wet] = self.levels.follow([trim, wet], rate);
            let dry = self.noise.input(*l, *r);
            // The periodic detector can change the gain on every design tick.
            // Multiply on that same grid so a deep dip hits the transient that
            // caused it. Only the gain reduction needs band-limited conversion.
            let direct = dry.map(|x| x * (1. - wet + trim * wet));
            if let Some((sample, (trim, wet, offset, quiet))) =
                self.clock.capture(dry, direct, (trim, wet, offset, quiet))
            {
                // At high rates a transient can arrive between two tick
                // centers. Its filtered energy must also wake the detector.
                let quiet = quiet && sample[0].abs().max(sample[1].abs()) < f64::from(f32::EPSILON);
                let past_hold = self.silence.advance_while(quiet) > 0;
                self.history.push(sample);
                let (first, next, amount) = self.offset.advance(offset, 44100.);
                // Apply one trim to both samples so the detector only
                // sees differences in the audio when the knob moves.
                self.gain = if trim == 1. {
                    // A disengaged detector must release even with a
                    // sustained tone. About one ms per time constant.
                    let error = self.gain - 1.;
                    if error.abs() < 1e-12 {
                        1.
                    } else {
                        1. + error * (47. / 48.)
                    }
                } else if past_hold {
                    math::release_to_unity(self.gain)
                } else {
                    // Interpolating audio inside the sine detector
                    // sweeps it through many lobes during a tap change.
                    // Blend the bounded, linked gain responses instead.
                    let current = sample.map(|x| x * trim);
                    let at = |i| {
                        detect(
                            self.gain,
                            current,
                            self.history.at(i).map(|x| x * trim),
                            trim,
                        )
                    };
                    let response = |delay: f64| {
                        let tap = delay as usize;
                        let fraction = delay - tap as f64;
                        let value = at(tap);
                        if fraction == 0. {
                            value
                        } else {
                            value * (1. - fraction) + at(tap + 1) * fraction
                        }
                    };
                    let gain = response(first);
                    if first == next {
                        gain
                    } else {
                        gain * (1. - amount) + response(next) * amount
                    }
                };
                self.clock
                    .push(sample.map(|x| x * trim * (self.gain - 1.) * wet));
            }
            let (reduction, direct) = self.clock.frame();
            [*l, *r] = self
                .noise
                .output(std::array::from_fn(|i| direct[i] + reduction[i]), precision);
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
