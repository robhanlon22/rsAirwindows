//! DeRez3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, de_rez, math, noise, ramp};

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
    controls: ramp::Targets<3>,
    phase: f64,
    points: [[f64; 3]; 2],
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            controls: Default::default(),
            phase: 1.0,
            points: [[0.; 3]; 2],
            noise: Default::default(),
        }
    }
}

impl State {
    /// Capture an instantaneous sample on each wrap. Unlike DeBez,
    /// this version does not average the samples between captures.
    fn advance(&mut self, input: [f64; 2], step: f64, bits: f64) {
        self.phase += step.max(0.0005);
        if self.phase > 1.0 {
            self.phase -= 1.0;
            let scale = 2.0_f64.powf(bits);
            for (points, x) in self.points.iter_mut().zip(input) {
                let quantized = (x * scale + 0.5 / scale).floor() / scale;
                *points = [quantized, points[0], points[1]];
            }
        }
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
        let [speed, resolution, mix] = params.map(f64::from);
        let controls = self.controls.update([
            speed.powf(3.0) / math::scale(rate),
            resolution * 15.0 + 1.0,
            mix * 2.0,
        ]);
        for (l, r, ramp) in ramp::frames(left, right) {
            let input = self.noise.input(*l, *r);
            let [step, bits, mix] = controls.at(ramp);
            self.advance(input, step, bits);
            let dry = (2.0 - mix).clamp(0.0, 1.0);
            let wet = mix.clamp(0.0, 1.0);
            let output = std::array::from_fn(|i| {
                let value = de_rez::quadratic_sum(self.points[i], self.phase) * 0.5;
                wet * value + dry * input[i]
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
