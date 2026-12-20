//! BiquadPlus · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise, ramp, resample};

airwindows_dsp::plugin!(
    stereo,
    ramp::Continuous<resample::RampedSplit<State, 4>, 4, 0b1110>,
    metadata::METADATA
);

use airwindows_dsp::filters::{classic, sections::RampedSection};

#[derive(Debug, Default)]
struct State {
    mode: Option<classic::Mode>,
    transition: ramp::Control,
    filter: RampedSection,
    noise: noise::Stereo,
}

// Mapping Q at the corner alone changes the rest of the skirt when
// the host Nyquist moves. Keep the complete response on its original
// grid and extend the dry path and the two open responses beyond it.
impl resample::Balance<4> for State {
    fn gains(p: &[f32; 4]) -> [f64; 2] {
        let wet = f64::from(p[3]) * 2. - 1.;
        let through = matches!(
            classic::Mode::from_control(p[0]),
            classic::Mode::Highpass | classic::Mode::Notch
        );
        [if through { wet } else { 0. }, 1. - wet.abs()]
    }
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
        let mode = classic::Mode::from_control(mode);
        // The original 0.0001 cycles/sample minimum means 4.41 Hz.
        let frequency = (f64::from(freq * freq * freq) * 20000.0).max(4.41) / rate;
        let resonance = f64::from(q * q * q) * 29.99 + 0.01;
        let wet = f64::from(mix) * 2.0 - 1.0;
        let target = mode.tune(frequency, resonance);
        // Changing the response also changes the direct path. Restart
        // from the actual coefficients, including on a mid-fade reversal.
        // The triangle of stable biquad denominators is convex.
        let restart = if self.mode.replace(mode).is_some_and(|old| old != mode) {
            let previous = self.transition.current().unwrap_or_default();
            self.transition.follow(1., 0);
            Some(ramp::Ramp::from_remaining(previous))
        } else {
            None
        };
        self.filter.retarget(target, restart);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let phase = ramp::Ramp::from_remaining(self.transition.at_rate(0., rate));
            let filtered = self.filter.filter(dry, phase);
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
