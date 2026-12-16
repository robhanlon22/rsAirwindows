//! SmoothEQ · Airwindows (MIT)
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

use airwindows_dsp::filters::crossover::{Crossover, Tuning};

#[derive(Default)]
struct State {
    stages: [Crossover<2>; 3],

    noise: noise::Stereo,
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
        let [treble, mid, bass, high, low] = params.map(f64::from);
        let levels = [treble * 2.0, mid * 2.0];
        let bass = bass * 2.0;
        let scale = 0.25 / math::scale(rate);
        let crossovers = [high.powf(2.0) * scale, low.powf(4.0) * scale];
        let tuning = [
            (1.9047076123, 1.02331395383),
            (1.68916826762, 0.611194546878),
            (1.60391912877, 0.510317824749),
        ]
        .map(|(ratio, q)| {
            Tuning::new(
                crossovers.map(|f| (f * ratio).clamp(0.00025, 0.4999)),
                [q; 2],
            )
        });
        for (l, r) in left.iter_mut().zip(right) {
            let mut frame = self.noise.input(*l, *r);
            for (stage, coefficients) in self.stages.iter_mut().zip(&tuning) {
                frame = stage.split_bounded(frame, coefficients).mix(levels, bass);
            }

            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
