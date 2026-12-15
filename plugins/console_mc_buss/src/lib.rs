//! ConsoleMCBuss · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision, console::curve, math, noise, ramp, slew,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("ConsoleMCBuss", "rscmcb", &[Parameter::new("Master", 1.0)]);

#[derive(Debug, Default)]
struct SubFilter([[f64; 2]; 4]);

impl SubFilter {
    fn remove(&mut self, input: [f64; 2], trim: f64) -> [f64; 2] {
        let mut bass = input.map(|x| x * trim);
        for [left, right] in &mut self.0 {
            bass[0] = math::bass_stage(left, bass[0]);
            bass[1] = math::bass_stage(right, bass[1]);
        }
        std::array::from_fn(|i| input[i] - bass[i].clamp(-0.25, 0.25) * 16.0)
    }
}

#[derive(Debug, Default)]
struct Limiter([f64; 2]);

impl Limiter {
    fn process(&mut self, input: [f64; 2], threshold: f64) -> [f64; 2] {
        // Measure against the full previous output before clamping the
        // reference used for this sample's cosine limit.
        self.0 = std::array::from_fn(|i| {
            let change = input[i] - self.0[i];
            let reference = self.0[i].clamp(-1.0, 1.0);
            slew::limit(input[i], reference, change, threshold * reference.cos())
        });
        self.0
    }
}

#[derive(Debug)]
struct State {
    sub: SubFilter,
    limiter: Limiter,
    master: f64,
    noise: noise::Stereo,
}
impl Default for State {
    fn default() -> Self {
        Self {
            sub: Default::default(),
            limiter: Default::default(),
            master: 1.0,
            noise: Default::default(),
        }
    }
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = math::scale(sample_rate);
        let previous = std::mem::replace(&mut self.master, f64::from(params[0].sqrt()));
        let threshold = 0.5171104 / scale;
        let sub_trim = 0.001 / scale;
        for (l, r, ramp) in ramp::frames(left, right) {
            let input = self.noise.input(*l, *r);
            let gain = ramp.between(previous, self.master);
            let body = self.sub.remove(input, sub_trim);
            let decoded = body.map(|sample| curve::seven_buss(sample * gain) * gain);
            let output = self.limiter.process(decoded, threshold).map(|x| x * gain);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
