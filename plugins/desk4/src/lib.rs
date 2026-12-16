//! Desk4 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, console::desk, math, noise};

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
    sag: desk::Envelope<4900>,
    channels: [desk::Desk; 2],
    noise: noise::Stereo,
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.sag.clear();
        self.channels = Default::default();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [drive, choke, sag, frequency, output, wet] = params.map(f64::from);
        let scale = math::scale(sample_rate);
        let drive = drive.powf(2.0);
        let response = desk::Response::new(
            scale,
            drive * 10.0 + 0.0001,
            choke.powf(3.0) * 40.0 + 0.0001,
            0.105,
        );
        let trim = drive * 2.0 + 1.0;
        let intensity = sag.powf(6.0) * 15.0 + 0.0001;
        let depth = frequency.powf(4.0) * 940.0 + 1e-5;
        let delay = ((depth * scale) as usize).clamp(1, 4880);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let saturated = self.sag.apply(dry, delay, intensity);
            let frame = std::array::from_fn(|i| {
                self.channels[i].process(dry[i], saturated[i], &response) * trim * output
            });
            [*l, *r] = self.noise.output(math::mix(dry, frame, wet), precision);
        }
    }
}
