//! ToVinyl4 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    delay::{Fir, FractionalTap, Interval, Weights},
    math, noise, vinyl,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    limiters: [vinyl::Limiter; 2],
    mid: Band,
    side: Band,
}

struct Settings {
    cutoff: [math::Lowpass; 26],
    weights: Weights<64>,
    spacing: FractionalTap,
}

impl Settings {
    fn new(control: f32, rate: f64, width: f64) -> Self {
        let mut amount = (f64::from(control * control) * 290.0 + 10.0) / 50000.0;
        let cutoff = std::array::from_fn(|_| {
            amount *= 0.992;
            math::Lowpass::new(amount, rate)
        });
        Self {
            cutoff,
            weights: Weights::new(math::scale(rate), vinyl::weights::<10>(width)),
            spacing: FractionalTap::new(math::scale(rate)),
        }
    }
}

#[derive(Default)]
struct Band {
    bass: [f64; 26],
    wear: [(Interval, Fir<64, 1>); 2],
}

impl Band {
    fn process(&mut self, input: f64, settings: &Settings) -> f64 {
        let mut high = input;
        for (bass, &amount) in self.bass.iter_mut().zip(&settings.cutoff) {
            high -= amount.process(bass, high);
        }
        // Accumulate the removed signal in the original order.
        let mut removed = input - high;
        let mut sample = input - removed;
        for (history, average) in &mut self.wear {
            let delta = sample - history.delay(sample, settings.spacing);
            let correction = delta - average.process([delta], &settings.weights)[0];
            removed += correction;
            sample -= correction;
        }
        input - removed
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[mid, side, limit, wear] = params;
        for limiter in &mut self.limiters {
            limiter.prepare(math::scale(rate));
        }
        let intensity = f64::from(limit).powf(3.0) * 32.;
        let mid = Settings::new(mid, rate, f64::from(wear) * 9.0 + 1.0);
        let side = Settings::new(side, rate, f64::from(wear) * 4.5 + 1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let [(l_in, l_sense), (r_in, r_sense)] =
                std::array::from_fn(|i| self.limiters[i].limit(input[i], intensity));
            let center = self.mid.process(l_in + r_in, &mid);
            let width = self.side.process(l_in - r_in, &side);
            let output = [
                self.limiters[0].smooth((center + width) / 2.0, l_sense),
                self.limiters[1].smooth((center - width) / 2.0, r_sense),
            ];
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
