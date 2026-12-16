//! Recurve · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor,
    linked::{Dynamics, Stereo, curve::Follower},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Stereo<Recurve>, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

#[derive(Default)]
struct Recurve(Follower<2>);

impl Dynamics<0> for Recurve {
    type Settings = ();
    fn prepare<const N: usize>(&mut self, _: f64, _: &[f32; 0]) {}
    fn process<const N: usize>(&mut self, dry: [f64; N], (): &()) -> [f64; N] {
        self.0.apply(dry).map(|x| x.clamp(-0.9999, 0.9999))
    }
}
