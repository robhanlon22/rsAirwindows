//! PunchyDeluxe2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision, clip, console::purest, guitar, math, noise,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PunchyDeluxe2",
    "rspdx2",
    &[
        Parameter::new("Top", 0.5),
        Parameter::new("Fizz", 0.5),
        Parameter::new("Pick", 0.5),
        Parameter::new("Satan", 0.5),
        Parameter::new("Danger", 0.5),
        Parameter::new("Crtical", 0.5),
        Parameter::new("H Meat", 0.5),
        Parameter::new("L Meat", 0.5),
        Parameter::new("Swing", 0.5),
        Parameter::new("Bottom", 0.5),
    ],
)
.with_latency(1);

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
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = std::array::from_fn(|ch| {
                let channel = &mut self.channels[ch];
                let mut sample = input[ch];
                for (stage, compensation) in channel.stages.iter_mut().enumerate() {
                    let driven = sample * drive;
                    let compensated = compensation.apply(driven, purest::channel(driven));
                    sample = self
                        .eq
                        .equalize(ch, stage, compensated, &gains, frequency, tuning);
                }
                channel.finish(sample, pad)
            });
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}
