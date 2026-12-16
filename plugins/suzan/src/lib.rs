//! Suzan · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    filters::svf::{Section, Tuning},
    math, noise, ramp,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

#[derive(Debug, Default)]
struct Channel {
    first: Section,
    second: Section,
    third: Section,
}

impl Channel {
    fn process(&mut self, input: f64, tuning: Tuning) -> f64 {
        let first = self.first.step(input, tuning) - (self.third.band() * 0.5).sin();
        let second = self.second.step(first, tuning) - (self.first.band() * 0.5).sin();
        // The second band's current value feeds both the third low
        // integrator and the final sine. The third band returns next sample.
        let band = self.second.band();
        let low = self.third.step_with_band(second, tuning, band);
        (low + band.sin()) * tuning.output
    }
}

#[derive(Debug, Default)]
struct State {
    channels: [Channel; 2],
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
        let target = Tuning::new(params.map(f64::from), math::scale(rate), 1.22);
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
