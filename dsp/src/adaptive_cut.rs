//! Interleaved one-pole filters with an input-dependent cutoff.
use crate::{Precision, math, noise, stages};

#[derive(Debug, Clone, Copy)]
pub struct Settings {
    cutoff: f64,
    tightness: f64,
    wet: f64,
}
impl Settings {
    pub fn new(cutoff: f64, control: f32, wet: f32) -> Self {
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
        offset(sample, self.tightness).clamp(0.0, 1.0) * self.cutoff
    }
}

fn offset(sample: f64, tight: f64) -> f64 {
    if tight > 0.0 {
        1.0 - tight + sample.abs() * tight
    } else {
        1.0 + tight + (1.0 - sample.abs()) * tight
    }
}

#[derive(Debug, Default)]
pub struct Filter {
    history: [[f64; 2]; 2],
    bank: usize,
    noise: noise::Stereo,
}
impl Filter {
    pub fn process(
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
                *low = math::one_pole(*low, x, amount);
                select(x, *low)
            });
            self.bank ^= 1;
            [*l, *r] = self
                .noise
                .output(math::mix(input, filtered, settings.wet), precision);
        }
    }
}

/// Lowpass2 and Highpass2 use a single input-dependent coefficient per lane
/// for all four stages. A short pause preserves both alternating histories.
#[derive(Debug, Default)]
pub struct Cascade {
    depth: [stages::Depth<4>; 2],
    banks: [[[f64; 4]; 2]; 2],
    current: usize,
    noise: noise::Stereo,
}

impl Cascade {
    pub fn process(
        &mut self,
        precision: Precision,
        controls: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
        select: impl Fn(f64, f64) -> f64,
    ) {
        let [cutoff, control, poles, wet] = controls.map(f64::from);
        let tight = control * 2.0 - 1.0;
        let cutoff = if cutoff == 0.0 {
            0.0
        } else {
            cutoff.clamp(1e-7, 1.0)
        };
        let tight = if tight < 0.0 { tight * 0.5 } else { tight };
        let levels = math::stage_mix::<4>(poles);
        let count = stages::count(&levels);
        // A one-frame automation interval can visit just one bank.
        // Each bank ticks once per pair, independent of block boundaries.
        for (index, depth) in self.depth.iter_mut().enumerate() {
            let visits = if index == self.current {
                left.len().div_ceil(2)
            } else {
                left.len() / 2
            };
            if visits > 0 {
                depth.advance(count, 2 * visits, |i| {
                    for lane in &mut self.banks[index] {
                        lane[i] = 0.;
                    }
                });
            }
        }
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let filtered = std::array::from_fn(|ch| {
                let mut sample = dry[ch];
                // At either extreme of tightness, silent input closes
                // the filter. A 1e-7 floor here holds DC for minutes.
                let dynamic = offset(sample, tight);
                let coefficient = if dynamic <= 1e-7 {
                    0.0
                } else {
                    dynamic.min(1.0) * cutoff
                };
                for (low, level) in self.banks[self.current][ch][..count].iter_mut().zip(levels) {
                    *low = math::one_pole(*low, sample, coefficient);
                    sample = select(sample, *low) * level + sample * (1.0 - level);
                }
                sample
            });
            self.current ^= 1;
            [*l, *r] = self.noise.output(math::mix(dry, filtered, wet), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retirement_follows_bank_visits_across_odd_block_boundaries() {
        fn run(cascade: &mut Cascade, poles: f32, samples: &mut [f64]) {
            let mut right = samples.to_vec();
            cascade.process(
                Precision::Double,
                &[0.5, 0.5, poles, 1.],
                samples,
                &mut right,
                |_, low| low,
            );
            assert_eq!(samples, right);
        }
        for split in [false, true] {
            let mut cascade = Cascade::default();
            run(&mut cascade, 0.25, &mut [1.; 2]);
            run(&mut cascade, 0., &mut [-1.; 2047]);
            // Bank 1 missed 1,023 ticks. Bank 0 missed 1,024.
            let mut input = [1.; 2];
            if split {
                for sample in &mut input {
                    run(&mut cascade, 0.25, std::slice::from_mut(sample));
                }
            } else {
                run(&mut cascade, 0.25, &mut input);
            }
            assert_eq!(input, [0.75, 0.5]);
        }
    }

    #[test]
    fn inactive_poles_keep_both_interleaved_histories() {
        let mut cascade = Cascade::default();
        let mut run = |input, poles| {
            let mut l = [input; 2];
            let mut r = [input; 2];
            cascade.process(
                Precision::Double,
                &[0.5, 0.5, poles, 1.0],
                &mut l,
                &mut r,
                |_, low| low,
            );
            l
        };
        assert_eq!(run(1.0, 0.5), [0.25; 2]);
        assert_eq!(run(-1.0, 0.0), [-1.0; 2]);
        assert_eq!(run(1.0, 0.5), [0.5; 2]);
    }
}
