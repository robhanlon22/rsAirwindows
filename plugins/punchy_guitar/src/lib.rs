//! PunchyGuitar · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, console::purest, guitar, math, noise};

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

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    eq: guitar::Stack<9>,
    speaker: [guitar::Speaker; 2],
    gate: [guitar::Gate; 2],
    stages: [[purest::Compensation; 16]; 2],
}

impl Kernel<10> for State {
    fn reset(&mut self) {
        self.eq.clear();
        self.noise = Default::default();
        self.speaker = Default::default();
        self.gate = Default::default();
        self.stages = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = math::scale(rate);
        let gains = guitar::voicing(params);
        let high = f64::from(params[6]).powf(scale);
        let low = f64::from(params[7]).powf(scale + 3.0);
        let trim = f64::from(params[9]);
        let drive = f64::from(params[0]) + 0.618033988749894;
        let poles = (drive * 10.0) as usize;
        let threshold = f64::from(params[8]).powf(3.0) / 3.0 + 0.00018;
        let frequency = 0.9 / scale;
        let tuning = 0.618033988749894;
        self.eq.prepare(poles, left.len(), |stage| {
            for channel in &mut self.stages {
                channel[stage] = Default::default();
            }
        });
        for (l, r) in left.iter_mut().zip(right) {
            let mut frame = self.noise.input(*l, *r);
            for (gate, x) in self.gate.iter_mut().zip(frame) {
                gate.track(x, threshold);
            }
            for stage in 0..poles {
                frame = self.eq.equalize(stage, frame, &gains, frequency, tuning);
                for (ch, x) in frame.iter_mut().enumerate() {
                    let driven = *x * drive;
                    *x = self.stages[ch][stage].apply(driven, purest::channel(driven));
                }
            }
            let output = std::array::from_fn(|ch| {
                let sample = self.gate[ch].apply(frame[ch]);
                self.speaker[ch].process(sample, low, high) * trim
            });
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}
