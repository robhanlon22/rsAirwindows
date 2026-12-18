//! Render both polarities before host conversion can suppress nonfinite output.
use airwindows_dsp::{Kernel, Precision};

fn peak(samples: &[f64]) -> f64 {
    samples.iter().fold(0., |peak, x| {
        assert!(x.is_finite(), "nonfinite amp output {x}");
        f64::max(peak, x.abs())
    })
}

/// # Panics
/// Panics on nonfinite samples, a lost response or a sustained overload.
pub fn assert_preamp_decay<T: Kernel<N>, const N: usize>(controls: [f32; N]) {
    for precision in [Precision::Single, Precision::Double] {
        let mut amp = T::default();
        let mut left = [0.; 1024];
        let mut right = left;
        left[0] = f64::from(f32::MAX);
        right[0] = -left[0];
        let mut render = |left: &mut [f64], right: &mut [f64]| {
            amp.render(precision, 192_000., &controls, left, right);
            peak(left).max(peak(right))
        };
        assert!(
            render(&mut left, &mut right) > 1e-8,
            "{precision:?} missing impulse response"
        );
        let mut tail = 0.;
        for _ in 0..7 {
            left.fill(0.);
            right.fill(0.);
            tail = render(&mut left, &mut right);
        }
        assert!(
            tail < 1e-6,
            "{precision:?} residual in frames 7168..8192 was {tail}"
        );
    }
}

/// # Panics
/// Panics if a control change recovers old audio from a quiet channel.
/// The other channel stays active throughout.
pub fn assert_filter_release<T: Kernel<4>>(slow: [f32; 4], open: [f32; 4]) {
    for precision in [Precision::Single, Precision::Double] {
        let mut amp = T::default();
        let mut render = |level, controls| {
            let mut left = [level; 1024];
            let mut right: [f64; 1024] =
                std::array::from_fn(|i| if i % 64 < 32 { 0.125 } else { -0.125 });
            amp.render(precision, 192_000., &controls, &mut left, &mut right);
            [peak(&left), peak(&right)]
        };
        for _ in 0..8 {
            render(0.5, slow);
        }
        for _ in 0..16 {
            render(1e-20, slow);
        }
        let [returned, active] = render(1e-20, open);
        assert!(
            returned < 1e-6 && active > 0.01,
            "{precision:?} return {returned}, active {active}"
        );
    }
}
