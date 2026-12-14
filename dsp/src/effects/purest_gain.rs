//! PurestGain · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

const GAIN: Parameter = Parameter::new("Gain", 0.5).linear(-40.0, 40.0).unit("dB");

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PurestGain",
    "rspurg",
    &[GAIN, Parameter::new("Slow Fade", 1.0)],
);

#[derive(Default)]
struct State(crate::purest::Gain);

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [gain, fade] = params.map(f64::from);
        let db = GAIN.plain(gain);
        let speed = 4000.0;
        self.0.apply(precision, db, fade, speed, left, right);
    }
}
