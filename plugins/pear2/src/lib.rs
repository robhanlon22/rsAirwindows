//! Pear2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, noise, pear::Pole, ramp, stages::Depth};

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
    depth: Depth<16>,
    controls: ramp::Targets<3>,
    stages: [[Pole; 2]; 16],
    noise: noise::Stereo,
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [frequency, nonlinear, poles, mix] = params.map(f64::from);
        let controls =
            self.controls
                .update([frequency.powf(2.0).max(0.0001), nonlinear.powf(2.0), mix]);
        // Each original stereo stage occupied four history slots.
        let count = (poles.powf(3.0) * 16.0).ceil() as usize;
        let stages = self.depth.active(&mut self.stages, count, left.len());
        for (l, r, step) in ramp::frames(left, right) {
            let input = self.noise.input(*l, *r);
            let mut frame = input;
            let [frequency, nonlinear, mix] = controls.at(step);
            for stage in stages.iter_mut() {
                for (pole, x) in stage.iter_mut().zip(&mut frame) {
                    let cutoff = (frequency * (1.0 + *x * nonlinear)).abs().min(1.0);
                    *x = pole.process(*x, cutoff);
                }
            }
            let wet = mix * 2.0 - 1.0;
            let dry = (2.0 - mix * 2.0).min(1.0);
            let output = std::array::from_fn(|ch| frame[ch] * wet + input[ch] * dry);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
