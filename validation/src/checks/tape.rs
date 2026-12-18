//! State recovery checks for the tape decks and console averaging filters.
use airwindows_dsp::{Kernel, Precision};

/// Feed a 110 Hz tone, then return Bias or HeadBmp for one frame at
/// a time during silence. Check the raw output before host conversion.
///
/// # Panics
/// Panics for a non-tape control layout, nonfinite audio, a lost
/// short tail or an audible return after the long silent interval.
pub fn assert_tape_release<T: Kernel<N>, const N: usize>(off: [f32; N]) {
    const RATE: f64 = 44_100.;
    let tone: [f64; 1024] =
        std::array::from_fn(|i| 0.125 * (i as f64 * std::f64::consts::TAU * 110. / RATE).sin());
    for precision in [Precision::Single, Precision::Double] {
        for (index, value) in [(5, 0.), (6, 1.)] {
            let mut on = off;
            on[index] = value;
            for cycles in [1, 64] {
                let mut state = T::default();
                let mut block = |controls: &[f32; N], samples: &mut [f64]| {
                    let mut right = [-0.125; 1024];
                    let right = &mut right[..samples.len()];
                    state.render(precision, RATE, controls, samples, right);
                    assert!(samples.iter().chain(right.iter()).all(|x| x.is_finite()));
                    samples.iter().map(|v| v.abs()).fold(0., f64::max)
                };
                let mut input = tone;
                block(&on, &mut input);
                for _ in 0..cycles {
                    block(&off, &mut [0.; 1024]);
                    block(&on, &mut [0.]);
                }
                let peak = (0..4)
                    .map(|_| block(&on, &mut [0.; 1024]))
                    .fold(0., f64::max);
                if cycles == 1 {
                    assert!(peak > 0.01, "lost short tail for control {index}: {peak}");
                } else {
                    assert!(peak < 1e-5, "{precision:?} control {index} returned {peak}");
                }
            }
        }
    }
}
