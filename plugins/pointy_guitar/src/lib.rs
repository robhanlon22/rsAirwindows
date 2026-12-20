//! PointyGuitar · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::guitar;

airwindows_dsp::plugin!(stereo, guitar::Gated<State, false>, metadata::METADATA);

#[derive(Default)]
struct State;

// The cubic correction saturates at one. Limit the input so
// compounded stage gain cannot grow past the knee.
fn saturate(sample: f64) -> f64 {
    let x = sample.clamp(-2.0, 2.0);
    x - (x * (x.abs() * 0.654) * (x.abs() * 0.654)).clamp(-1.0, 1.0)
}

impl guitar::GatedShaper for State {
    fn process(&mut self, _: usize, drive: f64, frame: [f64; 2]) -> [f64; 2] {
        frame.map(|x| saturate(x * drive))
    }
}
