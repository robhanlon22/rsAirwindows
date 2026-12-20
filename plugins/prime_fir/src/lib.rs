//! PrimeFIR · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise, sinc::Moving};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    filter: Moving<false>,
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        self.filter.reset();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[freq, width, spacing] = params;
        let scale = math::scale(sample_rate);
        let length = (f64::from(width) * 256.0 * scale) as usize;
        self.filter
            .tune_prime(length, freq, spacing >= 0.5, sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let (frame, _) = self.filter.process(dry);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
