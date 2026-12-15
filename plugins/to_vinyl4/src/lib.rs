//! ToVinyl4 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::vinyl;
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ToVinyl4",
    "rstovb",
    &[
        Parameter::new("Mid HiP", 0.203419)
            .curve(|x| x * x * 290.0 + 10.0)
            .unit("Hz"),
        Parameter::new("SideHiP", 0.3424051)
            .curve(|x| x * x * 290.0 + 10.0)
            .unit("Hz"),
        Parameter::new("H Limit", 0.32),
        Parameter::new("Gv Wear", 0.064),
    ],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    limiters: [Limiter; 2],
    mid: Band,
    side: Band,
}

#[derive(Default)]
struct Limiter {
    samples: [f64; 2],
    history: [f64; 2],
    previous: f64,
}

impl Limiter {
    fn limit(&mut self, x: f64, intensity: f64) -> (f64, f64) {
        let [previous, older] = self.samples;
        self.samples = [x, previous];
        let smooth = (older + previous + x) / 3.0;
        let delta = x - previous;
        let slope = delta / 1.3;
        let acceleration = (delta * slope - (previous - older) * slope).abs();
        let sense = acceleration * (intensity * intensity);
        let peak = sense.max(self.history[0]).max(self.history[1]).min(1.0);
        self.history = [sense, self.history[0]];
        (x * (1.0 - peak) + smooth * peak, peak)
    }

    fn smooth(&mut self, x: f64, sense: f64) -> f64 {
        let amount = sense / 2.0;
        let previous = std::mem::replace(&mut self.previous, x);
        previous * amount + x * (1.0 - amount)
    }
}

struct Settings {
    cutoff: [f64; 26],
    weights: [f64; 10],
}

impl Settings {
    fn new(control: f32, scale: f64, width: f64) -> Self {
        let mut amount = (f64::from(control * control) * 290.0 + 10.0) / 50000.0 / scale;
        let cutoff = std::array::from_fn(|_| {
            amount *= 0.992;
            amount
        });
        Self {
            cutoff,
            weights: vinyl::weights(width),
        }
    }
}

#[derive(Default)]
struct Band {
    bass: [f64; 26],
    wear: [vinyl::Groove<10>; 2],
}

impl Band {
    fn process(&mut self, input: f64, settings: &Settings) -> f64 {
        let mut high = input;
        for (bass, &amount) in self.bass.iter_mut().zip(&settings.cutoff) {
            *bass = *bass * (1.0 - amount) + high * amount;
            high -= *bass;
        }
        // Accumulate the removed signal in the original order.
        let mut removed = input - high;
        let mut sample = input - removed;
        for stage in &mut self.wear {
            let correction = stage.correction(sample, &settings.weights);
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
        let scale = math::scale(rate);
        let intensity = f64::from(limit).powf(3.0) * (32.0 / scale);
        let mid = Settings::new(mid, scale, f64::from(wear) * 9.0 + 1.0);
        let side = Settings::new(side, scale, f64::from(wear) * 4.5 + 1.0);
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
