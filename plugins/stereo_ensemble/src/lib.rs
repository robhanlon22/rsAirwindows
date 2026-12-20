//! StereoEnsemble · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    delay::{DelayGrid, TapBank},
    noise, ramp,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

type Frame = [f64; 2];
struct Ring {
    data: Box<[Frame]>,
    index: usize,
}
impl Default for Ring {
    fn default() -> Self {
        Self::prepared(Default::default())
    }
}
impl Ring {
    fn prepared(clock: airwindows_dsp::Preparation) -> Self {
        let hz = clock.rate().map_or(0, |rate| rate.ceil() as usize);
        // 7523 * (0.66 + 1/3) < 7473. Include the longest FIR support.
        let capacity = if hz == 0 {
            32768
        } else {
            ((7473 * hz).div_ceil(44100) + 16)
                .next_power_of_two()
                .min(32768)
        };
        Self {
            data: vec![[0.; 2]; capacity].into_boxed_slice(),
            index: 0,
        }
    }
}
impl Ring {
    fn reset(&mut self) {
        self.data.fill([0.; 2]);
        self.index = 0;
    }
    #[inline]
    fn push(&mut self, v: Frame) {
        self.index = self.index.wrapping_sub(1) & (self.data.len() - 1);
        self.data[self.index] = v;
    }
    #[inline]
    fn at(&self, offset: usize) -> Frame {
        assert!(offset < self.data.len());
        self.data[(self.index + offset) & (self.data.len() - 1)]
    }
}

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

// The longest delay at 192 kHz is under 32,536 host frames.
// All pairs share a continuous recording, including through depth edits.
#[derive(Default)]
struct State {
    grid: DelayGrid,
    history: Ring,
    voices: ramp::Crossfade<f64>,
    taps: [TapBank<6, 2>; 2],
    wet: ramp::Control,
    noise: noise::Stereo,
}

impl State {
    fn ensemble(
        &mut self,
        input: Frame,
        depth: f64,
        lengths: &[[usize; 2]; 6],
        rate: f64,
    ) -> Frame {
        self.history.push(input);
        self.voices
            .render_with(depth, rate, &mut self.taps, |scale, bank| {
                let positions = bank.tune(&self.grid, scale, || {
                    lengths.map(|pair| pair.map(|n| (n as f64 * scale) as usize))
                });
                let mut sum = [0.; 2];
                for ([a, b], [l, r]) in positions.iter().zip(LEVELS) {
                    let first = a.read(|age| self.history.at(age)[0]);
                    let second = b.read(|age| self.history.at(age)[1]);
                    sum[0] += first * l;
                    sum[1] += (first + second) * r;
                }
                sum
            })
    }
}

impl Kernel<2> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            grid: Default::default(),
            history: Ring::prepared(c),
            voices: Default::default(),
            taps: Default::default(),
            wet: Default::default(),
            noise: Default::default(),
        }
    }
    fn reset(&mut self) {
        self.history.reset();
        self.voices = Default::default();
        self.wet = Default::default();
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
        let [depth, target] = params.map(f64::from);
        let scale = 0.66 + depth / 3.;
        self.grid.retune(rate);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let sum = self.ensemble(input, scale, &LENGTHS, rate);
            let wet = self.wet.at_rate(target, rate);
            let direct = 1. - wet * 0.65;
            let frame = std::array::from_fn(|ch| sum[ch] * wet + input[ch] * direct);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[test]
fn shorter_taps_follow_the_signal_and_do_not_move_the_write_head() {
    let mut state = State::default();
    // A 500 Hz test clock completes each fade in exactly one frame.
    // Left contributes to both voices, right only to its own.
    let levels = LEVELS.iter().fold([0.; 2], |[l, r], [a, b]| [l + a, r + b]);
    assert_eq!(state.ensemble([1., 2.], 4., &[[1; 2]; 6], 500.), [0.; 2]);
    assert_eq!(state.ensemble([2., 4.], 4., &[[1; 2]; 6], 500.), [0.; 2]);
    let out = state.ensemble([3., 6.], 1., &[[1; 2]; 6], 500.);
    assert!((out[0] - 2. * levels[0]).abs() < 1e-12);
    assert!((out[1] - 6. * levels[1]).abs() < 1e-12);
    assert_eq!(state.ensemble([0.; 2], 4., &[[1; 2]; 6], 500.), [0.; 2]);
    let out = state.ensemble([0.; 2], 4., &[[1; 2]; 6], 500.);
    assert!((out[0] - levels[0]).abs() < 1e-12);
    assert!((out[1] - 3. * levels[1]).abs() < 1e-12);
    state.reset();
    assert_eq!(state.ensemble([0.; 2], 4., &[[1; 2]; 6], 500.), [0.; 2]);
}
