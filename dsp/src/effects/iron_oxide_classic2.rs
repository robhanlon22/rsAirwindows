//! IronOxideClassic2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "IronOxideClassic2",
    "rsfeoe",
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
    last_ref_l: [f64; 7],
    iir_sample_ar: f64,
    iir_sample_br: f64,
    d_r: Box<[f64]>,
    fast_iirar: f64,
    fast_iirbr: f64,
    slow_iirar: f64,
    slow_iirbr: f64,
    last_ref_r: [f64; 7],
    biquad_a: [f64; 15],
    biquad_b: [f64; 15],
    cycle: i32,
    gcount: i32,
    flip: bool,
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
            last_ref_l: [0.0; 7],
            iir_sample_ar: 0.0,
            iir_sample_br: 0.0,
            d_r: crate::buffer(old.map(|s| &mut s.d_r), 0.0, 264),
            fast_iirar: 0.0,
            fast_iirbr: 0.0,
            slow_iirar: 0.0,
            slow_iirbr: 0.0,
            last_ref_r: [0.0; 7],
            biquad_a: [0.0; 15],
            biquad_b: [0.0; 15],
            cycle: 0,
            gcount: 0,
            flip: true,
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
        let mut cycle_end: i32 = f64::floor(overallscale) as i32;
        cycle_end = cycle_end.clamp(1, 4);
        if self.cycle > cycle_end - 1 {
            self.cycle = cycle_end - 1;
        }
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
        let mut fast_taper: f64 = ips / 15.0;
        let mut slow_taper: f64 = 2.0 / (ips * ips);
        iir_amount /= overallscale;
        fast_taper /= overallscale;
        slow_taper /= overallscale;
        fast_taper *= f64::from(cycle_end);
        slow_taper *= f64::from(cycle_end);
        fast_taper += 1.0;
        slow_taper += 1.0;
        self.biquad_a[0] = 24000.0 / sample_rate;
        self.biquad_a[1] = 1.618033988749895;
        self.biquad_b[0] = 24000.0 / sample_rate;
        self.biquad_b[1] = 0.6180339887498949;
        let mut k = f64::tan(std::f64::consts::PI * self.biquad_a[0]);
        let mut norm: f64 = 1.0 / (1.0 + k / self.biquad_a[1] + k * k);
        self.biquad_a[2] = k * k * norm;
        self.biquad_a[3] = 2.0 * self.biquad_a[2];
        self.biquad_a[4] = self.biquad_a[2];
        self.biquad_a[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_a[6] = (1.0 - k / self.biquad_a[1] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_b[0]);
        norm = 1.0 / (1.0 + k / self.biquad_b[1] + k * k);
        self.biquad_b[2] = k * k * norm;
        self.biquad_b[3] = 2.0 * self.biquad_b[2];
        self.biquad_b[4] = self.biquad_b[2];
        self.biquad_b[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_b[6] = (1.0 - k / self.biquad_b[1] + k * k) * norm;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut temp_sample: f64;
            if self.flip {
                if f64::abs(self.iir_sample_al) < 1.18e-37 {
                    self.iir_sample_al = 0.0;
                }
                if f64::abs(self.iir_sample_ar) < 1.18e-37 {
                    self.iir_sample_ar = 0.0;
                }
                self.iir_sample_al =
                    self.iir_sample_al * (1.0 - iir_amount) + input_sample_l * iir_amount;
                self.iir_sample_ar =
                    self.iir_sample_ar * (1.0 - iir_amount) + input_sample_r * iir_amount;
                input_sample_l -= self.iir_sample_al;
                input_sample_r -= self.iir_sample_ar;
            } else {
                if f64::abs(self.iir_sample_bl) < 1.18e-37 {
                    self.iir_sample_bl = 0.0;
                }
                if f64::abs(self.iir_sample_br) < 1.18e-37 {
                    self.iir_sample_br = 0.0;
                }
                self.iir_sample_bl =
                    self.iir_sample_bl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                self.iir_sample_br =
                    self.iir_sample_br * (1.0 - iir_amount) + input_sample_r * iir_amount;
                input_sample_l -= self.iir_sample_bl;
                input_sample_r -= self.iir_sample_br;
            }
            if self.biquad_a[0] < 0.49999 {
                temp_sample = self.biquad_a[2] * input_sample_l
                    + self.biquad_a[3] * self.biquad_a[7]
                    + self.biquad_a[4] * self.biquad_a[8]
                    - self.biquad_a[5] * self.biquad_a[9]
                    - self.biquad_a[6] * self.biquad_a[10];
                self.biquad_a[8] = self.biquad_a[7];
                self.biquad_a[7] = input_sample_l;
                input_sample_l = temp_sample;
                self.biquad_a[10] = self.biquad_a[9];
                self.biquad_a[9] = input_sample_l;
                temp_sample = self.biquad_a[2] * input_sample_r
                    + self.biquad_a[3] * self.biquad_a[11]
                    + self.biquad_a[4] * self.biquad_a[12]
                    - self.biquad_a[5] * self.biquad_a[13]
                    - self.biquad_a[6] * self.biquad_a[14];
                self.biquad_a[12] = self.biquad_a[11];
                self.biquad_a[11] = input_sample_r;
                input_sample_r = temp_sample;
                self.biquad_a[14] = self.biquad_a[13];
                self.biquad_a[13] = input_sample_r;
            }
            if inputgain != 1.0 {
                input_sample_l *= inputgain;
                input_sample_r *= inputgain;
            }
            let mut bridgerectifier_l = f64::abs(input_sample_l);
            if bridgerectifier_l > 1.57079633 {
                bridgerectifier_l = 1.57079633;
            }
            bridgerectifier_l = f64::sin(bridgerectifier_l);
            if input_sample_l > 0.0 {
                input_sample_l = bridgerectifier_l;
            } else {
                input_sample_l = -bridgerectifier_l;
            }
            let mut bridgerectifier_r = f64::abs(input_sample_r);
            if bridgerectifier_r > 1.57079633 {
                bridgerectifier_r = 1.57079633;
            }
            bridgerectifier_r = f64::sin(bridgerectifier_r);
            if input_sample_r > 0.0 {
                input_sample_r = bridgerectifier_r;
            } else {
                input_sample_r = -bridgerectifier_r;
            }
            self.cycle += 1;
            if self.cycle == cycle_end {
                if self.gcount < 0 || self.gcount > 131 {
                    self.gcount = 131;
                }
                let mut count: i32 = self.gcount;
                let mut temp: f64;
                self.d_l[(count + 131) as usize] = {
                    self.d_l[count as usize] = input_sample_l;
                    self.d_l[count as usize]
                };
                self.d_r[(count + 131) as usize] = {
                    self.d_r[count as usize] = input_sample_r;
                    self.d_r[count as usize]
                };
                if self.flip {
                    if f64::abs(self.fast_iiral) < 1.18e-37 {
                        self.fast_iiral = 0.0;
                    }
                    if f64::abs(self.slow_iiral) < 1.18e-37 {
                        self.slow_iiral = 0.0;
                    }
                    self.fast_iiral /= fast_taper;
                    self.slow_iiral /= slow_taper;
                    self.fast_iiral += self.d_l[count as usize];
                    if f64::abs(self.fast_iirar) < 1.18e-37 {
                        self.fast_iirar = 0.0;
                    }
                    if f64::abs(self.slow_iirar) < 1.18e-37 {
                        self.slow_iirar = 0.0;
                    }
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
                    if f64::abs(self.fast_iirbl) < 1.18e-37 {
                        self.fast_iirbl = 0.0;
                    }
                    if f64::abs(self.slow_iirbl) < 1.18e-37 {
                        self.slow_iirbl = 0.0;
                    }
                    self.fast_iirbl /= fast_taper;
                    self.slow_iirbl /= slow_taper;
                    self.fast_iirbl += self.d_l[count as usize];
                    if f64::abs(self.fast_iirbr) < 1.18e-37 {
                        self.fast_iirbr = 0.0;
                    }
                    if f64::abs(self.slow_iirbr) < 1.18e-37 {
                        self.slow_iirbr = 0.0;
                    }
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
                if cycle_end == 4 {
                    self.last_ref_l[0] = self.last_ref_l[4];
                    self.last_ref_l[2] = (self.last_ref_l[0] + input_sample_l) / 2.0;
                    self.last_ref_l[1] = (self.last_ref_l[0] + self.last_ref_l[2]) / 2.0;
                    self.last_ref_l[3] = (self.last_ref_l[2] + input_sample_l) / 2.0;
                    self.last_ref_l[4] = input_sample_l;
                    self.last_ref_r[0] = self.last_ref_r[4];
                    self.last_ref_r[2] = (self.last_ref_r[0] + input_sample_r) / 2.0;
                    self.last_ref_r[1] = (self.last_ref_r[0] + self.last_ref_r[2]) / 2.0;
                    self.last_ref_r[3] = (self.last_ref_r[2] + input_sample_r) / 2.0;
                    self.last_ref_r[4] = input_sample_r;
                }
                if cycle_end == 3 {
                    self.last_ref_l[0] = self.last_ref_l[3];
                    self.last_ref_l[2] =
                        (self.last_ref_l[0] + self.last_ref_l[0] + input_sample_l) / 3.0;
                    self.last_ref_l[1] =
                        (self.last_ref_l[0] + input_sample_l + input_sample_l) / 3.0;
                    self.last_ref_l[3] = input_sample_l;
                    self.last_ref_r[0] = self.last_ref_r[3];
                    self.last_ref_r[2] =
                        (self.last_ref_r[0] + self.last_ref_r[0] + input_sample_r) / 3.0;
                    self.last_ref_r[1] =
                        (self.last_ref_r[0] + input_sample_r + input_sample_r) / 3.0;
                    self.last_ref_r[3] = input_sample_r;
                }
                if cycle_end == 2 {
                    self.last_ref_l[0] = self.last_ref_l[2];
                    self.last_ref_l[1] = (self.last_ref_l[0] + input_sample_l) / 2.0;
                    self.last_ref_l[2] = input_sample_l;
                    self.last_ref_r[0] = self.last_ref_r[2];
                    self.last_ref_r[1] = (self.last_ref_r[0] + input_sample_r) / 2.0;
                    self.last_ref_r[2] = input_sample_r;
                }
                if cycle_end == 1 {
                    self.last_ref_l[0] = input_sample_l;
                    self.last_ref_r[0] = input_sample_r;
                }
                self.cycle = 0;
                input_sample_l = self.last_ref_l[self.cycle as usize];
                input_sample_r = self.last_ref_r[self.cycle as usize];
            } else {
                input_sample_l = self.last_ref_l[self.cycle as usize];
                input_sample_r = self.last_ref_r[self.cycle as usize];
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
            if self.biquad_b[0] < 0.49999 {
                temp_sample = self.biquad_b[2] * input_sample_l
                    + self.biquad_b[3] * self.biquad_b[7]
                    + self.biquad_b[4] * self.biquad_b[8]
                    - self.biquad_b[5] * self.biquad_b[9]
                    - self.biquad_b[6] * self.biquad_b[10];
                self.biquad_b[8] = self.biquad_b[7];
                self.biquad_b[7] = input_sample_l;
                input_sample_l = temp_sample;
                self.biquad_b[10] = self.biquad_b[9];
                self.biquad_b[9] = input_sample_l;
                temp_sample = self.biquad_b[2] * input_sample_r
                    + self.biquad_b[3] * self.biquad_b[11]
                    + self.biquad_b[4] * self.biquad_b[12]
                    - self.biquad_b[5] * self.biquad_b[13]
                    - self.biquad_b[6] * self.biquad_b[14];
                self.biquad_b[12] = self.biquad_b[11];
                self.biquad_b[11] = input_sample_r;
                input_sample_r = temp_sample;
                self.biquad_b[14] = self.biquad_b[13];
                self.biquad_b[13] = input_sample_r;
            }
            if outputgain != 1.0 {
                input_sample_l *= outputgain;
                input_sample_r *= outputgain;
            }
            self.flip = !self.flip;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
