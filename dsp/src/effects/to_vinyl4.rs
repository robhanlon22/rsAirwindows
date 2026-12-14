//! ToVinyl4 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ToVinyl4",
    "rstovb",
    &[
        Parameter::new("Mid HiP", 0.203419)
            .curve(|x| x * x * 290.0 + 10.0)
            .unit("Hz"),
        Parameter::new("SideHiP", 0.3424051)
            .curve(|x| x * x * 290.0 + 10.0)
            .unit("Hz"),
        Parameter::new("H Limit", 0.32),
        Parameter::new("Gv Wear", 0.064),
    ],
);

#[derive(Debug)]
struct State {
    ata_last_out_l: f64,
    ata_last_out_r: f64,
    s1_l: f64,
    s2_l: f64,
    s3_l: f64,
    o1_l: f64,
    o2_l: f64,
    o3_l: f64,
    m1_l: f64,
    m2_l: f64,
    s1_r: f64,
    s2_r: f64,
    s3_r: f64,
    o1_r: f64,
    o2_r: f64,
    o3_r: f64,
    m1_r: f64,
    m2_r: f64,
    des_l: f64,
    des_r: f64,
    mid_sample_a: f64,
    mid_sample_b: f64,
    mid_sample_c: f64,
    mid_sample_d: f64,
    mid_sample_e: f64,
    mid_sample_f: f64,
    mid_sample_g: f64,
    mid_sample_h: f64,
    mid_sample_i: f64,
    mid_sample_j: f64,
    mid_sample_k: f64,
    mid_sample_l: f64,
    mid_sample_m: f64,
    mid_sample_n: f64,
    mid_sample_o: f64,
    mid_sample_p: f64,
    mid_sample_q: f64,
    mid_sample_r: f64,
    mid_sample_s: f64,
    mid_sample_t: f64,
    mid_sample_u: f64,
    mid_sample_v: f64,
    mid_sample_w: f64,
    mid_sample_x: f64,
    mid_sample_y: f64,
    mid_sample_z: f64,
    side_sample_a: f64,
    side_sample_b: f64,
    side_sample_c: f64,
    side_sample_d: f64,
    side_sample_e: f64,
    side_sample_f: f64,
    side_sample_g: f64,
    side_sample_h: f64,
    side_sample_i: f64,
    side_sample_j: f64,
    side_sample_k: f64,
    side_sample_l: f64,
    side_sample_m: f64,
    side_sample_n: f64,
    side_sample_o: f64,
    side_sample_p: f64,
    side_sample_q: f64,
    side_sample_r: f64,
    side_sample_s: f64,
    side_sample_t: f64,
    side_sample_u: f64,
    side_sample_v: f64,
    side_sample_w: f64,
    side_sample_x: f64,
    side_sample_y: f64,
    side_sample_z: f64,
    a_mid: [f64; 11],
    b_mid: [f64; 11],
    f_mid: [f64; 11],
    a_side: [f64; 11],
    b_side: [f64; 11],
    f_side: [f64; 11],
    a_mid_prev: f64,
    a_side_prev: f64,
    b_mid_prev: f64,
    b_side_prev: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            ata_last_out_l: 0.0,
            ata_last_out_r: 0.0,
            s1_l: 0.0,
            s2_l: 0.0,
            s3_l: 0.0,
            o1_l: 0.0,
            o2_l: 0.0,
            o3_l: 0.0,
            m1_l: 0.0,
            m2_l: 0.0,
            s1_r: 0.0,
            s2_r: 0.0,
            s3_r: 0.0,
            o1_r: 0.0,
            o2_r: 0.0,
            o3_r: 0.0,
            m1_r: 0.0,
            m2_r: 0.0,
            des_l: 0.0,
            des_r: 0.0,
            mid_sample_a: 0.0,
            mid_sample_b: 0.0,
            mid_sample_c: 0.0,
            mid_sample_d: 0.0,
            mid_sample_e: 0.0,
            mid_sample_f: 0.0,
            mid_sample_g: 0.0,
            mid_sample_h: 0.0,
            mid_sample_i: 0.0,
            mid_sample_j: 0.0,
            mid_sample_k: 0.0,
            mid_sample_l: 0.0,
            mid_sample_m: 0.0,
            mid_sample_n: 0.0,
            mid_sample_o: 0.0,
            mid_sample_p: 0.0,
            mid_sample_q: 0.0,
            mid_sample_r: 0.0,
            mid_sample_s: 0.0,
            mid_sample_t: 0.0,
            mid_sample_u: 0.0,
            mid_sample_v: 0.0,
            mid_sample_w: 0.0,
            mid_sample_x: 0.0,
            mid_sample_y: 0.0,
            mid_sample_z: 0.0,
            side_sample_a: 0.0,
            side_sample_b: 0.0,
            side_sample_c: 0.0,
            side_sample_d: 0.0,
            side_sample_e: 0.0,
            side_sample_f: 0.0,
            side_sample_g: 0.0,
            side_sample_h: 0.0,
            side_sample_i: 0.0,
            side_sample_j: 0.0,
            side_sample_k: 0.0,
            side_sample_l: 0.0,
            side_sample_m: 0.0,
            side_sample_n: 0.0,
            side_sample_o: 0.0,
            side_sample_p: 0.0,
            side_sample_q: 0.0,
            side_sample_r: 0.0,
            side_sample_s: 0.0,
            side_sample_t: 0.0,
            side_sample_u: 0.0,
            side_sample_v: 0.0,
            side_sample_w: 0.0,
            side_sample_x: 0.0,
            side_sample_y: 0.0,
            side_sample_z: 0.0,
            a_mid: [0.0; 11],
            b_mid: [0.0; 11],
            f_mid: [0.0; 11],
            a_side: [0.0; 11],
            b_side: [0.0; 11],
            f_side: [0.0; 11],
            a_mid_prev: 0.0,
            a_side_prev: 0.0,
            b_mid_prev: 0.0,
            b_side_prev: 0.0,
            noise: crate::noise::Stereo::default(),
        };
        state.ata_last_out_l = state.ata_last_out_r;
        state.s3_l = 0.0;
        state.s2_l = 0.0;
        state.s1_l = 0.0;
        state.o3_l = 0.0;
        state.o2_l = 0.0;
        state.o1_l = 0.0;
        state.des_l = 0.0;
        state.m2_l = 0.0;
        state.m1_l = 0.0;
        state.s3_r = 0.0;
        state.s2_r = 0.0;
        state.s1_r = 0.0;
        state.o3_r = 0.0;
        state.o2_r = 0.0;
        state.o1_r = 0.0;
        state.des_r = 0.0;
        state.m2_r = 0.0;
        state.m1_r = 0.0;
        state
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_mid_hi_p, control_side_hi_p, control_h_limit, control_gv_wear] = params;
        let mut overallscale = crate::math::scale(sample_rate);
        let fusswithscale: f64 = 50000.0;
        let mut cutofffreq: f64 = f64::from(control_mid_hi_p * control_mid_hi_p) * 290.0 + 10.0;
        let resonance: f64 = 0.992;
        let mut mid_amount: f64 = cutofffreq / fusswithscale;
        mid_amount /= overallscale;
        let mid_amount_a: f64 = mid_amount * resonance;
        let mid_amount_b: f64 = mid_amount_a * resonance;
        let mid_amount_c: f64 = mid_amount_b * resonance;
        let mid_amount_d: f64 = mid_amount_c * resonance;
        let mid_amount_e: f64 = mid_amount_d * resonance;
        let mid_amount_f: f64 = mid_amount_e * resonance;
        let mid_amount_g: f64 = mid_amount_f * resonance;
        let mid_amount_h: f64 = mid_amount_g * resonance;
        let mid_amount_i: f64 = mid_amount_h * resonance;
        let mid_amount_j: f64 = mid_amount_i * resonance;
        let mid_amount_k: f64 = mid_amount_j * resonance;
        let mid_amount_l: f64 = mid_amount_k * resonance;
        let mid_amount_m: f64 = mid_amount_l * resonance;
        let mid_amount_n: f64 = mid_amount_m * resonance;
        let mid_amount_o: f64 = mid_amount_n * resonance;
        let mid_amount_p: f64 = mid_amount_o * resonance;
        let mid_amount_q: f64 = mid_amount_p * resonance;
        let mid_amount_r: f64 = mid_amount_q * resonance;
        let mid_amount_s: f64 = mid_amount_r * resonance;
        let mid_amount_t: f64 = mid_amount_s * resonance;
        let mid_amount_u: f64 = mid_amount_t * resonance;
        let mid_amount_v: f64 = mid_amount_u * resonance;
        let mid_amount_w: f64 = mid_amount_v * resonance;
        let mid_amount_x: f64 = mid_amount_w * resonance;
        let mid_amount_y: f64 = mid_amount_x * resonance;
        let mid_amount_z: f64 = mid_amount_y * resonance;
        let midalt_amount_a: f64 = 1.0 - mid_amount_a;
        let midalt_amount_b: f64 = 1.0 - mid_amount_b;
        let midalt_amount_c: f64 = 1.0 - mid_amount_c;
        let midalt_amount_d: f64 = 1.0 - mid_amount_d;
        let midalt_amount_e: f64 = 1.0 - mid_amount_e;
        let midalt_amount_f: f64 = 1.0 - mid_amount_f;
        let midalt_amount_g: f64 = 1.0 - mid_amount_g;
        let midalt_amount_h: f64 = 1.0 - mid_amount_h;
        let midalt_amount_i: f64 = 1.0 - mid_amount_i;
        let midalt_amount_j: f64 = 1.0 - mid_amount_j;
        let midalt_amount_k: f64 = 1.0 - mid_amount_k;
        let midalt_amount_l: f64 = 1.0 - mid_amount_l;
        let midalt_amount_m: f64 = 1.0 - mid_amount_m;
        let midalt_amount_n: f64 = 1.0 - mid_amount_n;
        let midalt_amount_o: f64 = 1.0 - mid_amount_o;
        let midalt_amount_p: f64 = 1.0 - mid_amount_p;
        let midalt_amount_q: f64 = 1.0 - mid_amount_q;
        let midalt_amount_r: f64 = 1.0 - mid_amount_r;
        let midalt_amount_s: f64 = 1.0 - mid_amount_s;
        let midalt_amount_t: f64 = 1.0 - mid_amount_t;
        let midalt_amount_u: f64 = 1.0 - mid_amount_u;
        let midalt_amount_v: f64 = 1.0 - mid_amount_v;
        let midalt_amount_w: f64 = 1.0 - mid_amount_w;
        let midalt_amount_x: f64 = 1.0 - mid_amount_x;
        let midalt_amount_y: f64 = 1.0 - mid_amount_y;
        let midalt_amount_z: f64 = 1.0 - mid_amount_z;
        cutofffreq = f64::from(control_side_hi_p * control_side_hi_p) * 290.0 + 10.0;
        let mut side_amount: f64 = cutofffreq / fusswithscale;
        side_amount /= overallscale;
        let side_amount_a: f64 = side_amount * resonance;
        let side_amount_b: f64 = side_amount_a * resonance;
        let side_amount_c: f64 = side_amount_b * resonance;
        let side_amount_d: f64 = side_amount_c * resonance;
        let side_amount_e: f64 = side_amount_d * resonance;
        let side_amount_f: f64 = side_amount_e * resonance;
        let side_amount_g: f64 = side_amount_f * resonance;
        let side_amount_h: f64 = side_amount_g * resonance;
        let side_amount_i: f64 = side_amount_h * resonance;
        let side_amount_j: f64 = side_amount_i * resonance;
        let side_amount_k: f64 = side_amount_j * resonance;
        let side_amount_l: f64 = side_amount_k * resonance;
        let side_amount_m: f64 = side_amount_l * resonance;
        let side_amount_n: f64 = side_amount_m * resonance;
        let side_amount_o: f64 = side_amount_n * resonance;
        let side_amount_p: f64 = side_amount_o * resonance;
        let side_amount_q: f64 = side_amount_p * resonance;
        let side_amount_r: f64 = side_amount_q * resonance;
        let side_amount_s: f64 = side_amount_r * resonance;
        let side_amount_t: f64 = side_amount_s * resonance;
        let side_amount_u: f64 = side_amount_t * resonance;
        let side_amount_v: f64 = side_amount_u * resonance;
        let side_amount_w: f64 = side_amount_v * resonance;
        let side_amount_x: f64 = side_amount_w * resonance;
        let side_amount_y: f64 = side_amount_x * resonance;
        let side_amount_z: f64 = side_amount_y * resonance;
        let sidealt_amount_a: f64 = 1.0 - side_amount_a;
        let sidealt_amount_b: f64 = 1.0 - side_amount_b;
        let sidealt_amount_c: f64 = 1.0 - side_amount_c;
        let sidealt_amount_d: f64 = 1.0 - side_amount_d;
        let sidealt_amount_e: f64 = 1.0 - side_amount_e;
        let sidealt_amount_f: f64 = 1.0 - side_amount_f;
        let sidealt_amount_g: f64 = 1.0 - side_amount_g;
        let sidealt_amount_h: f64 = 1.0 - side_amount_h;
        let sidealt_amount_i: f64 = 1.0 - side_amount_i;
        let sidealt_amount_j: f64 = 1.0 - side_amount_j;
        let sidealt_amount_k: f64 = 1.0 - side_amount_k;
        let sidealt_amount_l: f64 = 1.0 - side_amount_l;
        let sidealt_amount_m: f64 = 1.0 - side_amount_m;
        let sidealt_amount_n: f64 = 1.0 - side_amount_n;
        let sidealt_amount_o: f64 = 1.0 - side_amount_o;
        let sidealt_amount_p: f64 = 1.0 - side_amount_p;
        let sidealt_amount_q: f64 = 1.0 - side_amount_q;
        let sidealt_amount_r: f64 = 1.0 - side_amount_r;
        let sidealt_amount_s: f64 = 1.0 - side_amount_s;
        let sidealt_amount_t: f64 = 1.0 - side_amount_t;
        let sidealt_amount_u: f64 = 1.0 - side_amount_u;
        let sidealt_amount_v: f64 = 1.0 - side_amount_v;
        let sidealt_amount_w: f64 = 1.0 - side_amount_w;
        let sidealt_amount_x: f64 = 1.0 - side_amount_x;
        let sidealt_amount_y: f64 = 1.0 - side_amount_y;
        let sidealt_amount_z: f64 = 1.0 - side_amount_z;
        let mut temp_mid: f64;
        let mut temp_side: f64;
        let intensity = f64::powf(f64::from(control_h_limit), 3.0) * (32.0 / overallscale);
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut sense_l: f64;
        let mut sense_r: f64;
        let mut smooth_l: f64;
        let mut smooth_r: f64;
        let mut mid: f64;
        let mut side: f64;
        overallscale = f64::from(control_gv_wear) * 9.0 + 1.0;
        let mut gain: f64 = overallscale;
        if gain > 1.0 {
            self.f_mid[0] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[0] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[1] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[1] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[2] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[2] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[3] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[3] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[4] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[4] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[5] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[5] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[6] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[6] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[7] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[7] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[8] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[8] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[9] = 1.0;
        } else {
            self.f_mid[9] = gain;
        }
        if overallscale < 1.0 {
            overallscale = 1.0;
        }
        self.f_mid[0] /= overallscale;
        self.f_mid[1] /= overallscale;
        self.f_mid[2] /= overallscale;
        self.f_mid[3] /= overallscale;
        self.f_mid[4] /= overallscale;
        self.f_mid[5] /= overallscale;
        self.f_mid[6] /= overallscale;
        self.f_mid[7] /= overallscale;
        self.f_mid[8] /= overallscale;
        self.f_mid[9] /= overallscale;
        overallscale = f64::from(control_gv_wear) * 4.5 + 1.0;
        gain = overallscale;
        if gain > 1.0 {
            self.f_side[0] = 1.0;
            gain -= 1.0;
        } else {
            self.f_side[0] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_side[1] = 1.0;
            gain -= 1.0;
        } else {
            self.f_side[1] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_side[2] = 1.0;
            gain -= 1.0;
        } else {
            self.f_side[2] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_side[3] = 1.0;
            gain -= 1.0;
        } else {
            self.f_side[3] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_side[4] = 1.0;
            gain -= 1.0;
        } else {
            self.f_side[4] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_side[5] = 1.0;
            gain -= 1.0;
        } else {
            self.f_side[5] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_side[6] = 1.0;
            gain -= 1.0;
        } else {
            self.f_side[6] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_side[7] = 1.0;
            gain -= 1.0;
        } else {
            self.f_side[7] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_side[8] = 1.0;
            gain -= 1.0;
        } else {
            self.f_side[8] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_side[9] = 1.0;
        } else {
            self.f_side[9] = gain;
        }
        if overallscale < 1.0 {
            overallscale = 1.0;
        }
        self.f_side[0] /= overallscale;
        self.f_side[1] /= overallscale;
        self.f_side[2] /= overallscale;
        self.f_side[3] /= overallscale;
        self.f_side[4] /= overallscale;
        self.f_side[5] /= overallscale;
        self.f_side[6] /= overallscale;
        self.f_side[7] /= overallscale;
        self.f_side[8] /= overallscale;
        self.f_side[9] /= overallscale;
        let mut temp_sample: f64;
        let mut accumulator_sample: f64;
        let mut mid_correction: f64;
        let mut side_correction: f64;
        let mut correction: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            self.s3_l = self.s2_l;
            self.s2_l = self.s1_l;
            self.s1_l = input_sample_l;
            smooth_l = (self.s3_l + self.s2_l + self.s1_l) / 3.0;
            self.m1_l = (self.s1_l - self.s2_l) * ((self.s1_l - self.s2_l) / 1.3);
            self.m2_l = (self.s2_l - self.s3_l) * ((self.s1_l - self.s2_l) / 1.3);
            sense_l = f64::abs(self.m1_l - self.m2_l);
            sense_l *= intensity * intensity;
            self.o3_l = self.o2_l;
            self.o2_l = self.o1_l;
            self.o1_l = sense_l;
            if self.o2_l > sense_l {
                sense_l = self.o2_l;
            }
            if self.o3_l > sense_l {
                sense_l = self.o3_l;
            }
            self.s3_r = self.s2_r;
            self.s2_r = self.s1_r;
            self.s1_r = input_sample_r;
            smooth_r = (self.s3_r + self.s2_r + self.s1_r) / 3.0;
            self.m1_r = (self.s1_r - self.s2_r) * ((self.s1_r - self.s2_r) / 1.3);
            self.m2_r = (self.s2_r - self.s3_r) * ((self.s1_r - self.s2_r) / 1.3);
            sense_r = f64::abs(self.m1_r - self.m2_r);
            sense_r *= intensity * intensity;
            self.o3_r = self.o2_r;
            self.o2_r = self.o1_r;
            self.o1_r = sense_r;
            if self.o2_r > sense_r {
                sense_r = self.o2_r;
            }
            if self.o3_r > sense_r {
                sense_r = self.o3_r;
            }
            if sense_l > 1.0 {
                sense_l = 1.0;
            }
            if sense_r > 1.0 {
                sense_r = 1.0;
            }
            input_sample_l *= 1.0 - sense_l;
            input_sample_r *= 1.0 - sense_r;
            input_sample_l += smooth_l * sense_l;
            input_sample_r += smooth_r * sense_r;
            temp_mid = {
                mid = input_sample_l + input_sample_r;
                mid
            };
            temp_side = {
                side = input_sample_l - input_sample_r;
                side
            };
            temp_sample = mid;
            self.mid_sample_a = self.mid_sample_a * midalt_amount_a + temp_sample * mid_amount_a;
            temp_sample -= self.mid_sample_a;
            self.mid_sample_b = self.mid_sample_b * midalt_amount_b + temp_sample * mid_amount_b;
            temp_sample -= self.mid_sample_b;
            self.mid_sample_c = self.mid_sample_c * midalt_amount_c + temp_sample * mid_amount_c;
            temp_sample -= self.mid_sample_c;
            self.mid_sample_d = self.mid_sample_d * midalt_amount_d + temp_sample * mid_amount_d;
            temp_sample -= self.mid_sample_d;
            self.mid_sample_e = self.mid_sample_e * midalt_amount_e + temp_sample * mid_amount_e;
            temp_sample -= self.mid_sample_e;
            self.mid_sample_f = self.mid_sample_f * midalt_amount_f + temp_sample * mid_amount_f;
            temp_sample -= self.mid_sample_f;
            self.mid_sample_g = self.mid_sample_g * midalt_amount_g + temp_sample * mid_amount_g;
            temp_sample -= self.mid_sample_g;
            self.mid_sample_h = self.mid_sample_h * midalt_amount_h + temp_sample * mid_amount_h;
            temp_sample -= self.mid_sample_h;
            self.mid_sample_i = self.mid_sample_i * midalt_amount_i + temp_sample * mid_amount_i;
            temp_sample -= self.mid_sample_i;
            self.mid_sample_j = self.mid_sample_j * midalt_amount_j + temp_sample * mid_amount_j;
            temp_sample -= self.mid_sample_j;
            self.mid_sample_k = self.mid_sample_k * midalt_amount_k + temp_sample * mid_amount_k;
            temp_sample -= self.mid_sample_k;
            self.mid_sample_l = self.mid_sample_l * midalt_amount_l + temp_sample * mid_amount_l;
            temp_sample -= self.mid_sample_l;
            self.mid_sample_m = self.mid_sample_m * midalt_amount_m + temp_sample * mid_amount_m;
            temp_sample -= self.mid_sample_m;
            self.mid_sample_n = self.mid_sample_n * midalt_amount_n + temp_sample * mid_amount_n;
            temp_sample -= self.mid_sample_n;
            self.mid_sample_o = self.mid_sample_o * midalt_amount_o + temp_sample * mid_amount_o;
            temp_sample -= self.mid_sample_o;
            self.mid_sample_p = self.mid_sample_p * midalt_amount_p + temp_sample * mid_amount_p;
            temp_sample -= self.mid_sample_p;
            self.mid_sample_q = self.mid_sample_q * midalt_amount_q + temp_sample * mid_amount_q;
            temp_sample -= self.mid_sample_q;
            self.mid_sample_r = self.mid_sample_r * midalt_amount_r + temp_sample * mid_amount_r;
            temp_sample -= self.mid_sample_r;
            self.mid_sample_s = self.mid_sample_s * midalt_amount_s + temp_sample * mid_amount_s;
            temp_sample -= self.mid_sample_s;
            self.mid_sample_t = self.mid_sample_t * midalt_amount_t + temp_sample * mid_amount_t;
            temp_sample -= self.mid_sample_t;
            self.mid_sample_u = self.mid_sample_u * midalt_amount_u + temp_sample * mid_amount_u;
            temp_sample -= self.mid_sample_u;
            self.mid_sample_v = self.mid_sample_v * midalt_amount_v + temp_sample * mid_amount_v;
            temp_sample -= self.mid_sample_v;
            self.mid_sample_w = self.mid_sample_w * midalt_amount_w + temp_sample * mid_amount_w;
            temp_sample -= self.mid_sample_w;
            self.mid_sample_x = self.mid_sample_x * midalt_amount_x + temp_sample * mid_amount_x;
            temp_sample -= self.mid_sample_x;
            self.mid_sample_y = self.mid_sample_y * midalt_amount_y + temp_sample * mid_amount_y;
            temp_sample -= self.mid_sample_y;
            self.mid_sample_z = self.mid_sample_z * midalt_amount_z + temp_sample * mid_amount_z;
            temp_sample -= self.mid_sample_z;
            correction = {
                mid_correction = mid - temp_sample;
                mid_correction
            };
            mid -= correction;
            temp_sample = side;
            self.side_sample_a =
                self.side_sample_a * sidealt_amount_a + temp_sample * side_amount_a;
            temp_sample -= self.side_sample_a;
            self.side_sample_b =
                self.side_sample_b * sidealt_amount_b + temp_sample * side_amount_b;
            temp_sample -= self.side_sample_b;
            self.side_sample_c =
                self.side_sample_c * sidealt_amount_c + temp_sample * side_amount_c;
            temp_sample -= self.side_sample_c;
            self.side_sample_d =
                self.side_sample_d * sidealt_amount_d + temp_sample * side_amount_d;
            temp_sample -= self.side_sample_d;
            self.side_sample_e =
                self.side_sample_e * sidealt_amount_e + temp_sample * side_amount_e;
            temp_sample -= self.side_sample_e;
            self.side_sample_f =
                self.side_sample_f * sidealt_amount_f + temp_sample * side_amount_f;
            temp_sample -= self.side_sample_f;
            self.side_sample_g =
                self.side_sample_g * sidealt_amount_g + temp_sample * side_amount_g;
            temp_sample -= self.side_sample_g;
            self.side_sample_h =
                self.side_sample_h * sidealt_amount_h + temp_sample * side_amount_h;
            temp_sample -= self.side_sample_h;
            self.side_sample_i =
                self.side_sample_i * sidealt_amount_i + temp_sample * side_amount_i;
            temp_sample -= self.side_sample_i;
            self.side_sample_j =
                self.side_sample_j * sidealt_amount_j + temp_sample * side_amount_j;
            temp_sample -= self.side_sample_j;
            self.side_sample_k =
                self.side_sample_k * sidealt_amount_k + temp_sample * side_amount_k;
            temp_sample -= self.side_sample_k;
            self.side_sample_l =
                self.side_sample_l * sidealt_amount_l + temp_sample * side_amount_l;
            temp_sample -= self.side_sample_l;
            self.side_sample_m =
                self.side_sample_m * sidealt_amount_m + temp_sample * side_amount_m;
            temp_sample -= self.side_sample_m;
            self.side_sample_n =
                self.side_sample_n * sidealt_amount_n + temp_sample * side_amount_n;
            temp_sample -= self.side_sample_n;
            self.side_sample_o =
                self.side_sample_o * sidealt_amount_o + temp_sample * side_amount_o;
            temp_sample -= self.side_sample_o;
            self.side_sample_p =
                self.side_sample_p * sidealt_amount_p + temp_sample * side_amount_p;
            temp_sample -= self.side_sample_p;
            self.side_sample_q =
                self.side_sample_q * sidealt_amount_q + temp_sample * side_amount_q;
            temp_sample -= self.side_sample_q;
            self.side_sample_r =
                self.side_sample_r * sidealt_amount_r + temp_sample * side_amount_r;
            temp_sample -= self.side_sample_r;
            self.side_sample_s =
                self.side_sample_s * sidealt_amount_s + temp_sample * side_amount_s;
            temp_sample -= self.side_sample_s;
            self.side_sample_t =
                self.side_sample_t * sidealt_amount_t + temp_sample * side_amount_t;
            temp_sample -= self.side_sample_t;
            self.side_sample_u =
                self.side_sample_u * sidealt_amount_u + temp_sample * side_amount_u;
            temp_sample -= self.side_sample_u;
            self.side_sample_v =
                self.side_sample_v * sidealt_amount_v + temp_sample * side_amount_v;
            temp_sample -= self.side_sample_v;
            self.side_sample_w =
                self.side_sample_w * sidealt_amount_w + temp_sample * side_amount_w;
            temp_sample -= self.side_sample_w;
            self.side_sample_x =
                self.side_sample_x * sidealt_amount_x + temp_sample * side_amount_x;
            temp_sample -= self.side_sample_x;
            self.side_sample_y =
                self.side_sample_y * sidealt_amount_y + temp_sample * side_amount_y;
            temp_sample -= self.side_sample_y;
            self.side_sample_z =
                self.side_sample_z * sidealt_amount_z + temp_sample * side_amount_z;
            temp_sample -= self.side_sample_z;
            correction = {
                side_correction = side - temp_sample;
                side_correction
            };
            side -= correction;
            self.a_mid[9] = self.a_mid[8];
            self.a_mid[8] = self.a_mid[7];
            self.a_mid[7] = self.a_mid[6];
            self.a_mid[6] = self.a_mid[5];
            self.a_mid[5] = self.a_mid[4];
            self.a_mid[4] = self.a_mid[3];
            self.a_mid[3] = self.a_mid[2];
            self.a_mid[2] = self.a_mid[1];
            self.a_mid[1] = self.a_mid[0];
            self.a_mid[0] = {
                accumulator_sample = mid - self.a_mid_prev;
                accumulator_sample
            };
            accumulator_sample *= self.f_mid[0];
            accumulator_sample += self.a_mid[1] * self.f_mid[1];
            accumulator_sample += self.a_mid[2] * self.f_mid[2];
            accumulator_sample += self.a_mid[3] * self.f_mid[3];
            accumulator_sample += self.a_mid[4] * self.f_mid[4];
            accumulator_sample += self.a_mid[5] * self.f_mid[5];
            accumulator_sample += self.a_mid[6] * self.f_mid[6];
            accumulator_sample += self.a_mid[7] * self.f_mid[7];
            accumulator_sample += self.a_mid[8] * self.f_mid[8];
            accumulator_sample += self.a_mid[9] * self.f_mid[9];
            correction = mid - self.a_mid_prev - accumulator_sample;
            mid_correction += correction;
            self.a_mid_prev = mid;
            mid -= correction;
            self.a_side[9] = self.a_side[8];
            self.a_side[8] = self.a_side[7];
            self.a_side[7] = self.a_side[6];
            self.a_side[6] = self.a_side[5];
            self.a_side[5] = self.a_side[4];
            self.a_side[4] = self.a_side[3];
            self.a_side[3] = self.a_side[2];
            self.a_side[2] = self.a_side[1];
            self.a_side[1] = self.a_side[0];
            self.a_side[0] = {
                accumulator_sample = side - self.a_side_prev;
                accumulator_sample
            };
            accumulator_sample *= self.f_side[0];
            accumulator_sample += self.a_side[1] * self.f_side[1];
            accumulator_sample += self.a_side[2] * self.f_side[2];
            accumulator_sample += self.a_side[3] * self.f_side[3];
            accumulator_sample += self.a_side[4] * self.f_side[4];
            accumulator_sample += self.a_side[5] * self.f_side[5];
            accumulator_sample += self.a_side[6] * self.f_side[6];
            accumulator_sample += self.a_side[7] * self.f_side[7];
            accumulator_sample += self.a_side[8] * self.f_side[8];
            accumulator_sample += self.a_side[9] * self.f_side[9];
            correction = side - self.a_side_prev - accumulator_sample;
            side_correction += correction;
            self.a_side_prev = side;
            side -= correction;
            self.b_mid[9] = self.b_mid[8];
            self.b_mid[8] = self.b_mid[7];
            self.b_mid[7] = self.b_mid[6];
            self.b_mid[6] = self.b_mid[5];
            self.b_mid[5] = self.b_mid[4];
            self.b_mid[4] = self.b_mid[3];
            self.b_mid[3] = self.b_mid[2];
            self.b_mid[2] = self.b_mid[1];
            self.b_mid[1] = self.b_mid[0];
            self.b_mid[0] = {
                accumulator_sample = mid - self.b_mid_prev;
                accumulator_sample
            };
            accumulator_sample *= self.f_mid[0];
            accumulator_sample += self.b_mid[1] * self.f_mid[1];
            accumulator_sample += self.b_mid[2] * self.f_mid[2];
            accumulator_sample += self.b_mid[3] * self.f_mid[3];
            accumulator_sample += self.b_mid[4] * self.f_mid[4];
            accumulator_sample += self.b_mid[5] * self.f_mid[5];
            accumulator_sample += self.b_mid[6] * self.f_mid[6];
            accumulator_sample += self.b_mid[7] * self.f_mid[7];
            accumulator_sample += self.b_mid[8] * self.f_mid[8];
            accumulator_sample += self.b_mid[9] * self.f_mid[9];
            correction = mid - self.b_mid_prev - accumulator_sample;
            mid_correction += correction;
            self.b_mid_prev = mid;
            self.b_side[9] = self.b_side[8];
            self.b_side[8] = self.b_side[7];
            self.b_side[7] = self.b_side[6];
            self.b_side[6] = self.b_side[5];
            self.b_side[5] = self.b_side[4];
            self.b_side[4] = self.b_side[3];
            self.b_side[3] = self.b_side[2];
            self.b_side[2] = self.b_side[1];
            self.b_side[1] = self.b_side[0];
            self.b_side[0] = {
                accumulator_sample = side - self.b_side_prev;
                accumulator_sample
            };
            accumulator_sample *= self.f_side[0];
            accumulator_sample += self.b_side[1] * self.f_side[1];
            accumulator_sample += self.b_side[2] * self.f_side[2];
            accumulator_sample += self.b_side[3] * self.f_side[3];
            accumulator_sample += self.b_side[4] * self.f_side[4];
            accumulator_sample += self.b_side[5] * self.f_side[5];
            accumulator_sample += self.b_side[6] * self.f_side[6];
            accumulator_sample += self.b_side[7] * self.f_side[7];
            accumulator_sample += self.b_side[8] * self.f_side[8];
            accumulator_sample += self.b_side[9] * self.f_side[9];
            correction = side - self.b_side_prev - accumulator_sample;
            side_correction += correction;
            self.b_side_prev = side;
            mid = temp_mid - mid_correction;
            side = temp_side - side_correction;
            input_sample_l = (mid + side) / 2.0;
            input_sample_r = (mid - side) / 2.0;
            sense_l /= 2.0;
            sense_r /= 2.0;
            accumulator_sample = self.ata_last_out_l * sense_l + input_sample_l * (1.0 - sense_l);
            self.ata_last_out_l = input_sample_l;
            input_sample_l = accumulator_sample;
            accumulator_sample = self.ata_last_out_r * sense_r + input_sample_r * (1.0 - sense_r);
            self.ata_last_out_r = input_sample_r;
            input_sample_r = accumulator_sample;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
