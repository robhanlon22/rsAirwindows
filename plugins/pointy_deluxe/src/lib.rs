//! PointyDeluxe · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, clip, guitar, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PointyDeluxe",
    "rspdlx",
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
)
.with_latency(1);

#[derive(Debug, Default)]
struct State {
    eq: guitar::Stack<12, 16>,
    clip: [clip::ClipOnly2; 2],
    noise: noise::Stereo,
}

// PointyDeluxe limits the cubic term itself before subtraction.
fn saturate(sample: f64) -> f64 {
    let curvature = sample.abs() * 0.654;
    sample - (sample * curvature * curvature).clamp(-1.0, 1.0)
}

impl Kernel<10> for State {
    fn reset(&mut self) {
        self.eq.clear();
        self.clip = Default::default();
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
        let guitar::Deluxe { gains, drive, pad } = guitar::Deluxe::from_bands(params);
        let poles = (drive * 11.0) as usize;
        let frequency = 0.92 / scale + scale * 0.01;
        let tuning = 0.618 + scale * 0.0055;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = std::array::from_fn(|ch| {
                let mut sample = input[ch];
                for stage in 0..poles {
                    let voiced = self
                        .eq
                        .equalize(ch, stage, sample, &gains, frequency, tuning);
                    sample = saturate(voiced * drive);
                }
                self.clip[ch].process(sample * pad)
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
