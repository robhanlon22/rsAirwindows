//! StereoFX · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, math, noise};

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

use airwindows_dsp::{clip::SINE_LIMIT, routing};

#[derive(Default)]
struct State {
    side_bass: f64,
    noise: noise::Stereo,
}

fn bend(sample: f64, amount: f64, magnitude: f64) -> f64 {
    if sample > 0.0 {
        sample * (1.0 - amount) + magnitude * amount
    } else {
        sample * (1.0 - amount) - magnitude * amount
    }
}

fn widen(mut side: f64, mut density: f64, sustain: f64) -> f64 {
    let angle = |x: f64| (x.abs() * SINE_LIMIT).min(SINE_LIMIT);
    while density > 1.0 {
        let shaped = angle(side).sin();
        side = if side > 0.0 { shaped } else { -shaped };
        density -= 1.0;
    }
    side = bend(side, density, angle(side).sin());
    bend(
        side,
        sustain,
        (1.0 - angle(side).cos()) * std::f64::consts::PI,
    )
}

impl State {
    fn remove_side_bass(&mut self, side: f64, cutoff: f64) -> f64 {
        let offset = 0.666666666666666 + (1.0 - side.abs()) * -0.33333333333333;
        let amount = offset.clamp(0.0, 1.0) * cutoff;
        // The original selector never alternates. One history runs at full rate.
        self.side_bass = math::one_pole(self.side_bass, side, amount);
        side - self.side_bass
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        const SCALE: f64 = 1.273239544735162;
        let [width, mono_bass, squish] = params.map(f64::from);
        let density = width * 2.4;
        let sustain = 1.0 - 1.0 / (1.0 + density / 7.0);
        let cutoff = mono_bass.powf(3.0) / math::scale(rate);
        for (l, r) in left.iter_mut().zip(right) {
            let [mid, side] = routing::sum_difference(self.noise.input(*l, *r));
            let side = self.remove_side_bass(widen(side, density, sustain), cutoff);
            let mid = bend(
                mid,
                squish,
                (mid.abs() / SCALE).min(SINE_LIMIT).sin() * SCALE,
            );
            [*l, *r] = self.noise.output(routing::decode(mid, side), precision);
        }
    }
}
