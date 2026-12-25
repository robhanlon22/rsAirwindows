//! Pressure5 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, linked::pressure, math, noise, resample};

// Slew feedback compares the mix with the limiter's pending frame and
// controls the next gain. Keep the whole loop on the 44.1 kHz grid where
// both 24 kHz guard filters are bypassed. The converter filters the wet
// correction, including the limiter action when the mix is fully dry.
type Clocked = resample::Lookahead<State, 6, State>;
airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<Clocked, 6>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    detectors: [pressure::Envelope; 2],
    active: usize,
    clips: [clip::ClipOnly2; 2],
    slew: f64,
    noise: noise::Stereo,
}

impl resample::Direct<6> for State {
    fn direct(input: [f64; 2], params: &[f32; 6]) -> [f64; 2] {
        input.map(|x| x * (1. - f64::from(params[5])))
    }

    fn finish(output: [f64; 2]) -> [f64; 2] {
        output.map(clip::ClipOnly2::guard_return)
    }
}

impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [pressure, speed, character, paw_claw, output, wet] = params.map(f64::from);
        let threshold = 1.0 - pressure * 0.95;
        let makeup = 1.0 / threshold;
        let release = (1.28 - speed).powf(5.0) * 32768.0;
        let fastest = release.sqrt();
        let sensitivity = -(paw_claw - 0.5) * std::f64::consts::GOLDEN_RATIO;
        let output = (output * 2.0).powf(2.0);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.high_gain_input(*l, *r);
            let input = dry.map(|x| x * makeup);
            let gain = self.detectors[self.active].track(
                input[0].abs().max(input[1].abs()),
                threshold,
                release,
                fastest,
            );
            self.active ^= 1;
            let gain = pressure::shape_gain(gain, (character + self.slew * sensitivity).sin());
            let frame = math::mix(dry, input.map(|x| x * gain * output), wet);
            let [a, b] = &mut self.clips;
            self.slew = (frame[0] - a.previous())
                .abs()
                .max((frame[1] - b.previous()).abs());
            let limited = [a.process(frame[0]), b.process(frame[1])];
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
        let mut left = [0.25, 0.375, 0.125];
        let mut right = [0.5, -0.5, -0.25];
        state.render(Precision::Double, 44100., &[0.0; 6], &mut left, &mut right);
        assert_eq!(left, [0.0, 0.25, 0.375]);
        assert_eq!(right, [0.0, 0.5, -0.5]);
        assert_eq!(state.slew, 0.25);

        // At 48 kHz the two-frame lookahead is in addition to conversion.
        // The dry sequence must still arrive intact on the native grid.
        let mut left = [0.125; 128];
        left[..3].copy_from_slice(&[0.25, 0.375, 0.125]);
        let mut right = [-0.25; 128];
        right[..3].copy_from_slice(&[0.5, -0.5, -0.25]);
        Clocked::default().render(Precision::Double, 48000., &[0.; 6], &mut left, &mut right);
        let lag = metadata::METADATA.latency_at(48000.) as usize;
        assert_eq!(lag, resample::parallel_latency(48000.) as usize + 2);
        assert_eq!(left[lag..lag + 3], [0.25, 0.375, 0.125]);
        assert_eq!(right[lag..lag + 3], [0.5, -0.5, -0.25]);
    }

    #[test]
    fn the_reported_frame_aligns_the_clipped_mix_at_fractional_periods() {
        for rate in [
            44100., 48000., 48005., 49000., 88200., 96000., 176400., 192000.,
        ] {
            let lag = metadata::METADATA.latency_at(rate) as usize;
            for mix in [0., 0.5, 1.] {
                let mut state = Clocked::default();
                let settings = [0., 0., 0.5, 0.5, 0.5, mix];
                // With unity drive, the band-limited wet impulse and
                // the native dry impulse must share a single peak.
                let mut left = [0.; 512];
                left[117] = 0.25;
                let mut right = left.map(|x| -x);
                state.render(Precision::Double, rate, &settings, &mut left, &mut right);
                let peak = left
                    .iter()
                    .enumerate()
                    .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
                    .unwrap()
                    .0;
                assert_eq!(peak, 117 + lag, "{rate} Hz, mix {mix}");
                if mix == 0. {
                    assert!((left[peak] - 0.25).abs() < 1e-12);
                    assert!((right[peak] + 0.25).abs() < 1e-12);
                }
                left.fill(2.);
                right.fill(-2.);
                state.render(Precision::Double, rate, &settings, &mut left, &mut right);
                assert!(left[511] > 0.8 && right[511] < -0.8);
                assert!(left.iter().chain(&right).all(|x| x.abs() <= 0.9549925859));
            }
        }
    }
}

#[test]
fn impulse_response_decays_across_alternating_sample_rates() {
    let params = [0., 0., 0.5, 0.5, 0.5, 1.];
    airwindows_validation::checks::assert_rate_decay::<State, _>(
        &params,
        [(49_000, 3), (192_000, 1)],
        1e-6,
    );
    // Feed enough frames before each rate change to observe the
    // delayed output of the converter as well as the loop itself.
    airwindows_validation::checks::assert_rate_decay::<Clocked, _>(
        &params,
        [(49_000, 97), (192_000, 257)],
        1e-6,
    );
}
