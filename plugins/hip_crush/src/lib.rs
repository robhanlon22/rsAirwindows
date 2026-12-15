//! HipCrush · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "HipCrush",
    "rshpch",
    &[
        Parameter::new("Hi Freq", 0.5).unit("High"),
        Parameter::new("High", 0.0),
        Parameter::new("HiCrush", 0.5),
        Parameter::new("MidFreq", 0.5).unit("Mid"),
        Parameter::new("Mid", 0.0),
        Parameter::new("MdCrush", 0.5),
        Parameter::new("Lo Freq", 0.5).unit("Low"),
        Parameter::new("Low", 0.0),
        Parameter::new("LoCrush", 0.5),
        Parameter::new("Dry/Wet", 1.0).unit("Wet"),
    ],
);

use airwindows_dsp::{
    biquad::TransposedState,
    filters::{Bandpass, Coefficients},
};

#[derive(Default)]
struct History {
    pre: TransposedState,
    post: TransposedState,
}

struct Band {
    pre: Coefficients,
    post: Coefficients,
    level: f64,
    steps: Option<(f64, f64)>,
}
impl Band {
    fn new([freq, level, bit]: [f32; 3], range: f64, base: f64, minimum: f64, rate: f64) -> Self {
        let frequency = ((f64::from(freq).powf(3.0) * range + base) / rate).max(minimum);
        let resonance = (f64::from(level) + 0.6180339887498949).powf(2.0);
        let amount = f64::from(bit) * 2.0 - 1.0;
        let steps = if amount == 0.0 {
            None
        } else {
            let factor = 2.0_f64.powf(((1.0 - amount.abs()) * 16.0).clamp(0.5, 16.0));
            Some((factor, if amount < 0.0 { 0.5 / factor } else { 0.0 }))
        };
        Self {
            pre: Coefficients::tune::<Bandpass>(frequency, resonance * 0.6180339887498949),
            post: Coefficients::tune::<Bandpass>(frequency, resonance * 1.618033988749895),
            level: (1.0 - (1.0 - f64::from(level)).powf(2.0)) * 1.618033988749895,
            steps,
        }
    }
    fn crush(&self, input: f64, history: &mut History) -> f64 {
        let mut sample = history.pre.bandpass(input * self.level.abs(), self.pre);
        history.pre.bound::<64>();
        if let Some((scale, offset)) = self.steps {
            sample = (sample * scale + offset).floor() / scale;
        }
        let output = history.post.bandpass(sample, self.post);
        history.post.bound::<64>();
        output * self.level
    }
}
#[derive(Default)]
struct State {
    history: [[History; 3]; 2],
    noise: noise::Stereo,
}
impl Kernel<10> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[hf, hi, hc, mf, mid, mc, lf, lo, lc, wet] = params;
        let wet = f64::from(wet);
        let high = Band::new([hf, hi, hc], 16000.0, 1000.0, 0.0001, sample_rate);
        let middle = Band::new([mf, mid, mc], 7000.0, 300.0, 0.0001, sample_rate);
        let low = Band::new([lf, lo, lc], 3000.0, 20.0, 1e-5, sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| {
                let [a, b, c] = &mut self.history[i];
                let x = dry[i];
                let processed = high.crush(x, a) + middle.crush(x, b) + low.crush(x, c);
                x * (1.0 - wet) + processed * wet
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
