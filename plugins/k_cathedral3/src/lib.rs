//! kCathedral3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::reverb;

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::resample::Ramped<State, 5, airwindows_dsp::reverb::Squared<4>>;

type State = reverb::hall::Hall<Cathedral>;
struct Cathedral;
impl reverb::hall::Profile for Cathedral {
    const LENGTHS: [[usize; 5]; 5] = [
        [824, 982, 753, 402, 1206],
        [1235, 1396, 1330, 248, 62],
        [1407, 40, 245, 1088, 775],
        [13, 1299, 127, 1497, 386],
        [11, 971, 1403, 81, 1480],
    ];
    const INPUT_BASS: f64 = 0.00187;
    const FEEDBACK_FILTER: f64 = 0.2;
    const OUTPUT_FILTER: f64 = 0.15;
    const EXTRA_FILTER: bool = true;
    const BOOST_BASS: bool = true;
}

#[test]
fn alternating_derez_on_silence_cannot_start_a_drone() {
    use airwindows_dsp::{Kernel, Precision};
    let mut hall = State::default();
    let mut run = |resolution, frames| {
        let mut l = [0.; 6];
        let mut r = l;
        hall.render(
            Precision::Double,
            44_100.,
            &[0., 1., resolution, 0., 1.],
            &mut l[..frames],
            &mut r[..frames],
        );
        assert!(l.into_iter().chain(r).all(|x| x.abs() < 1e-5));
    };
    run(0.19, 1);
    for _ in 0..32_768 {
        run(1., 4);
        run(0.19, 6);
    }
}
