//! BiquadNonLin · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision,
    biquad::{self, TransposedState},
    filters::{Bandpass, CoefficientRamp, Coefficients, Lowpass},
    noise, ramp,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BiquadNonLin",
    "rsbinl",
    &[
        Parameter::new("Type", 0.0),
        Parameter::new("Freq", 0.5).curve(biquad::frequency),
        Parameter::new("Q", 0.7071).curve(biquad::resonance),
        Parameter::new("NonLin", 0.0),
        Parameter::new("Inv/Wet", 1.0).linear(-1.0, 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    coefficients: CoefficientRamp,
    history: [TransposedState; 2],
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[mode, frequency, q, drive, mix] = params;
        let bandpass = mode > 0.5;
        // Cube in the parameter's original precision before scaling.
        let cutoff =
            ((f64::from(frequency * frequency * frequency) * 0.9999 + 0.0001) * 0.499).max(0.0001);
        let resonance = (f64::from(q * q * q) * 29.99 + 0.01).max(0.0001);
        let drive = f64::from(drive).powf(2.0);
        let wet = f64::from(mix) * 2.0 - 1.0;
        let target = if bandpass {
            Coefficients::tune::<Bandpass>(cutoff, resonance)
        } else {
            Coefficients::tune::<Lowpass>(cutoff, resonance)
        };
        self.coefficients.retune(target);
        if self.coefficients.start.feedforward[0] == 0.0 {
            self.coefficients.start = target;
        }

        for (l, r, ramp) in ramp::frames(left, right) {
            let input = self.noise.input(*l, *r);
            let coefficients = self.coefficients.at(ramp);
            let output = std::array::from_fn(|ch| {
                let x = input[ch];
                let mut driven = coefficients;
                let feed = (coefficients.feedforward[0] * (1.0 + x * drive))
                    .abs()
                    .min(1.0);
                // The middle tap stays on the ramp even while switching modes.
                driven.feedforward[0] = feed;
                driven.feedforward[2] = if bandpass { -feed } else { feed };
                let filtered = self.history[ch].filter(x, driven);
                self.history[ch].bound::<16>();
                filtered * wet + if wet > 0.0 { x * (1.0 - wet) } else { x }
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
