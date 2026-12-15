//! Recurve · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor,
    linked::{Dynamics, Stereo, curve::Follower},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<Stereo<Recurve>, _>("Recurve", "rsrecr", &[]);

#[derive(Default)]
struct Recurve(Follower<2>);

impl Dynamics<0> for Recurve {
    type Settings = ();
    fn prepare<const N: usize>(&mut self, _: f64, _: &[f32; 0]) {}
    fn process<const N: usize>(&mut self, dry: [f64; N], (): &()) -> [f64; N] {
        self.0.apply(dry).map(|x| x.clamp(-0.9999, 0.9999))
    }
}
