//! HardVacuum · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, delay::PhaseDelay, distortion, math, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 5>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    previous: [PhaseDelay<1>; 2],
    noise: noise::Stereo,
}

struct Cascade {
    full: usize,
    fraction: f64,
    blend: f64,
    final_drive: f64,
    warmth: f64,
    aura: f64,
    rate: f64,
}

impl Cascade {
    fn process(&self, previous: &mut PhaseDelay<1>, mut x: f64) -> f64 {
        // Aura is measured once from the dry signal, even at zero drive.
        let skew = distortion::skew(previous, x, self.aura, self.rate);
        if self.fraction == 0.0 {
            return x;
        }
        let mut last_input = x;
        for _ in 0..self.full {
            last_input = x;
            x = self.stage(x, skew, distortion::SKEW_GAIN);
        }
        let next = self.stage(x, skew, self.fraction * self.final_drive);
        if self.blend == 1.0 {
            return next;
        }
        // A completed final stage has less drive than the next full
        // stage. A new stage also adds warmth and skew even at zero
        // drive. Fade *both* changes from the exact integer endpoint.
        let prior = if self.full == 0 {
            x
        } else {
            self.stage(last_input, skew, self.final_drive)
        };
        prior + (next - prior) * self.blend
    }

    fn stage(&self, x: f64, skew: f64, drive: f64) -> f64 {
        let weight = if x > 0.0 {
            drive - self.warmth
        } else {
            drive + self.warmth
        };
        let wet = distortion::rectify(x, skew, drive);
        // Slew enters both weights and can amplify the previous peak
        // four times. Keep the bound inside the wet cascade.
        (x * (1.0 - weight + skew) + wet * (weight + skew)).clamp(-16.0, 16.0)
    }
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [drive, warmth, aura, output, wet] = params.map(f64::from);
        let stages = drive * 2.0;
        let stages = if stages > 1.0 {
            stages * stages
        } else {
            stages
        };
        let full = (stages.ceil() as usize).saturating_sub(1);
        let fraction = stages - full as f64;
        // Round the join over the first quarter of each stage. Keep
        // the original transfer for the rest of the travel.
        let t = (fraction * 4.0).min(1.0);
        let cascade = Cascade {
            full,
            fraction,
            blend: t * t * (3.0 - 2.0 * t),
            final_drive: 1.0 + 0.557079633 * (1.0 - warmth),
            warmth: warmth / clip::SINE_LIMIT,
            aura: aura * distortion::SLEW_LIMIT,
            rate,
        };
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.high_gain_input(*l, *r);
            let processed =
                std::array::from_fn(|ch| cascade.process(&mut self.previous[ch], dry[ch]) * output);
            [*l, *r] = self.noise.output(math::mix(dry, processed, wet), precision);
        }
    }
}
