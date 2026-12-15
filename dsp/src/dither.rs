//! Dither generators in quantizer units. Draw order matters even on silence.
use crate::{
    Kernel, Precision,
    noise::{self, Stereo},
    quantize::Scale,
};

fn uniform(seed: u32) -> f64 {
    f64::from(seed) / noise::UINT_MAX
}

pub trait Dither: Default + Send {
    fn add(&mut self, samples: [f64; 2], rng: &mut Stereo) -> [f64; 2];
}

#[derive(Debug, Default)]
pub struct Dithered<D> {
    generator: D,
    rng: Stereo,
}

impl<D: Dither> Kernel<2> for Dithered<D> {
    fn render(
        &mut self,
        _precision: Precision,
        _rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = Scale::new(params[0], params[1]);
        for (l, r) in left.iter_mut().zip(right) {
            let scaled = self.rng.input(*l, *r).map(|x| x * scale.input);
            let dithered = self.generator.add(scaled, &mut self.rng);
            [*l, *r] = dithered.map(|x| x.floor() / scale.output);
        }
    }
}

/// Stereo draw history. Callers choose when to advance the generators.
#[derive(Debug)]
pub struct DrawHistory<const DELAY: usize>([[f64; 2]; DELAY]);

impl<const DELAY: usize> Default for DrawHistory<DELAY> {
    fn default() -> Self {
        const { assert!(DELAY > 0) };
        Self([[0.0; 2]; DELAY])
    }
}

impl<const DELAY: usize> DrawHistory<DELAY> {
    #[inline]
    pub fn difference(&mut self, [l, r]: [f64; 2], rng: &Stereo) -> [f64; 2] {
        let draw = [uniform(rng.left), uniform(rng.right)];
        self.0.rotate_right(1);
        let [old_l, old_r] = std::mem::replace(&mut self.0[0], draw);
        [l + draw[0] - old_l, r + draw[1] - old_r]
    }
}

#[derive(Debug, Default)]
pub struct Triangular;
fn add_triangular(x: f64, seed: &mut u32) -> f64 {
    let first = x - 1.0 + uniform(*seed);
    noise::xorshift(seed);
    first + uniform(*seed)
}
impl Dither for Triangular {
    fn add(&mut self, [l, r]: [f64; 2], rng: &mut Stereo) -> [f64; 2] {
        rng.advance();
        let result = [
            add_triangular(l, &mut rng.left),
            add_triangular(r, &mut rng.right),
        ];
        rng.advance();
        result
    }
}

pub trait Draw: Default + Send {
    fn draw(&mut self, seed: &mut u32) -> f64;
}
impl Draw for Triangular {
    fn draw(&mut self, seed: &mut u32) -> f64 {
        add_triangular(0.0, seed)
    }
}
#[derive(Debug, Default)]
pub struct HighPass(f64);
impl Draw for HighPass {
    fn draw(&mut self, seed: &mut u32) -> f64 {
        noise::xorshift(seed);
        let current = uniform(*seed);
        current - std::mem::replace(&mut self.0, current)
    }
}

#[derive(Debug, Default)]
pub struct Wide<D>([D; 2]);
impl<D: Draw> Dither for Wide<D> {
    fn add(&mut self, [l, r]: [f64; 2], rng: &mut Stereo) -> [f64; 2] {
        let [left, right] = &mut self.0;
        let mut a = left.draw(&mut rng.left);
        let mut b = right.draw(&mut rng.right);
        // Reject offsets less than half a step apart, alternating up to three retries.
        if (a - b).abs() < 0.5 {
            a = left.draw(&mut rng.left);
        }
        if (a - b).abs() < 0.5 {
            b = right.draw(&mut rng.right);
        }
        if (a - b).abs() < 0.5 {
            a = left.draw(&mut rng.left);
        }
        rng.advance();
        [l + a, r + b]
    }
}
// The two FIR dither processors read the current seeds before shifting them.
#[derive(Debug, Default)]
pub struct Taps {
    histories: [[f64; 10]; 2],
    noise: Stereo,
}
impl Taps {
    pub fn render(
        &mut self,
        left: &mut [f64],
        right: &mut [f64],
        filter: impl Fn(&[f64; 10]) -> f64,
    ) {
        use crate::quantize::HD;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let draws = [uniform(self.noise.left), uniform(self.noise.right)];
            for ((history, random), (out, x)) in self
                .histories
                .iter_mut()
                .zip(draws)
                .zip([l, r].into_iter().zip(dry))
            {
                history.rotate_right(1);
                history[0] = random;
                *out = (x * HD + filter(history)).floor() / HD;
            }
            self.noise.advance();
        }
    }
}

/// The first nine draws contribute in increasing order of coefficient
/// magnitude. DoublePaul has ten cells, Ditherbox shares sixteen with Vinyl.
pub fn double_paul<const N: usize>(b: &[f64; N]) -> f64 {
    const {
        assert!(N >= 9);
    }
    b[0] * 0.061 - b[1] * 0.11 + b[8] * 0.126 - b[7] * 0.23 + b[2] * 0.25 - b[3] * 0.43 + b[6] * 0.5
        - b[5]
        + b[4]
}

fn bias_away_from_zero(x: f64, amount: f64) -> f64 {
    if x > 0.0 {
        x + amount
    } else if x < 0.0 {
        x - amount
    } else {
        x
    }
}

pub fn naturalize(channel: &mut crate::quantize::Benford, sample: f64, seed: u32) -> f64 {
    let biased = bias_away_from_zero(sample, 0.3333333333);
    channel.round_legacy(biased + uniform(seed) * 0.6666666666)
}

/// The alternating sign belongs to the stereo frame. Ditherbox advances
/// that clock even when another quantizer is selected.
#[derive(Debug, Default, Clone, Copy)]
#[non_exhaustive]
pub enum Phase {
    #[default]
    Odd,
    Even,
}

impl Phase {
    pub fn advance(&mut self) {
        *self = match self {
            Self::Odd => Self::Even,
            Self::Even => Self::Odd,
        };
    }
}

#[derive(Debug, Default)]
pub struct Spatial {
    fraction: f64,
}
impl Spatial {
    pub fn add(&mut self, input: f64, seed: &mut u32, phase: Phase) -> f64 {
        const OMEGA: f64 = 0.5671432904097838;
        let x = bias_away_from_zero(input, 0.383);
        let first = uniform(*seed);
        noise::xorshift(seed);
        let triangular = first + (uniform(*seed) - 1.0);
        let offset = triangular * 1.618033988749895 - self.fraction * OMEGA;
        self.fraction = x.abs().fract();
        let twice = self.fraction * 2.0;
        let folded = if twice > 1.0 { 2.0 - twice } else { twice };
        let weight = folded * OMEGA + 0.06598803584531254;
        let signed = match phase {
            Phase::Odd => -weight,
            Phase::Even => weight,
        };
        x + (offset * (1.0 - weight) + signed + 0.5) * weight
    }
}

/// Shared inner loop of VinylDither and Ditherbox. The caller owns the
/// tap storage because Ditherbox reuses it across algorithm changes.
#[derive(Debug, Default)]
pub struct Vinyl {
    odd: f64,
    error: f64,
}
impl Vinyl {
    fn high_pass(taps: &mut [f64; 16], seed: &mut u32) -> f64 {
        let mut residual = 0.0;
        for (index, tap) in taps.iter_mut().enumerate() {
            if index != 0 {
                noise::xorshift(seed);
            }
            residual += uniform(*seed) - 0.5;
            *tap = (*tap + residual) / 2.0;
            residual -= *tap;
        }
        residual
    }

    /// Consumes sixteen draws, ending on the last one. Both callers
    /// advance the stereo generator once more after processing the frame.
    pub fn shape(&mut self, input: f64, taps: &mut [f64; 16], seed: &mut u32) -> f64 {
        let noisy = Self::high_pass(taps, seed) + input;
        // Both adjustments can run when the first one crosses zero.
        if self.odd > 0.0 {
            self.odd -= 0.97;
        }
        if self.odd < 0.0 {
            self.odd += 0.97;
        }
        self.odd -= self.odd * self.odd * self.odd * 0.475;
        self.odd += self.error;
        let shaped = noisy + self.odd * 0.475;
        self.error = shaped.floor() - input;
        shaped
    }
}
