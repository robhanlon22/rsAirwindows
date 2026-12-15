//! Dither generators in quantizer units. Draw order matters even on silence.
use crate::{
    Kernel, Precision,
    noise::{self, Stereo},
    quantize::Scale,
};

fn uniform(seed: u32) -> f64 {
    f64::from(seed) / noise::UINT_MAX
}

pub(crate) trait Dither: Default + Send {
    fn add(&mut self, samples: [f64; 2], rng: &mut Stereo) -> [f64; 2];
}

#[derive(Default)]
pub(crate) struct Dithered<D> {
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

// Paul subtracts the previous draw, Tape uses the draw four samples back.
pub(crate) struct Difference<const DELAY: usize>([[f64; 2]; DELAY]);
impl<const DELAY: usize> Default for Difference<DELAY> {
    fn default() -> Self {
        Self([[0.0; 2]; DELAY])
    }
}
impl<const DELAY: usize> Dither for Difference<DELAY> {
    fn add(&mut self, [l, r]: [f64; 2], rng: &mut Stereo) -> [f64; 2] {
        rng.advance();
        let draw = [uniform(rng.left), uniform(rng.right)];
        self.0.rotate_right(1);
        let [old_l, old_r] = std::mem::replace(&mut self.0[0], draw);
        if DELAY == 4 {
            rng.advance();
        }
        [l + draw[0] - old_l, r + draw[1] - old_r]
    }
}

#[derive(Default)]
pub(crate) struct Triangular;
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

pub(crate) trait Draw: Default + Send {
    fn draw(&mut self, seed: &mut u32) -> f64;
}
impl Draw for Triangular {
    fn draw(&mut self, seed: &mut u32) -> f64 {
        add_triangular(0.0, seed)
    }
}
#[derive(Default)]
pub(crate) struct HighPass(f64);
impl Draw for HighPass {
    fn draw(&mut self, seed: &mut u32) -> f64 {
        noise::xorshift(seed);
        let current = uniform(*seed);
        current - std::mem::replace(&mut self.0, current)
    }
}

#[derive(Default)]
pub(crate) struct Wide<D>([D; 2]);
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
#[derive(Default)]
pub(crate) struct Taps {
    histories: [[f64; 10]; 2],
    noise: Stereo,
}
impl Taps {
    pub(crate) fn render(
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
