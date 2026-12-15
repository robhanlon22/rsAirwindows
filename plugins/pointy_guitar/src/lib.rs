//! PointyGuitar · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::guitar;
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PointyGuitar",
    "rspgtr",
    &[
        Parameter::new("Drive", 0.6),
        Parameter::new("Presnce", 0.5),
        Parameter::new("High", 0.8),
        Parameter::new("Mid", 0.6),
        Parameter::new("Low", 0.4),
        Parameter::new("Sub", 0.5),
        Parameter::new("HSpeakr", 0.7),
        Parameter::new("LSpeakr", 0.4),
        Parameter::new("Gate", 0.0),
        Parameter::new("Output", 0.7),
    ],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    eq: guitar::Stack<9>,
    speaker: [guitar::Speaker; 2],
    gate: [guitar::Gate; 2],
}

// The cubic correction saturates at one. Limit the input so
// compounded stage gain cannot grow past the knee.
fn saturate(sample: f64) -> f64 {
    let x = sample.clamp(-2.0, 2.0);
    x - (x * (x.abs() * 0.654) * (x.abs() * 0.654)).clamp(-1.0, 1.0)
}

impl Kernel<10> for State {
    fn reset(&mut self) {
        self.eq.clear();
        self.noise = Default::default();
        self.speaker = Default::default();
        self.gate = Default::default();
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
        self.eq.prepare(poles, left.len(), |_| {});
        for (l, r) in left.iter_mut().zip(right) {
            let mut frame = self.noise.input(*l, *r);
            for (gate, x) in self.gate.iter_mut().zip(frame) {
                gate.track(x, threshold);
            }
            for stage in 0..poles {
                frame = self.eq.equalize(stage, frame, &gains, frequency, tuning);
                frame = frame.map(|x| saturate(x * drive));
            }
            let output = std::array::from_fn(|ch| {
                let sample = self.gate[ch].apply(frame[ch]);
                self.speaker[ch].process(sample, low, high) * trim
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
