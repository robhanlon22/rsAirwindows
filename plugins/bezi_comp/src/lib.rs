//! BeziComp · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel,
    bezi::{Compression, Envelope},
    clip::ClipOnly2,
    noise,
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
    envelope: Envelope,
    clip_l: ClipOnly2,
    clip_r: ClipOnly2,
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: airwindows_dsp::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Compression::new(*params, sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            let [dry_l, dry_r] = self.noise.input(*l, *r);
            let peak = dry_l.abs().max(dry_r.abs());
            let gain = self.envelope.gain(peak, &settings);
            let frame = [
                self.clip_l.process(settings.apply(dry_l, gain)),
                self.clip_r.process(settings.apply(dry_r, gain)),
            ];
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
