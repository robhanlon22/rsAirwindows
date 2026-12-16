//! PointyDeluxe2 · Airwindows (MIT)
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
    eq: guitar::Stack<14, 14>,
    stages: [[purest::Compensation; 14]; 2],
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
        let guitar::Deluxe { gains, drive, pad } =
            guitar::Deluxe::tilted(params, f64::from(params[0]) * 2.0);
        let poles = 14;
        for (l, r) in left.iter_mut().zip(right) {
            let mut frame = self.noise.high_gain_input(*l, *r);
            for stage in 0..poles {
                for (ch, x) in frame.iter_mut().enumerate() {
                    let driven = *x * drive;
                    let limited = driven.clamp(-1.0, 1.0);
                    let shaped = limited - limited * (limited * 0.654) * (limited * 0.654);
                    *x = self.stages[ch][stage].apply(driven, shaped);
                }
                frame = self.eq.equalize(stage, frame, &gains, frequency, tuning);
            }
            let output = std::array::from_fn(|ch| {
                let x = frame[ch] * pad;
                self.finish[ch].apply(x, purest::channel(x)) * pad
            });
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}
