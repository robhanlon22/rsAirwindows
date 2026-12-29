//! Echojam · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    reverb::four::{Feedback, Resonance, Resonator},
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::reverb::NativeReturn<State, airwindows_dsp::reverb::Depth<3>>;

const PRESETS: [[usize; 16]; 17] = [
    [
        17, 19, 23, 29, 19, 106, 41, 6361, 47, 53, 59, 61, 67, 5824, 6257, 653,
    ],
    [
        17, 7450, 1692, 29, 64, 37, 41, 43, 47, 4838, 776, 61, 67, 6307, 1158, 79,
    ],
    [
        17, 19, 23, 29, 6111, 6237, 41, 5973, 47, 53, 59, 768, 67, 71, 73, 6822,
    ],
    [
        17, 19, 23, 29, 5841, 37, 41, 43, 794, 53, 59, 6160, 7230, 71, 73, 6473,
    ],
    [
        17, 3, 6854, 6650, 31, 6854, 41, 765, 47, 53, 59, 61, 67, 71, 73, 809,
    ],
    [
        756, 19, 6998, 29, 31, 37, 6808, 43, 47, 53, 59, 61, 6978, 71, 269, 79,
    ],
    [
        5824, 652, 739, 6086, 31, 37, 41, 6852, 47, 75, 59, 61, 67, 71, 73, 6589,
    ],
    [
        17, 19, 6906, 29, 6361, 37, 6098, 43, 47, 53, 59, 765, 67, 71, 6133, 79,
    ],
    [
        6617, 19, 315, 29, 31, 5982, 41, 676, 47, 53, 7069, 61, 67, 71, 73, 79,
    ],
    [
        17, 19, 6171, 29, 31, 37, 41, 43, 7355, 53, 906, 61, 7307, 71, 1911, 79,
    ],
    [
        744, 649, 433, 29, 31, 37, 41, 6974, 47, 53, 59, 61, 7203, 71, 6478, 79,
    ],
    [
        848, 19, 23, 29, 7136, 7187, 41, 43, 726, 53, 59, 7175, 67, 71, 73, 79,
    ],
    [
        17, 19, 23, 6428, 31, 7198, 7253, 7087, 47, 53, 59, 878, 67, 71, 13, 79,
    ],
    [
        962, 19, 23, 29, 31, 37, 41, 7221, 47, 53, 59, 6437, 67, 71, 7104, 79,
    ],
    [
        17, 19, 4995, 29, 20, 37, 41, 5153, 47, 53, 5325, 61, 67, 71, 958, 7443,
    ],
    [
        17, 19, 23, 5994, 5965, 37, 41, 6324, 47, 664, 59, 61, 5693, 71, 73, 79,
    ],
    [
        6654, 19, 23, 29, 31, 37, 41, 43, 47, 21, 59, 740, 67, 6819, 6662, 79,
    ],
];

struct State(Resonator);
impl Default for State {
    fn default() -> Self {
        Self(Resonator::new(&PRESETS))
    }
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.0.reset();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[preset, reso, speed, _] = params;
        let settings = Resonance {
            preset,
            regen: (1.0 - (1.0 - f64::from(reso)).powf(2.0)) * 0.0625,
            host_rate: sample_rate,
            // Speed subdivides the host clock. The exponent creates extra
            // positions at high rates before the integer reciprocal is taken.
            speed: f64::from(speed).powf((1. / 44_100.) * sample_rate),
            gain: 0.125,
        };
        self.0
            .render(Feedback::SustainingCross, precision, settings, left, right);
    }
}

#[test]
fn full_resonance_holds_audio_without_building_dc_from_silence() {
    for (impulse_amplitude, delayed) in [(0., false), (0.25, false), (0., true), (0.25, true)] {
        let mut state = State::default();
        let mut peak = 0_f64;
        for block in 0..64 {
            let mut l = [0.; 1024];
            let mut r = l;
            if block == 0 {
                l[0] = impulse_amplitude;
            }
            let regen = if delayed && block < 32 { 0. } else { 1. };
            state.render(
                Precision::Double,
                44_100.,
                &[0., regen, 1., 1.],
                &mut l,
                &mut r,
            );
            if block >= 60 {
                for x in l.into_iter().chain(r) {
                    assert!(x.is_finite());
                    peak = peak.max(x.abs());
                }
            }
        }
        if impulse_amplitude == 0. || delayed {
            assert_eq!(peak, 0.);
        } else {
            assert!(peak > 1e-5);
        }
    }
}
