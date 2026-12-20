//! AngleFilter · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    filters::angle::{Pole, Tuning},
    math, noise, ramp,
    stages::StereoDepth,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    block_tail: usize,
    selection: airwindows_dsp::stages::Selection<32>,
    depth: StereoDepth<32>,
    controls: ramp::Targets<3>,
    poles: [[Pole; 2]; 32],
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
        let [frequency, hardness, resonance, poles] = params.map(f64::from);
        let cutoff = frequency.powf(3.);
        let controls = self
            .controls
            .update_in(span, [cutoff, hardness, (cutoff + resonance).min(1.0)]);
        let count = (poles * 32.0).ceil() as usize;
        self.depth
            .active(&mut self.poles, count, [left, right], Pole::attenuate);
        for (l, r, step) in span.frames(left, right) {
            let input = self.noise.input(*l, *r);
            let [base, hardness, resonance] = controls.at(step);
            // Keep modulation within the range of a full-scale input.
            // Larger values can make the position and angle reinforce one another.
            let limit = (base + 0.5).max(1.0);
            let result = self.selection.process_mapped(
                count,
                rate,
                input,
                |i, mut frame| {
                    for (pole, sample) in self.poles[i].iter_mut().zip(&mut frame) {
                        let frequency = (base + sample.abs() * (hardness - 0.5)).clamp(0., limit);
                        let feedback = frequency * (1. - resonance) + resonance;
                        // Hardness can close a pole for just part of a waveform.
                        // Damp the stored state only if the cutoff control also closes.
                        if base < math::NEAR_DC {
                            pole.release_near_dc(base.max(frequency));
                        }
                        *sample = Tuning::new(frequency, feedback, rate).apply(pole, *sample);
                    }
                    frame
                },
                |_, tap| tap.map(f64::sin),
            );
            [*l, *r] = self.noise.output(result, precision);
        }
    }
}
