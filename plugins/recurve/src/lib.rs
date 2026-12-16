//! Recurve · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Dynamics, Stereo, curve::Follower};

airwindows_dsp::plugin!(stereo, Stereo<Recurve>, metadata::METADATA);

#[derive(Default)]
struct Recurve(Follower<2>);

impl Dynamics<0> for Recurve {
    type Settings = ();
    fn prepare<const N: usize>(&mut self, _: f64, _: &[f32; 0]) {}
    fn process<const N: usize>(&mut self, dry: [f64; N], (): &()) -> [f64; N] {
        self.0.apply(dry).map(|x| x.clamp(-0.9999, 0.9999))
    }
}
