//! BiquadStack · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    filters::parametric::{self, Band, Tuning},
    noise, ramp,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    block_tail: usize,
    band: Band,
    previous: Tuning,
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn set_block_tail(&mut self, frames: usize) {
        self.block_tail = frames;
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let span = ramp::Span::take(&mut self.block_tail, left.len());
        let [frequency, drive, resonance] = params.map(f64::from);
        let cutoff = (frequency.powf(4.0) * 19980.0 + 20.0) / sample_rate;
        let target = Tuning::new(cutoff, drive, resonance);
        if !self.previous.is_initialized() {
            self.previous = target;
        }
        for (l, r, ramp) in span.frames(left, right) {
            let input = self.noise.input(*l, *r);
            let settings = self.previous.interpolate(&target, ramp);
            self.band.retune(&settings);
            let band = self.band.process(input, &settings);
            self.band.bound::<16>();
            let output = parametric::mix(input, band, 1.0);
            [*l, *r] = self.noise.output(output, precision);
        }
        self.previous = span
            .partial_end()
            .map_or(target, |r| self.previous.interpolate(&target, r));
    }
}
