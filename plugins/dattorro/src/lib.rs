//! Dattorro · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise, ramp};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Dattorro",
    "rsdatt",
    &[
        Parameter::new("Freq", 0.5),
        Parameter::new("Reso", 0.5),
        Parameter::new("Output", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    low_l: f64,
    low_r: f64,
    band_l: f64,
    band_r: f64,
    freq_a: f64,
    freq_b: f64,
    reso_a: f64,
    reso_b: f64,
    out_a: f64,
    out_b: f64,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            low_l: 0.0,
            low_r: 0.0,
            band_l: 0.0,
            band_r: 0.0,
            freq_a: 0.5,
            freq_b: 0.5,
            reso_a: 0.5,
            reso_b: 0.5,
            out_a: 1.0,
            out_b: 1.0,
            noise: noise::Stereo::default(),
        }
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_freq, control_reso, control_output] = params;
        let overallscale = math::scale(sample_rate);
        self.freq_a = self.freq_b;
        self.reso_a = self.reso_b;
        self.out_a = self.out_b;
        self.freq_b = f64::powf(f64::from(control_freq), overallscale + 1.0) * 1.225;
        self.reso_b = f64::powf(1.0 - f64::from(control_reso), 2.0);
        if self.reso_b < 0.001 {
            self.reso_b = 0.001;
        }
        self.out_b = f64::from(control_output) / f64::sqrt(self.reso_b);
        for (left_sample, right_sample, ramp) in ramp::frames(left, right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let freq: f64 = ramp.between(self.freq_a, self.freq_b);
            let reso: f64 = ramp.between(self.reso_a, self.reso_b);
            let out: f64 = ramp.between(self.out_a, self.out_b);
            self.low_l += freq * self.band_l;
            self.band_l += freq * (reso * input_sample_l - self.low_l - reso * self.band_l);
            input_sample_l = (self.low_l - f64::sin(self.band_l * 0.5)) * out;
            self.low_r += freq * self.band_r;
            self.band_r += freq * (reso * input_sample_r - self.low_r - reso * self.band_r);
            input_sample_r = (self.low_r - f64::sin(self.band_r * 0.5)) * out;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
