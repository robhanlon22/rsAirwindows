//! BiquadPlus · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, biquad, noise, ramp};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BiquadPlus",
    "rsbiqp",
    &[
        Parameter::new("Type", 1.0).curve(biquad::filter_type),
        Parameter::new("Freq", 0.5).curve(biquad::frequency),
        Parameter::new("Q", 0.5).curve(biquad::resonance),
        Parameter::new("Inv/Wet", 1.0).linear(-1.0, 1.0),
    ],
);

use airwindows_dsp::filters::{classic, sections::RampedSection};

#[derive(Debug, Default)]
struct State {
    filter: RampedSection,
    noise: noise::Stereo,
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [mode, freq, q, mix] = *params;
        let mode = biquad::filter_type(f64::from(mode)) as usize;
        let frequency = (f64::from(freq * freq * freq) * 20000.0 / rate).max(0.0001);
        let resonance = f64::from(q * q * q) * 29.99 + 0.01;
        let wet = f64::from(mix) * 2.0 - 1.0;
        let target = classic::tune(mode, frequency, resonance);
        let coeffs = &mut self.filter.coefficients;
        coeffs.retune(target);
        // BiquadPlus starts at the requested response even on the first block.
        if coeffs.start.feedforward[0] == 0.0 {
            coeffs.start = target;
        }
        for (l, r, step) in ramp::frames(left, right) {
            let dry = self.noise.input(*l, *r);
            let filtered = self.filter.filter(dry, step);
            self.filter.bound::<64>();
            let output = if wet < 1.0 {
                std::array::from_fn(|i| filtered[i] * wet + dry[i] * (1.0 - wet.abs()))
            } else {
                filtered
            };
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
