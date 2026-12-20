//! PowerSag · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise, sag};

type Smoothed = airwindows_dsp::ramp::Continuous<
    State,
    2,
    { u64::MAX },
    airwindows_dsp::ramp::AfterQuiet<0b10, 0b01>,
>;
airwindows_dsp::plugin!(stereo, Smoothed, metadata::METADATA);

#[derive(Default)]
struct State {
    supply: sag::VariableSupply,
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        self.supply.reset();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [depth, speed] = params.map(f64::from);
        let intensity = depth.powf(5.0) * 80.0;
        let delay = (speed.powf(2.0) * 3900.0) as usize + 1;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let frame = self.supply.apply_at(dry, delay, intensity, rate);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
