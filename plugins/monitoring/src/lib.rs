//! Monitoring · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision,
    monitor::{MODES, Monitor},
    quantize::Benford,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Monitoring, _>(
    "Monitoring",
    "rsmoni",
    &[Parameter::new("Monitor", 0.0).menu(MODES)],
);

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
        // The first release reuses its initial denormal seeds on every sample.
        self.0
            .listen(rate, params, left, right, |noise, l, r| noise.input(l, r));
    }
}
