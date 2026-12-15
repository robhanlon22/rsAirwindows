//! BiquadStack · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision,
    filters::parametric::{Band, Tuning},
    noise, ramp,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BiquadStack",
    "rsbiqk",
    &[
        Parameter::new("Freq", 0.5),
        Parameter::new("Level", 0.5),
        Parameter::new("Reso", 0.5),
    ],
);

#[derive(Debug, Default)]
struct State {
    band: Band,
    previous: Tuning,
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [frequency, drive, resonance] = params.map(f64::from);
        let cutoff = (frequency.powf(4.0) * 19980.0 + 20.0) / sample_rate;
        let target = Tuning::new(cutoff, drive, resonance);
        if !self.previous.is_initialized() {
            self.previous = target;
        }
        for (l, r, ramp) in ramp::frames(left, right) {
            let input = self.noise.input(*l, *r);
            let settings = self.previous.interpolate(&target, ramp);
            let band = self.band.process(input, &settings);
            self.band.bound::<16>();
            let output = std::array::from_fn(|i| input[i] + band[i]);
            [*l, *r] = self.noise.output(output, precision);
        }
        self.previous = target;
    }
}
