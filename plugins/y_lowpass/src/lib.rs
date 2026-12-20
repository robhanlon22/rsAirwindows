//! YLowpass · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::filters::{Lowpass, y};

airwindows_dsp::plugin!(stereo, y::Smoothed<Lowpass>, metadata::METADATA);

#[test]
fn impulse_response_decays_across_alternating_sample_rates() {
    use airwindows_dsp::{Kernel, Precision};
    for precision in [Precision::Single, Precision::Double] {
        let mut fixed = y::Smoothed::<Lowpass>::default();
        let mut switched = y::Smoothed::<Lowpass>::default();
        // At maximum Q the physical 20 kHz pole at 44.1 kHz needs
        // ~1,600 frames to decay by 120 dB. A single 192 kHz frame
        // stays in converter pre-roll. It must neither pump nor reset
        // the resonator between the four-frame blocks.
        let mut peak = 0.0_f64;
        let mut tail = 0.0_f64;
        for block in 0..512 {
            let mut input = [1e-20; 4];
            if block == 0 {
                input[0] = 0.125;
            }
            let (mut l, mut r) = (input, input);
            let (mut a, mut b) = (input, input);
            switched.render(precision, 44100., &[1.; 6], &mut l, &mut r);
            fixed.render(precision, 44100., &[1.; 6], &mut a, &mut b);
            assert_eq!((l, r), (a, b));
            for sample in l.into_iter().chain(r) {
                assert!(sample.is_finite());
                peak = peak.max(sample.abs());
                if block >= 416 {
                    tail = tail.max(sample.abs());
                }
            }
            let (mut l, mut r) = ([1e-20], [1e-20]);
            switched.render(precision, 192000., &[1.; 6], &mut l, &mut r);
            assert_eq!((l, r), ([0.], [0.]));
        }
        assert!(
            peak > 1e-4 && tail < 1e-6,
            "{precision:?} tail {tail}, peak {peak}"
        );
    }
}
