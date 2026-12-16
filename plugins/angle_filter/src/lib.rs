//! AngleFilter · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision, filters::angle::Pole, math, noise, ramp, stages::Depth,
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

#[derive(Debug, Default)]
struct State {
    depth: Depth<32>,
    controls: ramp::Targets<3>,
    poles: [[Pole; 2]; 32],
    noise: noise::Stereo,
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
        let [frequency, hardness, resonance, poles] = params.map(f64::from);
        let cutoff = frequency.powf(math::scale(rate) + 2.0);
        let controls = self
            .controls
            .update([cutoff, hardness, (cutoff + resonance).min(1.0)]);
        let count = (poles * 32.0).ceil() as usize;
        let stages = self.depth.active(&mut self.poles, count, left.len());
        for (l, r, step) in ramp::frames(left, right) {
            let mut frame = self.noise.input(*l, *r);
            let [base, hardness, resonance] = controls.at(step);
            // Keep modulation within the range of a full-scale input.
            // Larger values can make the position and angle reinforce one another.
            let limit = (base + 0.5).max(1.0);
            for stage in stages.iter_mut() {
                for (pole, sample) in stage.iter_mut().zip(&mut frame) {
                    let frequency = (base + sample.abs() * (hardness - 0.5)).clamp(0., limit);
                    let feedback = frequency * (1. - resonance) + resonance;
                    // Hardness can close a pole for just part of a waveform.
                    // Release old notes only when the control also closes.
                    if base < math::NEAR_DC {
                        pole.release_near_dc(base.max(frequency));
                    }
                    *sample = pole.resonant(*sample, frequency, feedback);
                }
            }
            [*l, *r] = self.noise.output(frame.map(f64::sin), precision);
        }
    }
}
