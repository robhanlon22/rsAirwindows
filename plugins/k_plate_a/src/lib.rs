//! kPlateA · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::plate::{Classic, ClassicTuning, Drive};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect =
    airwindows_dsp::resample::Ramped<Classic<Tuning>, 5, airwindows_dsp::resample::Linear<4, true>>;

struct Tuning;

impl ClassicTuning for Tuning {
    const EARLY: [[usize; 3]; 3] = [[61, 499, 107], [127, 607, 313], [563, 47, 409]];
    const TAIL: [[usize; 5]; 5] = [
        [631, 281, 97, 709, 307],
        [149, 313, 37, 659, 701],
        [13, 733, 773, 23, 61],
        [787, 83, 691, 5, 587],
        [829, 449, 53, 503, 181],
    ];
    const DAMPING_SCALE: f64 = 0.415;
    const DAMPING_OFFSET: f64 = 0.16;
    const BAND_EDGES: [f64; 2] = [46.0, 22.0];
    const RESONANCE: [f64; 4] = [0.0061504, 0.0045802, 0.0030101, 0.00144];
    const DRIVE: Drive = Drive::Parabolic;
    const INPUT_SMOOTHING: usize = 1;
    const OUTPUT_SMOOTHING: usize = 1;
    const FIRST_DAMPED_STAGE: usize = 0;
    const CROSSED_LANES: usize = 3;
}

#[test]
fn maximum_predelay_retains_half_a_second_at_the_rate_boundary() {
    // Send an impulse at each possible decimation phase, including
    // the last sample of one block and the start of the next.
    let mut plate = (DESCRIPTOR.create)();
    for rate in [44_100., 64_000., 88_199.999, 88_200., 192_000.] {
        let lag = DESCRIPTOR.latency_at(rate) as usize;
        // Subtract a silent run so denormal prevention at the front of
        // the tank cannot be mistaken for the earliest reflected impulse.
        plate.reset();
        let mut quiet_l = vec![0.; (rate * 0.5) as usize + 1539 + lag];
        let mut quiet_r = quiet_l.clone();
        for (l, r) in quiet_l.chunks_mut(512).zip(quiet_r.chunks_mut(512)) {
            plate.process(rate, &[1.0, 0.5, 1.0, 1.0, 1.0], l, r);
        }
        for origin in 510..515 {
            plate.reset();
            let mut left = vec![0.0; origin + (rate * 0.5) as usize + 1024 + lag];
            left[origin] = 1.;
            let mut right = left.clone();
            for (l, r) in left.chunks_mut(512).zip(right.chunks_mut(512)) {
                plate.process(rate, &[1.0, 0.5, 1.0, 1.0, 1.0], l, r);
            }
            // At 44.1 kHz the two shortest paths are exactly 205 and
            // 199 samples beyond predelay. At other rates the impulse
            // can span two network ticks and the reconstruction filter.
            for (samples, quiet, path) in [(&left, &quiet_l, 205), (&right, &quiet_r, 199)] {
                // The first reflected pulse is about 6e-4 at unity.
                // Its converter sidelobes precede the physical arrival.
                let floor = if lag == 0 {
                    1e-12
                } else {
                    0.0001 * 44100. / rate
                };
                let first = samples
                    .iter()
                    .zip(quiet)
                    .position(|(x, y)| (x - y).abs() > floor)
                    .unwrap();
                let elapsed = (first - origin - lag) as f64 * 44_100. / rate;
                let expected = 22_050 + path;
                if rate == 44_100. {
                    assert_eq!(first - origin, expected);
                } else {
                    assert!(
                        (elapsed - expected as f64).abs() < 2.,
                        "{rate} Hz at {origin}, arrived at {elapsed}"
                    );
                }
            }
        }
    }
}
