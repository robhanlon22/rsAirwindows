//! PurestFade · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, purest};

const GAIN: Parameter = Parameter::new("Gain", 0.5).linear(-40.0, 40.0).unit("dB");

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("PurestFade", "rspurf", &[GAIN, Parameter::new("Fade", 1.0)]);

#[derive(Default)]
struct State(purest::Gain);

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [gain, fade] = params.map(f64::from);
        let db = GAIN.plain(gain);
        let speed = rate * 0.004 / fade.max(0.0027);
        self.0.apply(precision, db, fade, speed, left, right);
    }
}
