//! Dither generators in quantizer units. Draw order matters even on silence.
use crate::{
    Kernel, Precision,
    noise::{self, Stereo},
    quantize::Resolution,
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
    resolution: Resolution,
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
        let mut steps = self.resolution.steps(params[0], params[1], rate);
        for (l, r) in left.iter_mut().zip(right) {
            let scale = steps();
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

    pub(crate) fn clear(&mut self)
    where
        T: Default,
    {
        self.samples.fill(T::default());
        self.head = 0;
        self.phase = 0.;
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
    pub fn previous(&self) -> T {
        // A feedback sample has to be read before the current write.
        let delay = ((self.rate + self.phase) / 44100.) as usize;
        debug_assert!((1..=N).contains(&delay));
        self.samples[(self.head + delay - 1) % N]
    }

    #[inline]
    pub(crate) fn replace_current(&mut self, sample: T) -> T {
        std::mem::replace(&mut self.samples[self.head], sample)
    }

    #[inline]
    pub fn taps(&self) -> [T; 10] {
        std::array::from_fn(|i| self.at(i))
    }
}

/// A fixed comb in host frames. Paul subtracts the previous draw and
/// Tape subtracts the one four frames back, even at high sample rates.
#[derive(Debug, Default)]
pub struct DrawDifference<const N: usize>([[f64; 2]; N])
where
    [[f64; 2]; N]: Default;

impl<const N: usize> DrawDifference<N>
where
    [[f64; 2]; N]: Default,
{
    #[inline]
    pub fn add(&mut self, [l, r]: [f64; 2], rng: &Stereo) -> [f64; 2] {
        const { assert!(N > 0) }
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
        x - self.0.replace_current(x)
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
fn feedback_uses_completed_draws_at_the_design_age() {
    for rate in [
        44100usize, 44101, 48000, 88199, 88200, 96000, 176400, 192000,
    ] {
        let mut history = DrawHistory::<usize, 8>::default();
        history.prepare(rate as f64);
        let mut total = 0;
        for i in 1..=44108 {
            let value = history.previous();
            if i > 8 {
                let lag = i - value;
                assert!((rate / 44100..=rate.div_ceil(44100)).contains(&lag));
                total += lag;
            }
            history.push(i);
        }
        assert_eq!(total, rate);
        history.clear();
        assert_eq!(history.previous(), 0);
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

/// Alternate sign and advance deterministic sequences at the chosen
/// 44.1 kHz cadence. Every native output still gets a rounding decision.
#[derive(Debug, Default)]
pub struct PhaseClock {
    elapsed: f64,
    phase: Phase,
}
impl PhaseClock {
    #[inline]
    pub fn tick(&mut self, rate: f64) -> (Phase, bool) {
        let result = (self.phase, self.elapsed < 44100.);
        self.elapsed += 44100.;
        if self.elapsed >= rate {
            self.elapsed -= rate;
            self.phase.advance();
        }
        result
    }
}

#[derive(Debug, Default)]
pub struct Spatial {
    fraction: DrawHistory<f64, 8>,
}
impl Spatial {
    pub fn prepare(&mut self, rate: f64) {
        self.fraction.prepare(rate);
    }

    pub fn add(&mut self, input: f64, seed: &mut u32, phase: Phase) -> f64 {
        const OMEGA: f64 = 0.5671432904097838;
        let x = bias_away_from_zero(input, 0.383);
        let first = uniform(*seed);
        noise::xorshift(seed);
        let triangular = first + (uniform(*seed) - 1.0);
        let offset = triangular * std::f64::consts::GOLDEN_RATIO - self.fraction.previous() * OMEGA;
        let fraction = x.abs().fract();
        self.fraction.push(fraction);
        let twice = fraction * 2.0;
        let folded = if twice > 1.0 { 2.0 - twice } else { twice };
        let weight = folded * OMEGA + 0.06598803584531254;
        let signed = match phase {
            Phase::Odd => -weight,
            Phase::Even => weight,
        };
        x + (offset * (1.0 - weight) + signed + 0.5) * weight
    }
}

/// Each tap, the odd correction and the last quantization error belong
/// to the same point in time. Never interpolate random values or codes.
#[derive(Debug, Default, Clone, Copy)]
struct VinylFrame {
    taps: [f64; 16],
    odd: f64,
    error: f64,
}
#[derive(Debug, Default)]
pub struct Vinyl(DrawHistory<VinylFrame, 8>);
impl Vinyl {
    pub fn prepare(&mut self, rate: f64) {
        self.0.prepare(rate);
    }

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
    pub fn shape(&mut self, input: f64, seed: &mut u32) -> f64 {
        let mut frame = self.0.previous();
        let noisy = Self::high_pass(&mut frame.taps, seed) + input;
        // Both adjustments can run when the first one crosses zero.
        if frame.odd > 0.0 {
            frame.odd -= 0.97;
        }
        if frame.odd < 0.0 {
            frame.odd += 0.97;
        }
        frame.odd -= frame.odd * frame.odd * frame.odd * 0.475;
        frame.odd += frame.error;
        let shaped = noisy + frame.odd * 0.475;
        frame.error = shaped.floor() - input;
        self.0.push(frame);
        shaped
    }
}
