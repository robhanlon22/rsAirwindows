//! PunchyDeluxe · Airwindows (MIT)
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
    eq: guitar::Stack<12, 16>,
    stages: [[purest::Compensation; 16]; 2],
    finish: [purest::Compensation; 2],
}

impl Kernel<10> for State {
    fn reset(&mut self) {
        self.eq.clear();
        self.noise = Default::default();
        self.stages = Default::default();
        self.finish = Default::default();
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
        let frequency = 0.92 / scale + scale * 0.01;
        let tuning = 0.618 + scale * 0.0055;
        let guitar::Deluxe { gains, drive, pad } = guitar::Deluxe::from_bands(params);
        let poles = (drive * 11.0) as usize;
        self.eq.prepare(poles, left.len(), |stage| {
            for channel in &mut self.stages {
                channel[stage] = Default::default();
            }
        });
        for (l, r) in left.iter_mut().zip(right) {
            let mut frame = self.noise.high_gain_input(*l, *r);
            for stage in 0..poles {
                frame = self.eq.equalize(stage, frame, &gains, frequency, tuning);
                for (ch, x) in frame.iter_mut().enumerate() {
                    let driven = *x * drive;
                    *x = self.stages[ch][stage].apply(driven, purest::channel(driven));
                }
            }
            let output = std::array::from_fn(|ch| {
                let x = frame[ch] * pad;
                self.finish[ch].apply(x, purest::channel(x))
            });
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}
