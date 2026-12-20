//! BiquadNonLin · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    filters::{Bandpass, Coefficients, Lowpass, sections::RampedSection},
    noise, ramp,
};

airwindows_dsp::plugin!(
    stereo,
    ramp::Continuous<airwindows_dsp::resample::Calibrated<State, 5>, 5, 0b11110>,
    metadata::METADATA
);

impl airwindows_dsp::resample::Direct<5> for State {
    fn direct(input: [f64; 2], p: &[f32; 5]) -> [f64; 2] {
        let dry = 1. - (f64::from(p[4]) * 2. - 1.).max(0.);
        input.map(|x| x * dry)
    }
}

#[derive(Debug, Default)]
struct State {
    block_tail: usize,
    noise: noise::Stereo,
    filter: RampedSection,
}

impl Kernel<5> for State {
    fn set_block_tail(&mut self, frames: usize) {
        self.block_tail = frames;
    }

    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let span = ramp::Span::take(&mut self.block_tail, left.len());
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
        self.filter.retune(target);

        for (l, r, ramp) in span.frames(left, right) {
            let input = self.noise.input(*l, *r);
            let filtered = self.filter.filter_with(input, ramp, |x, taps| {
                // Both outside taps follow the ramp when changing mode.
                let scale = (1.0 + x * drive).abs();
                for i in [0, 2] {
                    taps[i] = (taps[i] * scale).clamp(-1.0, 1.0);
                }
            });
            self.filter.bound::<16>();
            let output = std::array::from_fn(|ch| {
                let dry = if wet > 0.0 {
                    input[ch] * (1.0 - wet)
                } else {
                    input[ch]
                };
                filtered[ch] * wet + dry
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
