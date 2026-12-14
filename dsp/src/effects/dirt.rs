//! Dirt · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Dirt",
    "rsdirt",
    &[
        Parameter::new("Gain", 0.1),
        Parameter::new("Lowpass", 1.0),
        Parameter::new("Highpass", 0.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    fix_a: crate::biquad::Stereo,
    fix_b: crate::biquad::Stereo,
    fix_c: crate::biquad::Stereo,
    fix_d: crate::biquad::Stereo,
    fix_e: crate::biquad::Stereo,
    fix_f: crate::biquad::Stereo,
    fix_g: crate::biquad::Stereo,
    iir_sample_l: f64,
    iir_sample_r: f64,
    noise: crate::noise::Stereo,
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_gain, control_lowpass, control_highpass, control_output, control_dry_wet] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let in_trim: f64 = (1.0 - f64::powf(1.0 - f64::from(control_gain), 2.0)) * 1.0 + 1.0;
        let mut cutoff = f64::from(control_lowpass) * 25000.0 / sample_rate;
        cutoff = cutoff.clamp(0.001, 0.49);
        let mut iir_amount = f64::powf(f64::from(control_highpass), 3.0) * 0.5;
        if iir_amount < 1e-08 {
            iir_amount = 1e-08;
        }
        iir_amount /= overallscale;
        let out_pad = f64::from(control_output);
        let wet = f64::from(control_dry_wet);
        self.fix_g.freq = {
            self.fix_f.freq = {
                self.fix_e.freq = {
                    self.fix_d.freq = {
                        self.fix_c.freq = {
                            self.fix_a.freq = cutoff;
                            self.fix_b.freq = self.fix_a.freq;
                            self.fix_b.freq
                        };
                        self.fix_c.freq
                    };
                    self.fix_d.freq
                };
                self.fix_e.freq
            };
            self.fix_f.freq
        };
        self.fix_a.reso = 4.46570214;
        self.fix_b.reso = 1.51387132;
        self.fix_c.reso = 0.93979296;
        self.fix_d.reso = 0.70710678;
        self.fix_e.reso = 0.59051105;
        self.fix_f.reso = 0.52972649;
        self.fix_g.reso = 0.50316379;
        self.fix_a.tune_lowpass();
        self.fix_b.tune_lowpass();
        self.fix_c.tune_lowpass();
        self.fix_d.tune_lowpass();
        self.fix_e.tune_lowpass();
        self.fix_f.tune_lowpass();
        self.fix_g.tune_lowpass();
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let mut input_sample_l: f64 = *left_sample;
            let mut input_sample_r: f64 = *right_sample;
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l = crate::noise::denormal(input_sample_l, self.noise.left);
            input_sample_r = crate::noise::denormal(input_sample_r, self.noise.right);
            if f64::abs(self.iir_sample_l) < 1.18e-33 {
                self.iir_sample_l = 0.0;
            }
            self.iir_sample_l =
                self.iir_sample_l * (1.0 - iir_amount) + input_sample_l * iir_amount;
            input_sample_l -= self.iir_sample_l;
            if f64::abs(self.iir_sample_r) < 1.18e-33 {
                self.iir_sample_r = 0.0;
            }
            self.iir_sample_r =
                self.iir_sample_r * (1.0 - iir_amount) + input_sample_r * iir_amount;
            input_sample_r -= self.iir_sample_r;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            let mut out_sample: f64 = self.fix_a.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_a.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l = shape(input_sample_l, in_trim);
            input_sample_r = shape(input_sample_r, in_trim);
            out_sample = self.fix_b.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_b.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l = shape(input_sample_l, in_trim);
            input_sample_r = shape(input_sample_r, in_trim);
            out_sample = self.fix_c.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_c.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l = shape(input_sample_l, in_trim);
            input_sample_r = shape(input_sample_r, in_trim);
            out_sample = self.fix_d.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_d.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l = shape(input_sample_l, in_trim);
            input_sample_r = shape(input_sample_r, in_trim);
            out_sample = self.fix_e.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_e.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l = shape(input_sample_l, in_trim);
            input_sample_r = shape(input_sample_r, in_trim);
            out_sample = self.fix_f.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_f.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l = shape(input_sample_l, in_trim);
            input_sample_r = shape(input_sample_r, in_trim);
            out_sample = self.fix_g.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_g.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l = input_sample_l * wet * out_pad + dry_sample_l * (1.0 - wet);
            input_sample_r = input_sample_r * wet * out_pad + dry_sample_r * (1.0 - wet);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
// A cutoff jump can put the resonator outside the useful part of the polynomial.
// Bound its input before amplification in the following stage.
fn shape(sample: f64, gain: f64) -> f64 {
    let x = sample.clamp(-2.0, 2.0);
    (x - x * x.abs() * 0.5) * gain
}
