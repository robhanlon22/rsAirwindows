//! BiquadHiLo · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::filters::{
    Highpass, Lowpass,
    sections::{Cut, Tuning},
};
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BiquadHiLo",
    "rsbiqh",
    &[
        Parameter::new("Highpas", 0.0),
        Parameter::new("Lowpass", 0.0),
    ],
);

#[derive(Default)]
struct State {
    high: Cut,
    low: Cut,
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        const Q: [f64; 3] = [1.93185165, 0.70710678, 0.51763809];
        let [high, low] = params.map(f64::from);
        let high_pass = Tuning::new::<Highpass>((high * 330.0 + 20.0) / sample_rate, Q);
        let low_pass =
            Tuning::new::<Lowpass>(((1.0 - low).powf(2.0) * 17000.0 + 3000.0) / sample_rate, Q);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = self.high.process(input, &high_pass, high != 0.0);
            let frame = self.low.process(frame, &low_pass, low != 0.0);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asymmetric_cutoff_changes_do_not_pump_the_filter_banks() {
        for (rate, high, low) in [(44100.0, 1, 3), (192000.0, 8, 2)] {
            let mut state = State::default();
            for block in 0..2600 {
                let (control, input, n) = if block % 2 == 0 {
                    (0.99, 0.125, high)
                } else {
                    (0.01, -0.25, low)
                };
                let mut l = [input; 8];
                let mut r = [input * -0.75; 8];
                state.render(
                    Precision::Double,
                    rate,
                    &[control; 2],
                    &mut l[..n],
                    &mut r[..n],
                );
                assert!(
                    l.into_iter().chain(r).all(|x| x.abs() < 4096.0),
                    "{rate} Hz, block {block} gave {l:?} {r:?}"
                );
            }
        }
    }
}
