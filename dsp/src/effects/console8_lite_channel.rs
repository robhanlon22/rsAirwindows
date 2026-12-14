//! Console8LiteChannel · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Console8LiteChannel",
    "rsc8cl",
    &[Parameter::new("Fader", 0.5)],
);

#[derive(Debug)]
struct State {
    iir_al: f64,
    iir_bl: f64,
    iir_ar: f64,
    iir_br: f64,
    in_trim_a: f64,
    in_trim_b: f64,
    hsr: bool,
    fix: crate::biquad::Stereo,
    fix_b: crate::biquad::Stereo,
    soft_l: [f64; 11],
    soft_r: [f64; 11],
    cycle_end: i32,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            iir_al: 0.0,
            iir_bl: 0.0,
            iir_ar: 0.0,
            iir_br: 0.0,
            in_trim_a: 0.5,
            in_trim_b: 0.5,
            hsr: false,
            fix: Default::default(),
            fix_b: Default::default(),
            soft_l: [0.0; 11],
            soft_r: [0.0; 11],
            cycle_end: 0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_fader] = params;
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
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
        self.fix.reso = 2.2469796;
        self.fix.tune_lowpass();
        self.in_trim_a = self.in_trim_b;
        self.in_trim_b = f64::from(control_fader) * 2.0;
        self.fix_b.freq = 24000.0 / sample_rate;
        self.fix_b.reso = 0.80193774;
        self.fix_b.tune_lowpass();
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
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let position: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            let in_trim: f64 = self.in_trim_a * position + self.in_trim_b * (1.0 - position);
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
            if self.soft_l[9] > 0.91416342 {
                input_sample_l = self.soft_l[4]
                    + f64::abs(self.soft_l[4]) * f64::sin(self.soft_l[9] - 0.91416342) * 0.08583658;
            }
            if -self.soft_l[9] > 0.91416342 {
                input_sample_l = self.soft_l[4]
                    - f64::abs(self.soft_l[4])
                        * f64::sin(-self.soft_l[9] - 0.91416342)
                        * 0.08583658;
            }
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            self.soft_r[9] = self.soft_r[0] - self.soft_r[4] - (self.soft_r[4] - self.soft_r[8]);
            if self.soft_r[9] > 0.91416342 {
                input_sample_r = self.soft_r[4]
                    + f64::abs(self.soft_r[4]) * f64::sin(self.soft_r[9] - 0.91416342) * 0.08583658;
            }
            if -self.soft_r[9] > 0.91416342 {
                input_sample_r = self.soft_r[4]
                    - f64::abs(self.soft_r[4])
                        * f64::sin(-self.soft_r[9] - 0.91416342)
                        * 0.08583658;
            }
            input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
            if self.hsr {
                let mut out_sample: f64 = self.fix.left(input_sample_l);
                input_sample_l = out_sample;
                out_sample = self.fix.right(input_sample_r);
                input_sample_r = out_sample;
            }
            input_sample_l *= in_trim;
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            input_sample_l = f64::sin(input_sample_l);
            input_sample_r *= in_trim;
            input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
            input_sample_r = f64::sin(input_sample_r);
            if self.hsr {
                let mut out_sample: f64 = self.fix_b.left(input_sample_l);
                input_sample_l = out_sample;
                out_sample = self.fix_b.right(input_sample_r);
                input_sample_r = out_sample;
            }
            input_sample_l *= in_trim;
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            input_sample_l = f64::sin(input_sample_l);
            input_sample_r *= in_trim;
            input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
            input_sample_r = f64::sin(input_sample_r);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
