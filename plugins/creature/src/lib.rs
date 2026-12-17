//! Creature · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise, stages::StereoDepth};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

// One base stage plus 32 * sqrt(192000 / 44100) at maximum depth.
const MAX_STAGES: usize = 67;

struct State {
    depth: StereoDepth<MAX_STAGES>,
    history: [[f64; 2]; MAX_STAGES],
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            depth: StereoDepth::default(),
            history: [[0.; 2]; MAX_STAGES],
            noise: Default::default(),
        }
    }
}

fn cascade(mut sample: f64, stages: &mut [[f64; 2]], channel: usize, drive: f64) -> f64 {
    for pair in stages.iter_mut() {
        let stage = &mut pair[channel];
        sample = (*stage + (*stage - sample).sin() * 0.5) * drive;
        // Without a noise floor each feedback stage must decay to zero.
        *stage = noise::flush_tiny(sample * 0.5);
    }
    if stages.len() % 2 == 1 {
        -sample
    } else {
        sample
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
        let [drive, depth, mix] = params.map(f64::from);
        let drive = 1.0 - (1.0 - drive).powf(5.0);
        let stages = (depth.powf(2.0) * 32.0 * math::scale(rate).sqrt() + 1.0) as usize;
        let wet = mix * 2.0 - 1.0;
        let dry = (2.0 - mix * 2.0).min(1.0);
        // At high Drive even a tiny value can grow through the remaining
        // stages. After the silence hold, clear skipped stages on that side.
        let active = self
            .depth
            .active(&mut self.history, stages, [left, right], |sample, _| {
                *sample = 0.;
            });
        for (l, r) in left.iter_mut().zip(right) {
            let input = [*l, *r].map(noise::flush_tiny);
            let frame = std::array::from_fn(|i| {
                let signal = cascade(input[i], active, i, drive);
                signal * wet + input[i] * dry
            });
            [*l, *r] = self.noise.output(frame, precision);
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
            192_000.,
            &[1., depth, 1.],
            &mut left[..frames],
            &mut right[..frames],
        );
        [left, right].map(|samples| samples[..frames].iter().fold(0_f64, |x, y| x.max(y.abs())))
    };
    for _ in 0..8 {
        render(1., 0.125, 1024);
    }
    for turn in 0..3 {
        render(0., 0., 1024);
        let [quiet, live] = render(1., 0., 1);
        assert!(live > 0.9);
        if turn == 0 {
            assert!(quiet > 0.9, "lost the short tail");
        }
        if turn >= 1 {
            assert_eq!(quiet, 0.);
        }
    }
    assert_eq!(render(1., 0., 1024)[0], 0.);
}
