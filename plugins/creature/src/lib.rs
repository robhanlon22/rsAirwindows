//! Creature · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise, stages::StereoDepth};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::ramp::Continuous<State, 3, 0b100>;

// One base stage plus floor(32 * sqrt(192000 / 44100)) at maximum
// Depth and the highest supported rate.
const MAX_STAGES: usize = 67;

struct State {
    depth: StereoDepth<MAX_STAGES>,
    selection: airwindows_dsp::stages::Selection<MAX_STAGES>,
    drive: airwindows_dsp::ramp::Control,
    history: [[f64; 2]; MAX_STAGES],
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            depth: StereoDepth::default(),
            selection: Default::default(),
            drive: Default::default(),
            history: [[0.; 2]; MAX_STAGES],
            noise: Default::default(),
        }
    }
}

// At full drive each pole can double DC. With 67 poles even a
// 1e-21 residue can become audible. Fade in the wet excitation over
// one rounding interval near unity, leaving dry audio and tails alone.
fn excitation(x: f64) -> f64 {
    if x.abs() >= f64::EPSILON {
        x
    } else {
        x * math::smoothstep(x.abs() * (2. / f64::EPSILON) - 1.)
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        const BLOCK: usize = 64;
        let [drive, depth, mix] = params.map(f64::from);
        let drive = 1.0 - (1.0 - drive).powf(5.0);
        let requested = depth.powf(2.0) * 32.0 * math::scale(rate).sqrt() + 1.0;
        let stages = airwindows_dsp::stages::floor_depth(requested.min(MAX_STAGES as f64));
        let wet = mix * 2.0 - 1.0;
        let dry = (2.0 - mix * 2.0).min(1.0);
        // The silence tracker must see the same signal as the cascade.
        // Keep a short copy so the signed dry mix uses the original input.
        let mut excited = [[0.; BLOCK]; 2];
        for (left, right) in left.chunks_mut(BLOCK).zip(right.chunks_mut(BLOCK)) {
            let frames = left.len();
            for (dst, src) in excited.iter_mut().zip([&*left, &*right]) {
                for (out, &x) in dst.iter_mut().zip(src) {
                    *out = excitation(x);
                }
            }
            self.depth.active(
                &mut self.history,
                stages.ceil() as usize,
                [&excited[0][..frames], &excited[1][..frames]],
                |sample, _| *sample = 0.,
            );
            for (j, (l, r)) in left.iter_mut().zip(right).enumerate() {
                let input = [*l, *r].map(noise::flush_tiny);
                let source = [excited[0][j], excited[1][j]];
                let drive = self.drive.at_rate(drive, rate);
                // Store each stage with its output polarity. The odd sine
                // then adds the previous tap instead of subtracting it.
                // This lets complete neighbouring taps fade without a sign flip.
                let signal =
                    self.selection
                        .process_fractional(stages, rate, source, |i, mut frame, _| {
                            for (sample, state) in frame.iter_mut().zip(&mut self.history[i]) {
                                *sample = (*state + (*state + *sample).sin() * 0.5) * drive;
                                *state = noise::flush_tiny(*sample * 0.5);
                            }
                            frame
                        });
                let frame = std::array::from_fn(|i| signal[i] * wet + input[i] * dry);
                [*l, *r] = self.noise.output(frame, precision);
            }
        }
    }
}

#[test]
fn brief_depth_returns_release_only_the_silent_channel() {
    let mut state = State::default();
    let mut render = |depth, signal, frames| {
        let mut left = [signal; 1024];
        let mut right = [-0.125; 1024];
        state.render(
            Precision::Double,
            44_100.,
            &[1., depth, 1.],
            &mut left[..frames],
            &mut right[..frames],
        );
        let peak = [left, right]
            .map(|samples| samples[..frames].iter().fold(0_f64, |x, y| x.max(y.abs())));
        // The final tap stores half the output before parity correction.
        (peak, state.history[32].map(|x| 2. * x.abs()))
    };
    for _ in 0..8 {
        render(1., 0.125, 1024);
    }
    for turn in 0..3 {
        render(0., 0., 1024);
        let ([quiet, live], [tail, active]) = render(1., 0., 1);
        assert!(active > 0.9 && live > 0.1);
        if turn == 0 {
            assert!(tail > 0.9, "lost the short tail");
            assert!((quiet - tail * (500. / 44100.)).abs() < 1e-12);
        } else {
            assert_eq!([quiet, tail], [0.; 2]);
        }
    }
    assert_eq!(render(1., 0., 1024).0[0], 0.);
}
