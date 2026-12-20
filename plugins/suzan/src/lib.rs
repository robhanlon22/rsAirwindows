//! Suzan · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    filters::svf::{Section, Tuning},
    noise,
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
// The coupled stages amplify near Nyquist together. Keep the
// reversal short enough to leave the strongest resonance on fast LFOs.
type Effect = airwindows_dsp::ramp::Continuous<
    airwindows_dsp::resample::Serial<State, 3, 44100>,
    3,
    7,
    airwindows_dsp::ramp::Reversible<7, 625>,
>;

#[derive(Debug, Default)]
struct Channel {
    first: Section,
    second: Section,
    third: Section,
    previous: Option<Tuning>,
}

impl Channel {
    fn process(&mut self, input: f64, tuning: Tuning) -> f64 {
        if let Some(change) = tuning.change(&mut self.previous) {
            change.apply(&mut self.first);
            change.apply(&mut self.second);
            change.follow(&self.second, &mut self.third);
        }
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
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        _: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let tuning = Tuning::design(params.map(f64::from), 1.22);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.high_gain_input(*l, *r);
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
            let mut state = Effect::default();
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
