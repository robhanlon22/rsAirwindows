//! Console8SubIn · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Console8SubIn", "rsc8si", &[]);

#[derive(Debug, Default)]
struct State {
    iir_al: f64,
    iir_bl: f64,
    iir_ar: f64,
    iir_br: f64,
    hsr: bool,
    fix: crate::biquad::Stereo,
    soft_l: [f64; 11],
    soft_r: [f64; 11],
    cycle_end: i32,
    noise: crate::noise::Stereo,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let iir_amount_a: f64 = 12.66 / sample_rate;
        if f64::abs(self.iir_al) < 1.18e-37 {
            self.iir_al = 0.0;
        }
        if f64::abs(self.iir_bl) < 1.18e-37 {
            self.iir_bl = 0.0;
        }
        if f64::abs(self.iir_ar) < 1.18e-37 {
            self.iir_ar = 0.0;
        }
        if f64::abs(self.iir_br) < 1.18e-37 {
            self.iir_br = 0.0;
        }
        self.hsr = sample_rate > 49000.0;
        self.fix.freq = 24000.0 / sample_rate;
        self.fix.reso = 0.59435114;
        self.fix.tune_lowpass();
        let overallscale = crate::math::scale(sample_rate);
        self.cycle_end = f64::floor(overallscale) as i32;
        if self.cycle_end < 1 {
            self.cycle_end = 1;
        }
        if self.cycle_end == 3 {
            self.cycle_end = 4;
        }
        if self.cycle_end > 4 {
            self.cycle_end = 4;
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            self.iir_al = self.iir_al * (1.0 - iir_amount_a) + input_sample_l * iir_amount_a;
            let iir_amount_bl = f64::abs(self.iir_al) + 1e-05;
            self.iir_bl = self.iir_bl * (1.0 - iir_amount_bl) + self.iir_al * iir_amount_bl;
            input_sample_l -= self.iir_bl;
            self.iir_ar = self.iir_ar * (1.0 - iir_amount_a) + input_sample_r * iir_amount_a;
            let iir_amount_br = f64::abs(self.iir_ar) + 1e-05;
            self.iir_br = self.iir_br * (1.0 - iir_amount_br) + self.iir_ar * iir_amount_br;
            input_sample_r -= self.iir_br;
            if self.cycle_end == 4 {
                self.soft_l[8] = self.soft_l[7];
                self.soft_l[7] = self.soft_l[6];
                self.soft_l[6] = self.soft_l[5];
                self.soft_l[5] = self.soft_l[4];
                self.soft_l[4] = self.soft_l[3];
                self.soft_l[3] = self.soft_l[2];
                self.soft_l[2] = self.soft_l[1];
                self.soft_l[1] = self.soft_l[0];
                self.soft_l[0] = input_sample_l;
                self.soft_r[8] = self.soft_r[7];
                self.soft_r[7] = self.soft_r[6];
                self.soft_r[6] = self.soft_r[5];
                self.soft_r[5] = self.soft_r[4];
                self.soft_r[4] = self.soft_r[3];
                self.soft_r[3] = self.soft_r[2];
                self.soft_r[2] = self.soft_r[1];
                self.soft_r[1] = self.soft_r[0];
                self.soft_r[0] = input_sample_r;
            }
            if self.cycle_end == 2 {
                self.soft_l[8] = self.soft_l[6];
                self.soft_l[6] = self.soft_l[4];
                self.soft_l[4] = self.soft_l[2];
                self.soft_l[2] = self.soft_l[0];
                self.soft_l[0] = input_sample_l;
                self.soft_r[8] = self.soft_r[6];
                self.soft_r[6] = self.soft_r[4];
                self.soft_r[4] = self.soft_r[2];
                self.soft_r[2] = self.soft_r[0];
                self.soft_r[0] = input_sample_r;
            }
            if self.cycle_end == 1 {
                self.soft_l[8] = self.soft_l[4];
                self.soft_l[4] = self.soft_l[0];
                self.soft_l[0] = input_sample_l;
                self.soft_r[8] = self.soft_r[4];
                self.soft_r[4] = self.soft_r[0];
                self.soft_r[0] = input_sample_r;
            }
            self.soft_l[9] = self.soft_l[0] - self.soft_l[4] - (self.soft_l[4] - self.soft_l[8]);
            if self.soft_l[9] > 0.73824539 {
                input_sample_l = self.soft_l[4]
                    + f64::abs(self.soft_l[4]) * f64::sin(self.soft_l[9] - 0.73824539) * 0.26175461;
            }
            if -self.soft_l[9] > 0.73824539 {
                input_sample_l = self.soft_l[4]
                    - f64::abs(self.soft_l[4])
                        * f64::sin(-self.soft_l[9] - 0.73824539)
                        * 0.26175461;
            }
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            self.soft_r[9] = self.soft_r[0] - self.soft_r[4] - (self.soft_r[4] - self.soft_r[8]);
            if self.soft_r[9] > 0.73824539 {
                input_sample_r = self.soft_r[4]
                    + f64::abs(self.soft_r[4]) * f64::sin(self.soft_r[9] - 0.73824539) * 0.26175461;
            }
            if -self.soft_r[9] > 0.73824539 {
                input_sample_r = self.soft_r[4]
                    - f64::abs(self.soft_r[4])
                        * f64::sin(-self.soft_r[9] - 0.73824539)
                        * 0.26175461;
            }
            input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
            if self.hsr {
                let mut out_sample: f64 = self.fix.left(input_sample_l);
                input_sample_l = out_sample;
                out_sample = self.fix.right(input_sample_r);
                input_sample_r = out_sample;
            }
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_l = f64::asin(input_sample_l);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_r = f64::asin(input_sample_r);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
