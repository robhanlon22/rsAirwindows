//! DeRez3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    de_rez::{self, Quantizer},
    math, noise, ramp,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug)]
struct State {
    block_tail: usize,
    controls: ramp::Targets<3>,
    phase: f64,
    points: [[f64; 3]; 2],
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            block_tail: 0,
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
    fn capture(&mut self, input: [f64; 2], quantizer: Quantizer) {
        for (points, x) in self.points.iter_mut().zip(input) {
            *points = [quantizer.quantize(x), points[0], points[1]];
        }
    }
}

impl Kernel<3> for State {
    fn set_block_tail(&mut self, frames: usize) {
        self.block_tail = frames;
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let span = ramp::Span::take(&mut self.block_tail, left.len());
        let [speed, resolution, mix] = params.map(f64::from);
        let controls = self.controls.update_in(
            span,
            [
                speed.powf(3.0) / math::scale(rate),
                resolution * 15.0 + 1.0,
                mix * 2.0,
            ],
        );
        let [_, fixed_bits, _] = controls.stationary();
        let fixed_quantizer = fixed_bits.map(Quantizer::biased);
        for (l, r, ramp) in span.frames(left, right) {
            let input = self.noise.input(*l, *r);
            let [step, bits, mix] = controls.at_or_hold(ramp);
            self.phase += step.max(0.0005);
            if self.phase > 1.0 {
                self.phase -= 1.0;
                let quantizer = fixed_quantizer.unwrap_or_else(|| Quantizer::biased(bits));
                self.capture(input, quantizer);
            }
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
