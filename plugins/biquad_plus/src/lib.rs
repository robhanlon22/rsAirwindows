//! BiquadPlus · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise, ramp};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

use airwindows_dsp::filters::{classic, sections::RampedSection};

#[derive(Debug, Default)]
struct State {
    block_tail: usize,
    filter: RampedSection,
    noise: noise::Stereo,
}

impl Kernel<4> for State {
    fn set_block_tail(&mut self, frames: usize) {
        self.block_tail = frames;
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let span = ramp::Span::take(&mut self.block_tail, left.len());
        let [mode, freq, q, mix] = *params;
        let mode = classic::Mode::from_control(mode);
        let frequency = (f64::from(freq * freq * freq) * 20000.0 / rate).max(0.0001);
        let resonance = f64::from(q * q * q) * 29.99 + 0.01;
        let wet = f64::from(mix) * 2.0 - 1.0;
        let target = mode.tune(frequency, resonance);
        self.filter.retune(target);
        for (l, r, step) in span.frames(left, right) {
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
