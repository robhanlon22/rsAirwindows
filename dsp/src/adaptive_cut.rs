//! Interleaved one-pole filters with an input-dependent cutoff.
use crate::{math, noise, Precision};

pub(crate) struct Settings {
    cutoff: f64,
    tightness: f64,
    wet: f64,
}
impl Settings {
    pub(crate) fn new(cutoff: f64, control: f32, wet: f32) -> Self {
        let tight = f64::from(control) * 2.0 - 1.0;
        Self {
            cutoff: (cutoff + cutoff * tight * tight).clamp(0.0, 1.0),
            tightness: if tight > 0.0 {
                tight / 1.5
            } else {
                tight / 3.0
            },
            wet: f64::from(wet),
        }
    }
    fn coefficient(&self, sample: f64) -> f64 {
        let tight = self.tightness;
        let offset = if tight > 0.0 {
            1.0 - tight + sample.abs() * tight
        } else {
            1.0 + tight + (1.0 - sample.abs()) * tight
        };
        offset.clamp(0.0, 1.0) * self.cutoff
    }
}

#[derive(Default)]
pub(crate) struct Filter {
    history: [[f64; 2]; 2],
    bank: usize,
    noise: noise::Stereo,
}
impl Filter {
    pub(crate) fn process(
        &mut self,
        precision: Precision,
        settings: Settings,
        left: &mut [f64],
        right: &mut [f64],
        select: impl Fn(f64, f64) -> f64,
    ) {
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let filtered = std::array::from_fn(|ch| {
                let low = &mut self.history[self.bank][ch];
                let x = input[ch];
                let amount = settings.coefficient(x);
                *low = *low * (1.0 - amount) + x * amount;
                select(x, *low)
            });
            self.bank ^= 1;
            [*l, *r] = self
                .noise
                .output(math::mix(input, filtered, settings.wet), precision);
        }
    }
}
