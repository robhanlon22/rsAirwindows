//! PointyDeluxe2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Precision, console::purest, guitar, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Retraced<guitar::Voiced<guitar::Fixed<State>>, 10>,
    metadata::METADATA
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    eq: guitar::Stack<14, 14>,
    stages: [[purest::Compensation; 14]; 2],
    finish: [purest::Compensation; 2],
}

impl guitar::FixedDepth for State {
    fn reset(&mut self) {
        self.eq.clear();
        self.noise = Default::default();
        self.stages = Default::default();
        self.finish = Default::default();
    }

    type Settings = guitar::Deluxe<15>;
    fn tune(_scale: f64, params: &[f32; 10]) -> Self::Settings {
        guitar::Deluxe::tilted(params, f64::from(params[0]) * 2.0)
    }
    fn run(
        &mut self,
        precision: Precision,
        scale: f64,
        targets: [&Self::Settings; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let frequency = 0.92 / scale + scale * 0.01;
        let tuning = 0.618 + scale * 0.0055;
        self.eq.paired::<true, true, _>(
            &self.noise,
            left,
            right,
            14,
            ([&targets[0].gains, &targets[1].gains], frequency, tuning),
            |stage, lane, mut frame| {
                let drive = targets[lane].drive;
                for (ch, x) in frame.iter_mut().enumerate() {
                    let driven = *x * drive;
                    let limited = driven.clamp(-1.0, 1.0);
                    let shaped = limited - limited * (limited * 0.654) * (limited * 0.654);
                    *x = self.stages[ch][stage].apply(driven, shaped);
                }
                frame
            },
        );
        for (lane, (l, r)) in left.iter_mut().zip(right).enumerate() {
            let pad = targets[lane & 1].pad;
            let frame = [*l, *r];
            let output = std::array::from_fn(|ch| {
                let x = frame[ch] * pad;
                self.finish[ch].apply(x, purest::channel(x)) * pad
            });
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}
