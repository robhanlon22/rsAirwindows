//! HardVacuum · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, clip, distortion, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

#[derive(Debug, Default)]
struct State {
    previous: [f64; 2],
    noise: noise::Stereo,
}

struct Cascade {
    stages: f64,
    final_drive: f64,
    warmth: f64,
    aura: f64,
}

impl Cascade {
    fn process(&self, previous: &mut f64, mut x: f64) -> f64 {
        // Aura is measured once from the dry signal, even at zero drive.
        let skew = distortion::skew(previous, x, self.aura);
        let mut remaining = self.stages;
        while remaining > 0.0 {
            let drive = if remaining > 1.0 {
                distortion::SKEW_GAIN
            } else {
                remaining * self.final_drive
            };
            let weight = if x > 0.0 {
                drive - self.warmth
            } else {
                drive + self.warmth
            };
            let wet = distortion::rectify(x, skew, drive);
            x = x * (1.0 - weight + skew) + wet * (weight + skew);
            // Slew enters both weights and can amplify the previous peak
            // four times. Keep the bound inside the wet cascade.
            x = x.clamp(-16.0, 16.0);
            remaining -= 1.0;
        }
        x
    }
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [drive, warmth, aura, output, wet] = params.map(f64::from);
        let stages = drive * 2.0;
        let cascade = Cascade {
            stages: if stages > 1.0 {
                stages * stages
            } else {
                stages
            },
            final_drive: 1.0 + 0.557079633 * (1.0 - warmth),
            warmth: warmth / clip::SINE_LIMIT,
            aura: aura * distortion::SLEW_LIMIT,
        };
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let processed =
                std::array::from_fn(|ch| cascade.process(&mut self.previous[ch], dry[ch]) * output);
            [*l, *r] = self.noise.output(math::mix(dry, processed, wet), precision);
        }
    }
}
