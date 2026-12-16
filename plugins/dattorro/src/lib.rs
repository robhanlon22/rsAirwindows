//! Dattorro · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision,
    filters::svf::{Section, Tuning},
    math, noise, ramp,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Dattorro",
    "rsdatt",
    &[
        Parameter::new("Freq", 0.5),
        Parameter::new("Reso", 0.5),
        Parameter::new("Output", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    channels: [Section; 2],
    previous: Option<Tuning>,
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let target = Tuning::new(params.map(f64::from), math::scale(rate), 1.225);
        let previous = self.previous.replace(target).unwrap_or(target);
        for (l, r, ramp) in ramp::frames(left, right) {
            let input = self.noise.input(*l, *r);
            let tuning = previous.interpolate(target, ramp);
            let output = std::array::from_fn(|ch| self.channels[ch].process(input[ch], tuning));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alternating_resonance_at_full_frequency_keeps_the_filter_bounded() {
        for rate in [44100.0, 192000.0] {
            let mut state = State::default();
            for block in 0..5200 {
                let (resonance, x) = if block % 2 == 0 {
                    (1.0, 0.125)
                } else {
                    (0.0, -0.25)
                };
                let mut l = [x];
                let mut r = [x * -0.75];
                state.render(
                    Precision::Double,
                    rate,
                    &[1.0, resonance, 1.0],
                    &mut l,
                    &mut r,
                );
                assert!(
                    l[0].abs() < 4096.0 && r[0].abs() < 4096.0,
                    "{rate} Hz, block {block} gave {l:?} {r:?}"
                );
            }
        }
    }
}
