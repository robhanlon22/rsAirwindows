//! Monitoring · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, monitor::Monitor, quantize::Benford};

airwindows_dsp::plugin!(stereo, Monitoring, metadata::METADATA);

#[derive(Default)]
struct Monitoring(Monitor<Benford>);

impl Kernel<1> for Monitoring {
    fn reset(&mut self) {
        self.0.reset();
    }

    fn render(
        &mut self,
        _: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        // The first edition reuses the initial seeds on every sample.
        self.0.listen(rate, params, left, right, |noise, l, r| {
            noise.high_gain_input(l, r)
        });
    }
}
