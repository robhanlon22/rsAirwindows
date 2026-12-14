//! DubPlate2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DubPlate2",
    "rsdplu",
    &[
        Parameter::new("Input", 0.5),
        Parameter::new("Treble", 0.5),
        Parameter::new("Bass", 0.5),
    ],
);

const BAX_FREQ: usize = 0;
const BAX_RESO: usize = 1;
const BAX_A0: usize = 2;
const BAX_A1: usize = 3;
const BAX_A2: usize = 4;
const BAX_B1: usize = 5;
const BAX_B2: usize = 6;
const BAX_S_LA1: usize = 7;
const BAX_S_LA2: usize = 8;
const BAX_S_RA1: usize = 9;
const BAX_S_RA2: usize = 10;
const BAX_S_LB1: usize = 11;
const BAX_S_LB2: usize = 12;
const BAX_S_RB1: usize = 13;
const BAX_S_RB2: usize = 14;
#[derive(Debug, Default)]
struct State {
    bax_h: [f64; 15],
    bax_l: [f64; 15],
    flip: bool,
    iir_a: f64,
    iir_b: f64,
    iir_c: f64,
    iir_d: f64,
    last_sinew_al: f64,
    last_sinew_ar: f64,
    last_sinew_bl: f64,
    last_sinew_br: f64,
    noise: crate::noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_input, control_treble, control_bass] = params;
        let overallscale = crate::math::scale(sample_rate);
        let input_gain = f64::powf(f64::from(control_input) * 2.0, 2.0);
        let treble_gain = f64::powf(f64::from(control_treble) * 2.0, 2.0);
        let mut treble_freq: f64 = (2000.0 * treble_gain + 200.0) / sample_rate;
        if treble_freq > 0.45 {
            treble_freq = 0.45;
        }
        self.bax_h[BAX_FREQ] = treble_freq;
        self.bax_h[BAX_RESO] = 0.57735026919;
        let mut k = f64::tan(std::f64::consts::PI * self.bax_h[BAX_FREQ]);
        let mut norm: f64 = 1.0 / (1.0 + k / self.bax_h[BAX_RESO] + k * k);
        self.bax_h[BAX_A0] = k * k * norm;
        self.bax_h[BAX_A1] = 2.0 * self.bax_h[BAX_A0];
        self.bax_h[BAX_A2] = self.bax_h[BAX_A0];
        self.bax_h[BAX_B1] = 2.0 * (k * k - 1.0) * norm;
        self.bax_h[BAX_B2] = (1.0 - k / self.bax_h[BAX_RESO] + k * k) * norm;
        let bass_gain = f64::powf(f64::from(control_bass) * 2.0, 2.0);
        let mut bass_freq = f64::powf((1.0 - f64::from(control_bass)) * 2.0, 2.0);
        bass_freq = (2000.0 * bass_freq + 200.0) / sample_rate;
        if bass_freq > 0.45 {
            bass_freq = 0.45;
        }
        self.bax_l[BAX_FREQ] = bass_freq;
        self.bax_l[BAX_RESO] = 0.57735026919;
        k = f64::tan(std::f64::consts::PI * self.bax_l[BAX_FREQ]);
        norm = 1.0 / (1.0 + k / self.bax_l[BAX_RESO] + k * k);
        self.bax_l[BAX_A0] = k * k * norm;
        self.bax_l[BAX_A1] = 2.0 * self.bax_l[BAX_A0];
        self.bax_l[BAX_A2] = self.bax_l[BAX_A0];
        self.bax_l[BAX_B1] = 2.0 * (k * k - 1.0) * norm;
        self.bax_l[BAX_B2] = (1.0 - k / self.bax_l[BAX_RESO] + k * k) * norm;
        let iir_side: f64 = 0.01862 / overallscale;
        let iir_mid: f64 = 0.01102 / overallscale;
        let thresh_sinew_a: f64 = 0.1442 / overallscale;
        let thresh_sinew_b: f64 = 0.0274 / overallscale;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            input_sample_l = f64::sin(
                (input_sample_l * input_gain)
                    .clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2),
            );
            input_sample_r = f64::sin(
                (input_sample_r * input_gain)
                    .clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2),
            );
            let mut treble_sample_l: f64;
            let mut treble_sample_r: f64;
            let mut bass_sample_l: f64;
            let mut bass_sample_r: f64;
            if self.flip {
                treble_sample_l = input_sample_l * self.bax_h[BAX_A0] + self.bax_h[BAX_S_LA1];
                self.bax_h[BAX_S_LA1] = input_sample_l * self.bax_h[BAX_A1]
                    - treble_sample_l * self.bax_h[BAX_B1]
                    + self.bax_h[BAX_S_LA2];
                self.bax_h[BAX_S_LA2] =
                    input_sample_l * self.bax_h[BAX_A2] - treble_sample_l * self.bax_h[BAX_B2];
                treble_sample_l = input_sample_l - treble_sample_l;
                treble_sample_r = input_sample_r * self.bax_h[BAX_A0] + self.bax_h[BAX_S_RA1];
                self.bax_h[BAX_S_RA1] = input_sample_r * self.bax_h[BAX_A1]
                    - treble_sample_r * self.bax_h[BAX_B1]
                    + self.bax_h[BAX_S_RA2];
                self.bax_h[BAX_S_RA2] =
                    input_sample_r * self.bax_h[BAX_A2] - treble_sample_r * self.bax_h[BAX_B2];
                treble_sample_r = input_sample_r - treble_sample_r;
                bass_sample_l = input_sample_l * self.bax_l[BAX_A0] + self.bax_l[BAX_S_LA1];
                self.bax_l[BAX_S_LA1] = input_sample_l * self.bax_l[BAX_A1]
                    - bass_sample_l * self.bax_l[BAX_B1]
                    + self.bax_l[BAX_S_LA2];
                self.bax_l[BAX_S_LA2] =
                    input_sample_l * self.bax_l[BAX_A2] - bass_sample_l * self.bax_l[BAX_B2];
                bass_sample_r = input_sample_r * self.bax_l[BAX_A0] + self.bax_l[BAX_S_RA1];
                self.bax_l[BAX_S_RA1] = input_sample_r * self.bax_l[BAX_A1]
                    - bass_sample_r * self.bax_l[BAX_B1]
                    + self.bax_l[BAX_S_RA2];
                self.bax_l[BAX_S_RA2] =
                    input_sample_r * self.bax_l[BAX_A2] - bass_sample_r * self.bax_l[BAX_B2];
            } else {
                treble_sample_l = input_sample_l * self.bax_h[BAX_A0] + self.bax_h[BAX_S_LB1];
                self.bax_h[BAX_S_LB1] = input_sample_l * self.bax_h[BAX_A1]
                    - treble_sample_l * self.bax_h[BAX_B1]
                    + self.bax_h[BAX_S_LB2];
                self.bax_h[BAX_S_LB2] =
                    input_sample_l * self.bax_h[BAX_A2] - treble_sample_l * self.bax_h[BAX_B2];
                treble_sample_l = input_sample_l - treble_sample_l;
                treble_sample_r = input_sample_r * self.bax_h[BAX_A0] + self.bax_h[BAX_S_RB1];
                self.bax_h[BAX_S_RB1] = input_sample_r * self.bax_h[BAX_A1]
                    - treble_sample_r * self.bax_h[BAX_B1]
                    + self.bax_h[BAX_S_RB2];
                self.bax_h[BAX_S_RB2] =
                    input_sample_r * self.bax_h[BAX_A2] - treble_sample_r * self.bax_h[BAX_B2];
                treble_sample_r = input_sample_r - treble_sample_r;
                bass_sample_l = input_sample_l * self.bax_l[BAX_A0] + self.bax_l[BAX_S_LB1];
                self.bax_l[BAX_S_LB1] = input_sample_l * self.bax_l[BAX_A1]
                    - bass_sample_l * self.bax_l[BAX_B1]
                    + self.bax_l[BAX_S_LB2];
                self.bax_l[BAX_S_LB2] =
                    input_sample_l * self.bax_l[BAX_A2] - bass_sample_l * self.bax_l[BAX_B2];
                bass_sample_r = input_sample_r * self.bax_l[BAX_A0] + self.bax_l[BAX_S_RB1];
                self.bax_l[BAX_S_RB1] = input_sample_r * self.bax_l[BAX_A1]
                    - bass_sample_r * self.bax_l[BAX_B1]
                    + self.bax_l[BAX_S_RB2];
                self.bax_l[BAX_S_RB2] =
                    input_sample_r * self.bax_l[BAX_A2] - bass_sample_r * self.bax_l[BAX_B2];
            }
            treble_sample_l *= treble_gain;
            treble_sample_r *= treble_gain;
            bass_sample_l *= bass_gain;
            bass_sample_r *= bass_gain;
            input_sample_l = bass_sample_l + treble_sample_l;
            input_sample_r = bass_sample_r + treble_sample_r;
            input_sample_l = f64::asin(input_sample_l.clamp(-0.99999, 0.99999));
            input_sample_r = f64::asin(input_sample_r.clamp(-0.99999, 0.99999));
            let mut mid: f64 = input_sample_l + input_sample_r;
            let mut side: f64 = input_sample_l - input_sample_r;
            let mut temp: f64 = side;
            let mut correction: f64;
            if self.flip {
                self.iir_a = self.iir_a * (1.0 - iir_side) + temp * iir_side;
                temp -= self.iir_a;
                correction = self.iir_a;
            } else {
                self.iir_b = self.iir_b * (1.0 - iir_side) + temp * iir_side;
                temp -= self.iir_b;
                correction = self.iir_b;
            }
            self.iir_c = self.iir_c * (1.0 - iir_side) + temp * iir_side;

            correction += self.iir_c * 0.162;
            side -= f64::sin(correction);
            self.iir_d = self.iir_d * (1.0 - iir_mid) + mid * iir_mid;
            mid -= f64::sin(self.iir_d);
            input_sample_l = (mid + side) / 2.0;
            input_sample_r = (mid - side) / 2.0;
            temp = input_sample_l;
            let mut sinew: f64 = thresh_sinew_a * f64::cos(self.last_sinew_al * self.last_sinew_al);
            if input_sample_l - self.last_sinew_al > sinew {
                temp = self.last_sinew_al + sinew;
            }
            if -(input_sample_l - self.last_sinew_al) > sinew {
                temp = self.last_sinew_al - sinew;
            }
            self.last_sinew_al = temp;
            self.last_sinew_al = self.last_sinew_al.clamp(-1.0, 1.0);
            input_sample_l = input_sample_l * 0.5 + self.last_sinew_al * 0.5;
            sinew = thresh_sinew_b * f64::cos(self.last_sinew_bl * self.last_sinew_bl);
            if input_sample_l - self.last_sinew_bl > sinew {
                temp = self.last_sinew_bl + sinew;
            }
            if -(input_sample_l - self.last_sinew_bl) > sinew {
                temp = self.last_sinew_bl - sinew;
            }
            self.last_sinew_bl = temp;
            self.last_sinew_bl = self.last_sinew_bl.clamp(-1.0, 1.0);
            input_sample_l = input_sample_l * 0.5 + self.last_sinew_bl * 0.5;
            temp = input_sample_r;
            sinew = thresh_sinew_a * f64::cos(self.last_sinew_ar * self.last_sinew_ar);
            if input_sample_r - self.last_sinew_ar > sinew {
                temp = self.last_sinew_ar + sinew;
            }
            if -(input_sample_r - self.last_sinew_ar) > sinew {
                temp = self.last_sinew_ar - sinew;
            }
            self.last_sinew_ar = temp;
            self.last_sinew_ar = self.last_sinew_ar.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r * 0.5 + self.last_sinew_ar * 0.5;
            sinew = thresh_sinew_b * f64::cos(self.last_sinew_br * self.last_sinew_br);
            if input_sample_r - self.last_sinew_br > sinew {
                temp = self.last_sinew_br + sinew;
            }
            if -(input_sample_r - self.last_sinew_br) > sinew {
                temp = self.last_sinew_br - sinew;
            }
            self.last_sinew_br = temp;
            self.last_sinew_br = self.last_sinew_br.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r * 0.5 + self.last_sinew_br * 0.5;
            self.flip = !self.flip;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
