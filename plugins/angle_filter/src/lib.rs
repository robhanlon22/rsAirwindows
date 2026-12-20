//! AngleFilter · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    filters::angle::{Pole, Tuning},
    math, noise,
    stages::StereoDepth,
};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Switched<State, 4, 3, 44100>,
        4,
        0b0111,
    >,
    metadata::METADATA
);

#[derive(Debug, Default)]
struct State {
    selection: airwindows_dsp::stages::Selection<32>,
    depth: StereoDepth<32>,
    poles: [[Pole; 2]; 32],
    noise: noise::Stereo,
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        // At the design clock Tuning::apply takes the unwarped branch.
        // Select it here once, before the signal-dependent pole loop.
        if rate == 44_100. {
            self.process::<true>(precision, rate, params, left, right);
        } else {
            self.process::<false>(precision, rate, params, left, right);
        }
    }
}

impl State {
    fn process<const DESIGN: bool>(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [frequency, hardness, resonance, poles] = params.map(f64::from);
        let base = frequency.powf(3.);
        let resonance = (base + resonance).min(1.);
        let count = (poles * 32.0).ceil() as usize;
        let active = self
            .depth
            .active(&mut self.poles, count, [left, right], Pole::attenuate);
        // Keep modulation within the range of a full-scale input. Larger
        // values can make the position and angle reinforce one another.
        let limit = (base + 0.5).max(1.0);
        let filter = |pair: &mut [Pole; 2], mut frame: [f64; 2]| {
            for (pole, sample) in pair.iter_mut().zip(&mut frame) {
                let frequency = (base + sample.abs() * (hardness - 0.5)).clamp(0., limit);
                let feedback = frequency * (1. - resonance) + resonance;
                // Hardness can close a pole for just part of a waveform.
                // Damp the stored state only if the cutoff control also closes.
                if base < math::NEAR_DC {
                    pole.release_near_dc(base.max(frequency));
                }
                *sample = if DESIGN {
                    pole.resonant(*sample, frequency, feedback)
                } else {
                    Tuning::new(frequency, feedback, rate).apply(pole, *sample)
                };
            }
            frame
        };
        // At a fixed depth only the last tap is audible. Carry four
        // adjacent samples through each pole, preserving the modulation
        // from that sample and the original order of noise draws.
        let (left, right) = if left.len() >= 4 && self.selection.holds(count as f64) {
            let (a, tail_l) = left.as_chunks_mut::<4>();
            let (b, tail_r) = right.as_chunks_mut::<4>();
            for (l, r) in a.iter_mut().zip(b) {
                let mut guard = self.noise.clone();
                let mut frames: [_; 4] = std::array::from_fn(|i| {
                    let input = guard.input(l[i], r[i]);
                    guard.advance();
                    input
                });
                for stage in &mut *active {
                    for signal in &mut frames {
                        *signal = filter(stage, *signal);
                    }
                }
                for (i, frame) in frames.into_iter().enumerate() {
                    [l[i], r[i]] = self.noise.output(frame.map(f64::sin), precision);
                }
            }
            (tail_l, tail_r)
        } else {
            (left, right)
        };
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let result = self.selection.process_mapped(
                count,
                rate,
                input,
                |i, frame| filter(&mut self.poles[i], frame),
                |_, tap| tap.map(f64::sin),
            );
            [*l, *r] = self.noise.output(result, precision);
        }
    }
}

#[test]
fn settled_pole_groups_match_one_tick_through_depth_edits() {
    for precision in [Precision::Single, Precision::Double] {
        let mut block = State::default();
        let mut separate = State::default();
        for rate in [44_100., 96_000.] {
            for count in [0., 0.4, 1., 0.13, 0.8] {
                let params = [0.43, 0.76, 0.64, count];
                for _ in 0..3 {
                    let mut left: [_; 257] = std::array::from_fn(|i| {
                        if i % 9 == 0 {
                            -0.
                        } else {
                            (i as f64 * 0.171).sin()
                        }
                    });
                    let mut right = left.map(|x| -0.31 * x);
                    let (mut a, mut b) = (left, right);
                    block.render(precision, rate, &params, &mut left, &mut right);
                    for (l, r) in a.iter_mut().zip(&mut b) {
                        separate.process::<false>(
                            precision,
                            rate,
                            &params,
                            std::slice::from_mut(l),
                            std::slice::from_mut(r),
                        );
                    }
                    assert_eq!(left.map(f64::to_bits), a.map(f64::to_bits));
                    assert_eq!(right.map(f64::to_bits), b.map(f64::to_bits));
                }
            }
        }
    }
}
