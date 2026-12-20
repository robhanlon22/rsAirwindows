//! Recurve · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Dynamics, Stereo, curve::Follower};

airwindows_dsp::plugin!(stereo, Stereo<Recurve>, metadata::METADATA);

#[derive(Default)]
struct Recurve(Follower<2>);

impl Dynamics<0> for Recurve {
    type Settings = airwindows_dsp::stages::Hold;
    fn prepare<const N: usize>(&mut self, rate: f64, _: &[f32; 0]) -> Self::Settings {
        Self::Settings::new(rate, 44100.)
    }
    fn process<const N: usize>(&mut self, dry: [f64; N], hold: &Self::Settings) -> [f64; N] {
        self.0
            .apply_at(dry, *hold)
            .map(|x| x.clamp(-0.9999, 0.9999))
    }
}
