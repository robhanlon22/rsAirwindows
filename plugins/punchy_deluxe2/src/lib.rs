//! PunchyDeluxe2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, console::purest, guitar, math, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<airwindows_dsp::resample::Lookahead<State, 10, ()>, 10>,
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

impl Kernel<10> for State {
    fn reset(&mut self) {
        self.eq.clear();
        self.channels = Default::default();
        self.noise = Default::default();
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
            guitar::Deluxe::tilted(params, f64::from(params[0]) + 0.5);
        self.eq.cascade::<true, true, _>(
            &self.noise,
            left,
            right,
            STAGES,
            (&gains, frequency, tuning),
            |stage, mut frame| {
                for (ch, x) in frame.iter_mut().enumerate() {
                    let driven = *x * drive;
                    *x = self.channels[ch].stages[stage].apply(driven, purest::channel(driven));
                }
                frame
            },
        );
        for (l, r) in left.iter_mut().zip(right) {
            let frame = [*l, *r];
            let output = std::array::from_fn(|ch| self.channels[ch].finish(frame[ch], pad));
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}
