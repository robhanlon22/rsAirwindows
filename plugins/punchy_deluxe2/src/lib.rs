//! PunchyDeluxe2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Precision, clip, console::purest, guitar, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Lookahead<guitar::Fixed<State>, 10, ()>,
        10,
    >,
    metadata::METADATA
);

const STAGES: usize = 9;
#[derive(Debug, Default)]
struct Channel {
    stages: [clip::Compensation; STAGES],
    clip: clip::ClipOnly2,
    finish: clip::Compensation,
}

impl Channel {
    fn finish(&mut self, input: f64, pad: f64) -> f64 {
        let dry = input * pad;
        let clipped = self.clip.process(dry);
        self.finish.apply(dry, clipped) * pad
    }
}

#[derive(Debug, Default)]
struct State {
    eq: guitar::Stack<14, STAGES>,
    channels: [Channel; 2],
    noise: noise::Stereo,
}

impl guitar::FixedDepth for State {
    fn reset(&mut self) {
        self.eq.clear();
        self.channels = Default::default();
        self.noise = Default::default();
    }

    type Settings = guitar::Deluxe<15>;
    fn tune(_scale: f64, params: &[f32; 10]) -> Self::Settings {
        guitar::Deluxe::tilted(params, f64::from(params[0]) + 0.5)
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
            STAGES,
            ([&targets[0].gains, &targets[1].gains], frequency, tuning),
            |stage, lane, mut frame| {
                let drive = targets[lane].drive;
                for (ch, x) in frame.iter_mut().enumerate() {
                    let driven = *x * drive;
                    *x = self.channels[ch].stages[stage].apply(driven, purest::channel(driven));
                }
                frame
            },
        );
        for (lane, (l, r)) in left.iter_mut().zip(right).enumerate() {
            let pad = targets[lane & 1].pad;
            let frame = [*l, *r];
            let output = std::array::from_fn(|ch| self.channels[ch].finish(frame[ch], pad));
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}
