//! DeRez3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    de_rez::{self, Quantizer},
    noise,
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect =
    airwindows_dsp::ramp::Continuous<airwindows_dsp::resample::Return<State, 3, 2, true>, 3, 0b111>;

#[derive(Debug)]
struct State {
    phase: f64,
    points: [[f64; 3]; 2],
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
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
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [speed, resolution, _] = params.map(f64::from);
        let step = speed.powf(3.);
        let quantizer = Quantizer::biased(resolution * 15. + 1.);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            self.phase += step.max(0.0005);
            if self.phase > 1.0 {
                self.phase -= 1.0;
                self.capture(input, quantizer);
            }
            let output = self
                .points
                .map(|p| de_rez::quadratic_sum(p, self.phase) * 0.5);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
