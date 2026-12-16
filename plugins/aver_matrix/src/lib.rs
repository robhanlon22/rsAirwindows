//! AverMatrix · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision, noise,
    stages::Depth,
    vinyl::{MovingAverage, weights},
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

#[derive(Default)]
struct State {
    stages: [[MovingAverage<10>; 2]; 10],
    depth: Depth<10>,
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [average, depth, mix] = params.map(f64::from);
        let weights = weights(average * 9. + 1.);
        let depth = depth * 9. + 1.;
        let whole = depth as usize;
        let fraction = depth.fract();
        // Keep the next stage warm at integer settings. The tenth stage
        // is the last one that can contribute to the output.
        let count = (whole + 1).min(self.stages.len());
        let stages = self.depth.active(&mut self.stages, count, left.len());
        let (full, last) = stages.split_at_mut(whole);
        let wet = mix * 2. - 1.;
        let dry = (1. - wet).min(1.);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let mut frame = input;
            for stage in full.iter_mut() {
                frame = std::array::from_fn(|ch| stage[ch].push(frame[ch], &weights));
            }
            if let Some(next) = last.first_mut() {
                frame = std::array::from_fn(|ch| {
                    let filtered = next[ch].push(frame[ch], &weights);
                    frame[ch] * (1. - fraction) + filtered * fraction
                });
            }
            let output = std::array::from_fn(|ch| frame[ch] * wet + input[ch] * dry);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
