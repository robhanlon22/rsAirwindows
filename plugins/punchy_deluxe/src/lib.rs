//! PunchyDeluxe · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};
use airwindows_dsp::{console::purest, guitar};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PunchyDeluxe",
    "rspudx",
    &[
        Parameter::new("Hell", 0.5),
        Parameter::new("Fizz", 0.5),
        Parameter::new("Pick", 0.5),
        Parameter::new("Satan", 0.5),
        Parameter::new("Danger", 0.5),
        Parameter::new("Crtical", 0.5),
        Parameter::new("H Meat", 0.5),
        Parameter::new("L Meat", 0.5),
        Parameter::new("Swing", 0.5),
        Parameter::new("Rarely", 0.5),
    ],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    eq: guitar::Stack<12>,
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
        let mut gains = [1.0; 13];
        let mut drive: f64 = 1.0;
        let mut pad: f64 = 1.0;
        for (gain, &control) in gains[1..11].iter_mut().zip(params) {
            *gain = (f64::from(control) * 2.0).sqrt();
            drive = drive.max(*gain);
            pad = pad.min(*gain);
        }
        gains[0] = ((1.0 + gains[1]) * 0.5).min(gains[1]);
        let pad = pad.sqrt();
        let poles = (drive * 11.0) as usize;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = std::array::from_fn(|i| {
                let mut sample = input[i];
                for stage in 0..poles {
                    sample = self
                        .eq
                        .equalize(i, stage, sample, &gains, frequency, tuning);
                    sample *= drive;
                    sample = self.stages[i][stage].apply(sample, purest::channel(sample));
                }
                sample *= pad;
                self.finish[i].apply(sample, purest::channel(sample))
            });
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}
