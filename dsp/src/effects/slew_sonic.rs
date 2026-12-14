//! SlewSonic · Airwindows (MIT)
use crate::filters::{
    sections::{Slew, Tuning},
    Lowpass,
};
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "SlewSonic",
    "rsslsn",
    &[
        Parameter::new("Mute", 0.5).linear(5.0, 25.0).unit("kHz"),
        Parameter::new("Bright", 0.0),
    ],
);

#[derive(Default)]
struct State {
    filter: Slew,
    noise: crate::noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [mute, bright] = params.map(f64::from);
        let frequency = ((mute * 20000.0 + 5000.0) / sample_rate).min(0.499);
        let tuning = Tuning::new::<Lowpass>(frequency, [2.2469796, 0.80193774, 0.55495813, 0.5]);
        let levels = crate::math::stage_mix(bright);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = self.filter.process(input, &tuning, levels);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
