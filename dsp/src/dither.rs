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
    fn prepare(&mut self, _rate: f64) {}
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
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.generator.prepare(rate);
        let scale = Scale::new(params[0], params[1]);
        for (l, r) in left.iter_mut().zip(right) {
            let scaled = self.rng.input(*l, *r).map(|x| x * scale.input);
            let dithered = self.generator.add(scaled, &mut self.rng);
            [*l, *r] = dithered.map(|x| x.floor() / scale.output);
        }
    }
}

/// Keep the mean time between draws exact without interpolating random
/// numbers. A common fractional origin keeps all taps distinct, preserving
/// the distribution of the sum. The final quantizer always runs natively.
#[derive(Debug)]
pub struct DrawHistory<T, const N: usize> {
    samples: [T; N],
    head: usize,
    phase: f64,
    rate: f64,
}

impl<T: Default + Copy, const N: usize> Default for DrawHistory<T, N> {
    fn default() -> Self {
        const { assert!(N.is_power_of_two()) }
        Self {
            samples: [T::default(); N],
            head: 0,
            phase: 0.,
            rate: 44100.,
        }
    }
}

impl<T: Copy, const N: usize> DrawHistory<T, N> {
    pub fn prepare(&mut self, rate: f64) {
        self.rate = rate;
    }

    #[inline]
    pub fn push(&mut self, draw: T) {
        self.head = (self.head + N - 1) % N;
        self.samples[self.head] = draw;
        self.phase = (self.phase + self.rate) % 44100.;
    }

    #[inline]
    pub fn at(&self, lag: usize) -> T {
        let age = ((self.rate * lag as f64 + self.phase) / 44100.) as usize;
        debug_assert!(age < N);
        self.samples[(self.head + age) % N]
    }

    #[inline]
    pub fn taps(&self) -> [T; 10] {
        std::array::from_fn(|i| self.at(i))
    }
}

impl<const N: usize> DrawHistory<[f64; 2], N> {
    #[inline]
    pub fn difference(&mut self, [l, r]: [f64; 2], rng: &Stereo, lag: usize) -> [f64; 2] {
        let draw = [uniform(rng.left), uniform(rng.right)];
        self.push(draw);
        let [old_l, old_r] = self.at(lag);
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
    fn prepare(&mut self, _rate: f64) {}
    fn retry(&mut self, seed: &mut u32) -> f64 {
        self.draw(seed)
    }
    fn draw(&mut self, seed: &mut u32) -> f64;
}
impl Draw for Triangular {
    fn draw(&mut self, seed: &mut u32) -> f64 {
        add_triangular(0.0, seed)
    }
}
#[derive(Debug, Default)]
pub struct HighPass(DrawHistory<f64, 8>);
impl Draw for HighPass {
    fn prepare(&mut self, rate: f64) {
        self.0.prepare(rate);
    }
    fn draw(&mut self, seed: &mut u32) -> f64 {
        noise::xorshift(seed);
        let x = uniform(*seed);
        self.0.push(x);
        x - self.0.at(1)
    }
    fn retry(&mut self, seed: &mut u32) -> f64 {
        // A rejected candidate belongs to this same frame.
        noise::xorshift(seed);
        let x = uniform(*seed);
        x - std::mem::replace(&mut self.0.samples[self.0.head], x)
    }
}

#[derive(Debug, Default)]
pub struct Wide<D>([D; 2]);
impl<D: Draw> Dither for Wide<D> {
    fn prepare(&mut self, rate: f64) {
        for d in &mut self.0 {
            d.prepare(rate);
        }
    }
    fn add(&mut self, [l, r]: [f64; 2], rng: &mut Stereo) -> [f64; 2] {
        let [left, right] = &mut self.0;
        let mut a = left.draw(&mut rng.left);
        let mut b = right.draw(&mut rng.right);
        // Reject offsets less than half a step apart, alternating up to three retries.
        if (a - b).abs() < 0.5 {
            a = left.retry(&mut rng.left);
        }
        if (a - b).abs() < 0.5 {
            b = right.retry(&mut rng.right);
        }
        if (a - b).abs() < 0.5 {
            a = left.retry(&mut rng.left);
        }
        rng.advance();
        [l + a, r + b]
    }
}
// The two FIR dither processors read the current seeds before shifting them.
#[derive(Debug, Default)]
pub struct Taps {
    histories: [DrawHistory<f64, 64>; 2],
    noise: Stereo,
}
impl Taps {
    pub fn render(
        &mut self,
        left: &mut [f64],
        right: &mut [f64],
        rate: f64,
        filter: impl Fn(&[f64; 10]) -> f64,
    ) {
        use crate::quantize::HD;
        for h in &mut self.histories {
            h.prepare(rate);
        }
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let draws = [uniform(self.noise.left), uniform(self.noise.right)];
            for ((history, random), (out, x)) in self
                .histories
                .iter_mut()
                .zip(draws)
                .zip([l, r].into_iter().zip(dry))
            {
                history.push(random);
                *out = (x * HD + filter(&history.taps())).floor() / HD;
            }
            self.noise.advance();
        }
    }
}

#[test]
fn all_ten_draws_keep_their_mean_age_and_never_collide() {
    for rate in [44100usize, 44101, 48000, 88199, 96000, 192000] {
        let mut h = DrawHistory::<usize, 64>::default();
        h.prepare(rate as f64);
        let mut ages = [0; 10];
        for frame in 1..=44164 {
            h.push(frame);
            if frame > 64 {
                let taps = h.taps();
                assert!(taps.windows(2).all(|w| w[0] > w[1]));
                for (sum, value) in ages.iter_mut().zip(taps) {
                    *sum += frame - value;
                }
            }
        }
        assert_eq!(ages, std::array::from_fn(|n| n * rate));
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
