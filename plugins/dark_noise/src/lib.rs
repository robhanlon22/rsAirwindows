//! DarkNoise · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise, vinyl};

airwindows_dsp::plugin!(stereo,airwindows_dsp::ramp::Continuous<State,4>, metadata::METADATA);

const BINS: usize = 8192;

#[derive(Debug)]
struct Reservoir {
    bins: Box<[[f64; 2]]>,
    active: usize,
    previous: [f64; 2],
    level: [f64; 2],
}

impl Default for Reservoir {
    fn default() -> Self {
        Self {
            bins: vec![[0.5; 2]; BINS].into_boxed_slice(),
            active: 1,
            previous: [0.0; 2],
            level: [0.5; 2],
        }
    }
}
impl Reservoir {
    fn reset(&mut self) {
        self.bins.fill([0.5; 2]);
        self.active = 1;
        self.previous = [0.0; 2];
        self.level = [0.5; 2];
    }

    fn approach(&mut self, target: usize) {
        if target < self.active {
            // The sum tracks deviations from 0.5. Remove the actual
            // sample leaving the active prefix and park a neutral bin.
            self.active -= 1;
            let removed = std::mem::replace(&mut self.bins[self.active], [0.5; 2]);
            for (sum, sample) in self.level.iter_mut().zip(removed) {
                *sum -= sample - 0.5;
            }
        } else if target > self.active {
            self.active += 1;
        }
    }

    fn draw(&mut self, seeds: [u32; 2], settings: &Settings) -> [f64; 2] {
        self.approach(settings.target);
        // The reservoir shrinks by one bin per frame. Scaling the entire
        // sum by the smaller destination count would cause a burst.
        let volume = if self.active > settings.target {
            normalization(self.active)
        } else {
            settings.volume
        };
        std::array::from_fn(|ch| {
            // The current draw chooses a bin. The preceding draw fills it.
            let value = f64::from(seeds[ch]) / noise::UINT_MAX;
            // The largest seed maps to exactly 1.0.
            let index = ((value * self.active as f64) as usize).min(self.active - 1);
            let old = std::mem::replace(&mut self.bins[index][ch], self.previous[ch]);
            self.level[ch] -= old;
            self.level[ch] += self.previous[ch];
            self.previous[ch] = value;
            (self.level[ch] - 0.5) * volume
        })
    }
}

fn normalization(count: usize) -> f64 {
    let width = count as f64;
    width.recip() * width.sqrt()
}

#[derive(Debug)]
struct Settings {
    target: usize,
    volume: f64,
    weights: [f64; 9],
    taps: usize,
    poles: usize,
    fraction: f64,
    dark: f64,
    output: f64,
    wet: f64,
}
impl Settings {
    fn new(params: &[f32; 4]) -> Self {
        let [frequency, dark, output, wet] = params.map(f64::from);
        let target = ((frequency.powf(3.0) * BINS as f64) as usize).max(2);
        let width = frequency.powf(2.0) * 8.0 + 2.0;
        let depth = frequency * 9.0 + 1.0;
        Self {
            target,
            volume: normalization(target),
            weights: vinyl::weights(width),
            // At full width the original uses nine taps with a divisor of ten.
            taps: (width.ceil() as usize).min(9),
            poles: depth.floor() as usize + 1,
            fraction: depth.fract(),
            dark,
            output: output * 0.5,
            wet,
        }
    }
}

#[derive(Debug, Default)]
struct Pole([[f64; 2]; 11]);

impl Pole {
    #[inline]
    fn process(&mut self, input: [f64; 2], settings: &Settings) -> [f64; 2] {
        let mut carry = input;
        let mut sum = [0.0; 2];
        for (slot, &weight) in self.0.iter_mut().zip(&settings.weights[..settings.taps]) {
            sum[0] += carry[0] * weight;
            sum[1] += carry[1] * weight;
            std::mem::swap(slot, &mut carry);
        }
        // A wider window can expose these next two samples. The rest
        // of the history stays frozen until the width increases.
        self.0[settings.taps + 1] = self.0[settings.taps];
        self.0[settings.taps] = carry;
        sum
    }
}

#[derive(Debug, Default)]
struct Smoother([Pole; 11]);
impl Smoother {
    fn process(&mut self, input: [f64; 2], settings: &Settings) -> [f64; 2] {
        let mut x = input;
        let mut previous = input;
        // Always tick the last fractional pole, even at zero contribution.
        for pole in &mut self.0[..settings.poles] {
            previous = x;
            x = pole.process(x, settings);
        }
        std::array::from_fn(|ch| {
            let dark = previous[ch] * (1.0 - settings.fraction) + x[ch] * settings.fraction;
            let mixed = if settings.dark == 1.0 {
                dark
            } else {
                dark * settings.dark + input[ch] * (1.0 - settings.dark)
            };
            mixed * settings.output
        })
    }
}

#[derive(Debug, Default)]
struct State {
    generator: airwindows_dsp::resample::Generator,
    seeds: noise::Stereo,
    reservoir: Reservoir,
    smoother: Smoother,
    noise: noise::Stereo,
}

impl Kernel<4> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            generator: airwindows_dsp::resample::Generator::prepared(c),
            seeds: Default::default(),
            reservoir: Default::default(),
            smoother: Default::default(),
            noise: Default::default(),
        }
    }
    fn reset(&mut self) {
        self.generator.reset();
        self.seeds = Default::default();
        self.reservoir.reset();
        self.smoother = Default::default();
        self.noise = Default::default();
    }
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings::new(params);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let filtered = self.generator.render(rate, || {
                let raw = self
                    .reservoir
                    .draw([self.seeds.left, self.seeds.right], &settings);
                self.seeds.advance();
                self.smoother.process(raw, &settings)
            });
            [*l, *r] = self
                .noise
                .output(math::mix(dry, filtered, settings.wet), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_largest_seed_replaces_the_last_active_bin_and_reset_reuses_storage() {
        let mut state = State::default();
        let address = state.reservoir.bins.as_ptr();
        let settings = Settings::new(&[1.0; 4]);
        state.reservoir.active = BINS;
        state.reservoir.previous = [0.75, 0.25];
        state.reservoir.draw([u32::MAX; 2], &settings);
        assert_eq!(state.reservoir.bins[BINS - 1], [0.75, 0.25]);
        state.reset();
        assert_eq!(state.reservoir.bins.as_ptr(), address);
        assert_eq!(state.reservoir.bins[BINS - 1], [0.5, 0.5]);
        assert_eq!(state.reservoir.active, 1);
    }

    #[test]
    fn moving_the_boundary_keeps_the_sum_of_the_active_bins() {
        let mut reservoir = Reservoir::default();
        let mut noise = noise::Stereo::default();
        for frequency in [0.25, 0., 0.15, 0.1, 0.25, 0.] {
            let settings = Settings::new(&[frequency, 0., 1., 1.]);
            for frame in 0..160 {
                let seeds = if frame % 7 == 0 {
                    [u32::MAX, 0]
                } else {
                    [noise.left, noise.right]
                };
                reservoir.draw(seeds, &settings);
                noise.advance();
                for ch in 0..2 {
                    let sum: f64 = reservoir.bins[..reservoir.active]
                        .iter()
                        .map(|bin| bin[ch] - 0.5)
                        .sum();
                    assert!((reservoir.level[ch] - 0.5 - sum).abs() < 1e-12);
                }
            }
        }
    }
}
