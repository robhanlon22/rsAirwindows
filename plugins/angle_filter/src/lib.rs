//! AngleFilter · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    filters::angle::{Pole, Tuning},
    math, noise,
    stages::StereoDepth,
};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Switched<State, 4, 3, 44100>,
        4,
        0b0111,
    >,
    metadata::METADATA
);

#[derive(Debug, Default)]
struct State {
    selection: airwindows_dsp::stages::Selection<32>,
    depth: StereoDepth<32>,
    poles: [[Pole; 2]; 32],
    noise: noise::Stereo,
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
        let [frequency, hardness, resonance, poles] = params.map(f64::from);
        let cutoff = frequency.powf(3.);
        let base = cutoff;
        let resonance = (cutoff + resonance).min(1.);
        let count = (poles * 32.0).ceil() as usize;
        self.depth
            .active(&mut self.poles, count, [left, right], Pole::attenuate);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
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
