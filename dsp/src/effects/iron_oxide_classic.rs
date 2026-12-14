//! IronOxideClassic · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "IronOxideClassic",
    "rsfeoc",
    &[
        Parameter::new("Input Trim", 0.5)
            .linear(-18.0, 18.0)
            .unit("dB"),
        Parameter::new("Tape Speed", 0.562_341_33)
            .curve(|x| x * x * x * x * 148.5 + 1.5)
            .unit("ips"),
        Parameter::new("Output Trim", 0.5)
            .linear(-18.0, 18.0)
            .unit("dB"),
    ],
);

#[derive(Debug)]
struct State {
    iir_sample_al: f64,
    iir_sample_bl: f64,
    d_l: Box<[f64]>,
    fast_iiral: f64,
    fast_iirbl: f64,
    slow_iiral: f64,
    slow_iirbl: f64,
    iir_sample_ar: f64,
    iir_sample_br: f64,
    d_r: Box<[f64]>,
    fast_iirar: f64,
    fast_iirbr: f64,
    slow_iirar: f64,
    slow_iirbr: f64,
    gcount: i32,
    fp_flip: bool,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            iir_sample_al: 0.0,
            iir_sample_bl: 0.0,
            d_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 264),
            fast_iiral: 0.0,
            fast_iirbl: 0.0,
            slow_iiral: 0.0,
            slow_iirbl: 0.0,
            iir_sample_ar: 0.0,
            iir_sample_br: 0.0,
            d_r: crate::buffer(old.map(|s| &mut s.d_r), 0.0, 264),
            fast_iirar: 0.0,
            fast_iirbr: 0.0,
            slow_iirar: 0.0,
            slow_iirbr: 0.0,
            gcount: 0,
            fp_flip: true,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_input_trim, control_tape_speed, control_output_trim] = params;
        let overallscale = crate::math::scale(sample_rate);
        let inputgain = f64::powf(10.0, (f64::from(control_input_trim) * 36.0 - 18.0) / 20.0);
        let outputgain = f64::powf(10.0, (f64::from(control_output_trim) * 36.0 - 18.0) / 20.0);
        let mut ips: f64 = (f64::from(
            control_tape_speed * control_tape_speed * (control_tape_speed * control_tape_speed),
        ) * 148.5
            + 1.5)
            * 1.1;
        if !(1.0..=200.0).contains(&ips) {
            ips = 33.0;
        }
        let mut iir_amount: f64 = ips / 430.0;
        let mut bridgerectifier_l: f64;
        let mut bridgerectifier_r: f64;
        let mut fast_taper: f64 = ips / 15.0;
        let mut slow_taper: f64 = 2.0 / (ips * ips);
        let mut lowspeedscale: f64 = 5.0 / ips;
        let mut count: i32;
        let mut temp: f64;
        if overallscale == 0.0 {
            fast_taper += 1.0;
            slow_taper += 1.0;
        } else {
            iir_amount /= overallscale;
            lowspeedscale *= overallscale;
            fast_taper = 1.0 + fast_taper / overallscale;
            slow_taper = 1.0 + slow_taper / overallscale;
        }
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            if self.fp_flip {
                self.iir_sample_al =
                    self.iir_sample_al * (1.0 - iir_amount) + input_sample_l * iir_amount;
                self.iir_sample_ar =
                    self.iir_sample_ar * (1.0 - iir_amount) + input_sample_r * iir_amount;
                input_sample_l -= self.iir_sample_al;
                input_sample_r -= self.iir_sample_ar;
            } else {
                self.iir_sample_bl =
                    self.iir_sample_bl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                self.iir_sample_br =
                    self.iir_sample_br * (1.0 - iir_amount) + input_sample_r * iir_amount;
                input_sample_l -= self.iir_sample_bl;
                input_sample_r -= self.iir_sample_br;
            }
            if inputgain != 1.0 {
                input_sample_l *= inputgain;
                input_sample_r *= inputgain;
            }
            bridgerectifier_l = f64::abs(input_sample_l);
            if bridgerectifier_l > 1.57079633 {
                bridgerectifier_l = 1.57079633;
            }
            bridgerectifier_l = f64::sin(bridgerectifier_l);
            if input_sample_l > 0.0 {
                input_sample_l = bridgerectifier_l;
            } else {
                input_sample_l = -bridgerectifier_l;
            }
            bridgerectifier_r = f64::abs(input_sample_r);
            if bridgerectifier_r > 1.57079633 {
                bridgerectifier_r = 1.57079633;
            }
            bridgerectifier_r = f64::sin(bridgerectifier_r);
            if input_sample_r > 0.0 {
                input_sample_r = bridgerectifier_r;
            } else {
                input_sample_r = -bridgerectifier_r;
            }
            if self.gcount < 0 || self.gcount > 131 {
                self.gcount = 131;
            }
            count = self.gcount;
            self.d_l[(count + 131) as usize] = {
                self.d_l[count as usize] = input_sample_l;
                self.d_l[count as usize]
            };
            self.d_r[(count + 131) as usize] = {
                self.d_r[count as usize] = input_sample_r;
                self.d_r[count as usize]
            };
            if self.fp_flip {
                self.fast_iiral /= fast_taper;
                self.slow_iiral /= slow_taper;
                self.fast_iiral += self.d_l[count as usize];
                self.fast_iirar /= fast_taper;
                self.slow_iirar /= slow_taper;
                self.fast_iirar += self.d_r[count as usize];
                count = i32::wrapping_add(count, 3);
                temp = self.d_l[(count + 127) as usize];
                temp += self.d_l[(count + 113) as usize];
                temp += self.d_l[(count + 109) as usize];
                temp += self.d_l[(count + 107) as usize];
                temp += self.d_l[(count + 103) as usize];
                temp += self.d_l[(count + 101) as usize];
                temp += self.d_l[(count + 97) as usize];
                temp += self.d_l[(count + 89) as usize];
                temp += self.d_l[(count + 83) as usize];
                temp /= 2.0;
                temp += self.d_l[(count + 79) as usize];
                temp += self.d_l[(count + 73) as usize];
                temp += self.d_l[(count + 71) as usize];
                temp += self.d_l[(count + 67) as usize];
                temp += self.d_l[(count + 61) as usize];
                temp += self.d_l[(count + 59) as usize];
                temp += self.d_l[(count + 53) as usize];
                temp += self.d_l[(count + 47) as usize];
                temp += self.d_l[(count + 43) as usize];
                temp += self.d_l[(count + 41) as usize];
                temp += self.d_l[(count + 37) as usize];
                temp += self.d_l[(count + 31) as usize];
                temp += self.d_l[(count + 29) as usize];
                temp /= 2.0;
                temp += self.d_l[(count + 23) as usize];
                temp += self.d_l[(count + 19) as usize];
                temp += self.d_l[(count + 17) as usize];
                temp += self.d_l[(count + 13) as usize];
                temp += self.d_l[(count + 11) as usize];
                temp /= 2.0;
                temp += self.d_l[(count + 7) as usize];
                temp += self.d_l[(count + 5) as usize];
                temp += self.d_l[(count + 3) as usize];
                temp /= 2.0;
                temp += self.d_l[(count + 2) as usize];
                temp += self.d_l[(count + 1) as usize];
                self.slow_iiral += temp / 128.0;
                temp = self.d_r[(count + 127) as usize];
                temp += self.d_r[(count + 113) as usize];
                temp += self.d_r[(count + 109) as usize];
                temp += self.d_r[(count + 107) as usize];
                temp += self.d_r[(count + 103) as usize];
                temp += self.d_r[(count + 101) as usize];
                temp += self.d_r[(count + 97) as usize];
                temp += self.d_r[(count + 89) as usize];
                temp += self.d_r[(count + 83) as usize];
                temp /= 2.0;
                temp += self.d_r[(count + 79) as usize];
                temp += self.d_r[(count + 73) as usize];
                temp += self.d_r[(count + 71) as usize];
                temp += self.d_r[(count + 67) as usize];
                temp += self.d_r[(count + 61) as usize];
                temp += self.d_r[(count + 59) as usize];
                temp += self.d_r[(count + 53) as usize];
                temp += self.d_r[(count + 47) as usize];
                temp += self.d_r[(count + 43) as usize];
                temp += self.d_r[(count + 41) as usize];
                temp += self.d_r[(count + 37) as usize];
                temp += self.d_r[(count + 31) as usize];
                temp += self.d_r[(count + 29) as usize];
                temp /= 2.0;
                temp += self.d_r[(count + 23) as usize];
                temp += self.d_r[(count + 19) as usize];
                temp += self.d_r[(count + 17) as usize];
                temp += self.d_r[(count + 13) as usize];
                temp += self.d_r[(count + 11) as usize];
                temp /= 2.0;
                temp += self.d_r[(count + 7) as usize];
                temp += self.d_r[(count + 5) as usize];
                temp += self.d_r[(count + 3) as usize];
                temp /= 2.0;
                temp += self.d_r[(count + 2) as usize];
                temp += self.d_r[(count + 1) as usize];
                self.slow_iirar += temp / 128.0;
                input_sample_l = self.fast_iiral - self.slow_iiral / slow_taper;
                input_sample_r = self.fast_iirar - self.slow_iirar / slow_taper;
            } else {
                self.fast_iirbl /= fast_taper;
                self.slow_iirbl /= slow_taper;
                self.fast_iirbl += self.d_l[count as usize];
                self.fast_iirbr /= fast_taper;
                self.slow_iirbr /= slow_taper;
                self.fast_iirbr += self.d_r[count as usize];
                count = i32::wrapping_add(count, 3);
                temp = self.d_l[(count + 127) as usize];
                temp += self.d_l[(count + 113) as usize];
                temp += self.d_l[(count + 109) as usize];
                temp += self.d_l[(count + 107) as usize];
                temp += self.d_l[(count + 103) as usize];
                temp += self.d_l[(count + 101) as usize];
                temp += self.d_l[(count + 97) as usize];
                temp += self.d_l[(count + 89) as usize];
                temp += self.d_l[(count + 83) as usize];
                temp /= 2.0;
                temp += self.d_l[(count + 79) as usize];
                temp += self.d_l[(count + 73) as usize];
                temp += self.d_l[(count + 71) as usize];
                temp += self.d_l[(count + 67) as usize];
                temp += self.d_l[(count + 61) as usize];
                temp += self.d_l[(count + 59) as usize];
                temp += self.d_l[(count + 53) as usize];
                temp += self.d_l[(count + 47) as usize];
                temp += self.d_l[(count + 43) as usize];
                temp += self.d_l[(count + 41) as usize];
                temp += self.d_l[(count + 37) as usize];
                temp += self.d_l[(count + 31) as usize];
                temp += self.d_l[(count + 29) as usize];
                temp /= 2.0;
                temp += self.d_l[(count + 23) as usize];
                temp += self.d_l[(count + 19) as usize];
                temp += self.d_l[(count + 17) as usize];
                temp += self.d_l[(count + 13) as usize];
                temp += self.d_l[(count + 11) as usize];
                temp /= 2.0;
                temp += self.d_l[(count + 7) as usize];
                temp += self.d_l[(count + 5) as usize];
                temp += self.d_l[(count + 3) as usize];
                temp /= 2.0;
                temp += self.d_l[(count + 2) as usize];
                temp += self.d_l[(count + 1) as usize];
                self.slow_iirbl += temp / 128.0;
                temp = self.d_r[(count + 127) as usize];
                temp += self.d_r[(count + 113) as usize];
                temp += self.d_r[(count + 109) as usize];
                temp += self.d_r[(count + 107) as usize];
                temp += self.d_r[(count + 103) as usize];
                temp += self.d_r[(count + 101) as usize];
                temp += self.d_r[(count + 97) as usize];
                temp += self.d_r[(count + 89) as usize];
                temp += self.d_r[(count + 83) as usize];
                temp /= 2.0;
                temp += self.d_r[(count + 79) as usize];
                temp += self.d_r[(count + 73) as usize];
                temp += self.d_r[(count + 71) as usize];
                temp += self.d_r[(count + 67) as usize];
                temp += self.d_r[(count + 61) as usize];
                temp += self.d_r[(count + 59) as usize];
                temp += self.d_r[(count + 53) as usize];
                temp += self.d_r[(count + 47) as usize];
                temp += self.d_r[(count + 43) as usize];
                temp += self.d_r[(count + 41) as usize];
                temp += self.d_r[(count + 37) as usize];
                temp += self.d_r[(count + 31) as usize];
                temp += self.d_r[(count + 29) as usize];
                temp /= 2.0;
                temp += self.d_r[(count + 23) as usize];
                temp += self.d_r[(count + 19) as usize];
                temp += self.d_r[(count + 17) as usize];
                temp += self.d_r[(count + 13) as usize];
                temp += self.d_r[(count + 11) as usize];
                temp /= 2.0;
                temp += self.d_r[(count + 7) as usize];
                temp += self.d_r[(count + 5) as usize];
                temp += self.d_r[(count + 3) as usize];
                temp /= 2.0;
                temp += self.d_r[(count + 2) as usize];
                temp += self.d_r[(count + 1) as usize];
                self.slow_iirbr += temp / 128.0;
                input_sample_l = self.fast_iirbl - self.slow_iirbl / slow_taper;
                input_sample_r = self.fast_iirbr - self.slow_iirbr / slow_taper;
            }
            input_sample_l /= fast_taper;
            input_sample_r /= fast_taper;
            input_sample_l /= lowspeedscale;
            input_sample_r /= lowspeedscale;
            bridgerectifier_l = f64::abs(input_sample_l);
            if bridgerectifier_l > 1.57079633 {
                bridgerectifier_l = 1.57079633;
            }
            bridgerectifier_l = f64::sin(bridgerectifier_l);
            if input_sample_l > 0.0 {
                input_sample_l = bridgerectifier_l;
            } else {
                input_sample_l = -bridgerectifier_l;
            }
            bridgerectifier_r = f64::abs(input_sample_r);
            if bridgerectifier_r > 1.57079633 {
                bridgerectifier_r = 1.57079633;
            }
            bridgerectifier_r = f64::sin(bridgerectifier_r);
            if input_sample_r > 0.0 {
                input_sample_r = bridgerectifier_r;
            } else {
                input_sample_r = -bridgerectifier_r;
            }
            if outputgain != 1.0 {
                input_sample_l *= outputgain;
                input_sample_r *= outputgain;
            }
            self.fp_flip = !self.fp_flip;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
