//! StereoEnsemble · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision, math, noise, resample, reverb::reverse_index,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "StereoEnsemble",
    "rssten",
    &[Parameter::new("Depth", 0.5), Parameter::new("FXlevel", 1.0)],
);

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

#[derive(Debug)]
struct Voice {
    history: Box<[f64]>,
    write: usize,
}

impl Voice {
    fn new(length: usize) -> Self {
        Self {
            history: vec![0.0; length + 1].into_boxed_slice(),
            write: 1,
        }
    }
    fn reset(&mut self) {
        self.history.fill(0.0);
        self.write = 1;
    }
    // Retuning keeps the old slot for the current write, then wraps at
    // the new inclusive end. A fixed delay of N returns the input N ticks later.
    fn tick(&mut self, input: f64, end: usize) -> f64 {
        self.history[self.write] = input;
        self.write = reverse_index(self.write, end);
        self.history[self.write]
    }
}

#[derive(Debug)]
struct State {
    voices: [[Voice; 2]; 6],
    interpolation: resample::Interpolator,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            voices: LENGTHS.map(|pair| pair.map(Voice::new)),
            interpolation: Default::default(),
            noise: Default::default(),
        }
    }
}

impl State {
    fn ensemble(&mut self, input: Frame, delays: [[usize; 2]; 6]) -> Frame {
        let mut sum = [0.0; 2];
        for (([left, right], [a, b]), [l, r]) in self.voices.iter_mut().zip(delays).zip(LEVELS) {
            let first = left.tick(input[0], a);
            sum[0] += first * l;
            sum[1] += (first + right.tick(input[1], b)) * r;
        }
        sum
    }
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        for voice in self.voices.iter_mut().flatten() {
            voice.reset();
        }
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
fn backwards_voice_retains_unplayed_slots_when_shortened() {
    let mut line = Voice::new(4);
    assert_eq!(line.tick(1.0, 4), 0.0);
    assert_eq!(line.tick(2.0, 4), 0.0);
    assert_eq!(line.tick(3.0, 1), 1.0);
    assert_eq!(line.tick(4.0, 1), 2.0);
    line.reset();
    assert_eq!(line.tick(0.0, 1), 0.0);
}
