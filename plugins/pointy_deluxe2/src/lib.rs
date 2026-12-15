//! PointyDeluxe2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};
use airwindows_dsp::{console::purest, guitar};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PointyDeluxe2",
    "rspox2",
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
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    eq: guitar::Stack<14>,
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
        let mut gains = [1.0; 15];
        gains[1] = f64::from(params[0]) * 2.0;
        let step = (f64::from(params[9]) + 0.5 - gains[1]) * 0.1;
        for j in 1..15 {
            gains[j] = (gains[1] + step * j as f64).max(0.0);
        }
        let mut drive = gains[1];
        for (gain, &control) in gains[2..10].iter_mut().zip(&params[1..9]) {
            *gain *= f64::from(control) + 0.5;
            drive = drive.max(*gain);
        }
        let pad = if drive > 1.0 {
            (1.0 / drive).sqrt()
        } else {
            1.0
        };
        let poles = 14;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = std::array::from_fn(|i| {
                let mut sample = input[i];
                for stage in 0..poles {
                    let driven = sample * drive;
                    let x = driven.clamp(-1.0, 1.0);
                    sample = self.stages[i][stage].apply(driven, x - x * (x * 0.654) * (x * 0.654));
                    sample = self
                        .eq
                        .equalize(i, stage, sample, &gains, frequency, tuning);
                }
                sample *= pad;
                let shaped = self.finish[i].apply(sample, purest::channel(sample));
                shaped * pad
            });
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}
