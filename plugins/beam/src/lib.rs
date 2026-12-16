//! Beam · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision, math,
    noise::{self, RESOLUTIONS},
};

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

#[derive(Debug)]
struct State {
    last_sample_l: [f32; 100],
    last_sample_r: [f32; 100],
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            last_sample_l: [0.0; 100],
            last_sample_r: [0.0; 100],
            noise: noise::Stereo::default(),
        }
    }
}

fn quantize(history: &mut [f32; 100], sample: f64, depth: usize, sonority: f32) -> f64 {
    let lower = sample.floor() as i32;
    let upper = (sample + 1.0).floor() as i32;
    let mut slew = 0.0f32;
    for pair in history[..=depth].windows(2) {
        slew += pair[1] - pair[0];
    }
    let limit = sonority.min(sample.abs() as f32);
    let score = |candidate: i32| {
        let expected = slew + (history[0] - candidate as f32);
        (f64::from(expected).abs() - f64::from(limit)).abs() as f32
    };
    let output = if score(lower) < score(upper) {
        lower
    } else {
        upper
    };
    history.copy_within(..=depth, 1);
    history[0] = output as f32;
    f64::from(output)
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        _precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[quant, focus, derez] = params;
        let sonority = (f64::from(focus) * 1.618033988749895) as f32;
        let depth = ((17.0 * math::scale(sample_rate)) as usize).clamp(3, 98);
        let resolution = if RESOLUTIONS.index(quant) == 1 {
            8388608.0
        } else {
            32768.0
        };
        let scale = ((resolution * (1.0 - f64::from(derez)).powf(6.0)) as f32).max(0.0001);
        let level = f64::from(scale.max(8.0));
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            self.noise.advance();
            *l = quantize(
                &mut self.last_sample_l,
                input[0] * f64::from(scale),
                depth,
                sonority,
            ) / level;
            *r = quantize(
                &mut self.last_sample_r,
                input[1] * f64::from(scale),
                depth,
                sonority,
            ) / level;
        }
    }
}
