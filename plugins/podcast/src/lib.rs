//! Podcast · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, linked::podcast, math, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 2>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    stages: [podcast::Stage; 5],
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [boost, wet] = params.map(f64::from);
        let maximum = 1.0 + boost.powf(2.0);
        let speeds = podcast::speeds(64.0 / maximum.powf(2.0) * math::scale(sample_rate));
        let release = airwindows_dsp::linked::pole_rate(5. / 44100., math::scale(sample_rate));
        for (l, r) in left.iter_mut().zip(right) {
            let quiet = [*l, *r].map(|x| x.abs() < 1e-6);
            let dry = self.noise.high_gain_input(*l, *r);
            let mut frame = dry;
            let mut chain = [1.; 2];
            for (stage, speed) in self.stages.iter_mut().zip(speeds) {
                frame = stage.process(frame, speed, maximum);
                stage.release_quiet(quiet, release, &mut chain);
            }
            let mixed = math::mix(dry, frame.map(|x| x / maximum), wet);
            [*l, *r] = self
                .noise
                .output(mixed.map(|x| x.clamp(-0.999, 0.999)), precision);
        }
    }
}

#[test]
fn a_loud_burst_does_not_suppress_the_next_phrase() {
    for level in [64., 1e6, f64::from(f32::MAX)] {
        airwindows_validation::checks::recovery::assert_return(&DESCRIPTOR, level, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_full_boost_hit_holds_even_when_the_last_gain_is_small() {
        for precision in [Precision::Single, Precision::Double] {
            let probe = |pause| {
                let mut state = State::default();
                let mut left = [0.; 17];
                left[..7].fill(0.9);
                let mut right = [-0.048; 17];
                right[9..13].fill(-0.6);
                let mut run = |l: &mut [f64], r: &mut [f64]| {
                    state.render(precision, 44_100., &[1., 1.], l, r);
                };
                run(&mut left, &mut right);
                if pause {
                    for _ in 0..90 {
                        run(&mut [0.; 512], &mut [0.; 512]);
                    }
                }
                let mut l = [0.125];
                let mut r = [-0.125];
                run(&mut l, &mut r);
                [l[0], r[0]]
            };
            let before = probe(false);
            let after = probe(true);
            for (a, b) in before.into_iter().zip(after) {
                assert!((0.01..0.03).contains(&a.abs()));
                assert!((a - b).abs() < 1e-7, "{before:?} {after:?}");
            }
        }
    }

    #[test]
    fn a_pause_holds_normal_compression_even_when_the_other_channel_overloads() {
        for precision in [Precision::Single, Precision::Double] {
            let probe = |gap| {
                let mut state = State::default();
                let mut l = [0.; 512];
                let mut r = [0.; 512];
                let params = [0.5, 1.];
                for (i, (left, right)) in l.iter_mut().zip(&mut r).enumerate() {
                    *left = 0.95 * (std::f64::consts::TAU * i as f64 / 44. + 0.2).cos();
                    *right = 1e6;
                }
                state.render(precision, 44_100., &params, &mut l, &mut r);
                for _ in 0..gap {
                    l.fill(0.);
                    r.fill(0.);
                    state.render(precision, 44_100., &params, &mut l, &mut r);
                }
                l.fill(0.125);
                r.fill(-0.125);
                state.render(precision, 44_100., &params, &mut l, &mut r);
                [l[0], r[0]]
            };
            let before = probe(0);
            let after = probe(90);
            assert!((after[0] - before[0]).abs() < 1e-7, "{before:?} {after:?}");
            assert!(after[1] < -0.05);
        }
    }

    #[test]
    fn overload_releases_to_quiet_audio_without_latching_or_inverting() {
        let mut state = State::default();
        let mut left = vec![64.0; 4096];
        let mut right = vec![-64.0; 4096];
        state.render(Precision::Double, 44100.0, &[1.0; 2], &mut left, &mut right);
        left.fill(1e-8);
        right.fill(-1e-8);
        state.render(Precision::Double, 44100.0, &[1.0; 2], &mut left, &mut right);
        assert!(
            left[4095].abs() < 1e-5 && right[4095].abs() < 1e-5,
            "quiet tail still clipped at {}, {}",
            left[4095],
            right[4095]
        );
        left.fill(0.125);
        right.fill(-0.125);
        state.render(Precision::Double, 44100.0, &[1.0; 2], &mut left, &mut right);
        assert!(
            left[4095] > 0.0 && right[4095] < 0.0,
            "unexpected output {}, {}",
            left[4095],
            right[4095]
        );
    }
}
