//! StereoEnsemble · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, delay::History, math, noise, resample};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

type Frame = [f64; 2];

// Each pair has its own lengths and levels. Only the right voice receives
// both taps. The original mix accumulates the left tap into the right.
const LENGTHS: [[usize; 2]; 6] = [
    [7481, 7523],
    [5779, 5737],
    [4831, 4861],
    [3109, 3079],
    [2203, 2213],
    [1327, 1321],
];
const LEVELS: [Frame; 6] = [
    [0.75, 0.15],
    [0.15, 0.75],
    [0.63, 0.27],
    [0.27, 0.63],
    [0.48, 0.32],
    [0.32, 0.48],
];

// All six pairs hear the same input. Store it once and move the taps
// when Depth changes. The longest delay is shorter than 7,523 ticks.
#[derive(Default)]
struct State {
    history: History<Frame, 8192>,
    interpolation: resample::Interpolator,
    noise: noise::Stereo,
}

impl State {
    fn ensemble(&mut self, input: Frame, delays: [[usize; 2]; 6]) -> Frame {
        self.history.push(input);
        let mut sum = [0.; 2];
        for ([a, b], [l, r]) in delays.into_iter().zip(LEVELS) {
            let first = self.history.at(a)[0];
            let second = self.history.at(b)[1];
            sum[0] += first * l;
            sum[1] += (first + second) * r;
        }
        sum
    }
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        self.history.reset();
        self.interpolation = Default::default();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.interpolation.configure(math::scale(rate));
        let [depth, wet] = params.map(f64::from);
        let scale = 0.66 + depth / 3.0;
        let delays = LENGTHS.map(|pair| pair.map(|n| (n as f64 * scale) as usize));
        let dry = 1.0 - wet * 0.65;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            if self.interpolation.advance() {
                let sum = self.ensemble(input, delays);
                self.interpolation
                    .push(std::array::from_fn(|i| sum[i] * wet + input[i] * dry));
            }
            [*l, *r] = self.noise.output(self.interpolation.frame(), precision);
        }
    }
}

#[test]
fn shorter_taps_follow_the_signal_and_do_not_move_the_write_head() {
    let mut state = State::default();
    // Left contributes to both voices, right only to its own.
    let levels = LEVELS.iter().fold([0.; 2], |[l, r], [a, b]| [l + a, r + b]);
    assert_eq!(state.ensemble([1., 2.], [[4; 2]; 6]), [0.; 2]);
    assert_eq!(state.ensemble([2., 4.], [[4; 2]; 6]), [0.; 2]);
    let out = state.ensemble([3., 6.], [[1; 2]; 6]);
    assert!((out[0] - 2. * levels[0]).abs() < 1e-12);
    assert!((out[1] - 6. * levels[1]).abs() < 1e-12);
    assert_eq!(state.ensemble([0.; 2], [[4; 2]; 6]), [0.; 2]);
    let out = state.ensemble([0.; 2], [[4; 2]; 6]);
    assert!((out[0] - levels[0]).abs() < 1e-12);
    assert!((out[1] - 3. * levels[1]).abs() < 1e-12);
    state.reset();
    assert_eq!(state.ensemble([0.; 2], [[4; 2]; 6]), [0.; 2]);
}
