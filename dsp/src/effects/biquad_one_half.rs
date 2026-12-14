//! BiquadOneHalf · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BiquadOneHalf",
    "rsbiqf",
    &[
        Parameter::new("Type", 0.0).curve(crate::biquad::filter_type),
        Parameter::new("Freq", 0.0).curve(crate::biquad::frequency),
        Parameter::new("Q", 0.0).curve(crate::biquad::resonance),
        Parameter::new("Inv/Wet", 0.0).linear(-1.0, 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    biquad_al: [f64; 9],
    biquad_ar: [f64; 9],
    biquad_bl: [f64; 9],
    biquad_br: [f64; 9],
    flip: bool,
    noise: crate::noise::Stereo,
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_type_val, control_freq, control_q, control_inv_wet] = params;
        let type_val: i32 = crate::biquad::filter_type(f64::from(control_type_val)) as i32;
        self.biquad_al[0] =
            (f64::from(control_freq * control_freq * control_freq) * 0.9999 + 0.0001) * 0.499;
        if self.biquad_al[0] < 0.0001 {
            self.biquad_al[0] = 0.0001;
        }
        self.biquad_al[1] = f64::from(control_q * control_q * control_q) * 29.99 + 0.01;
        if self.biquad_al[1] < 0.0001 {
            self.biquad_al[1] = 0.0001;
        }
        let wet = f64::from(control_inv_wet) * 2.0 - 1.0;
        if type_val == 1 {
            let k = f64::tan(std::f64::consts::PI * self.biquad_al[0]);
            let norm: f64 = 1.0 / (1.0 + k / self.biquad_al[1] + k * k);
            self.biquad_al[2] = k * k * norm;
            self.biquad_al[3] = 2.0 * self.biquad_al[2];
            self.biquad_al[4] = self.biquad_al[2];
            self.biquad_al[5] = 2.0 * (k * k - 1.0) * norm;
            self.biquad_al[6] = (1.0 - k / self.biquad_al[1] + k * k) * norm;
        }
        if type_val == 2 {
            let k = f64::tan(std::f64::consts::PI * self.biquad_al[0]);
            let norm: f64 = 1.0 / (1.0 + k / self.biquad_al[1] + k * k);
            self.biquad_al[2] = norm;
            self.biquad_al[3] = -2.0 * self.biquad_al[2];
            self.biquad_al[4] = self.biquad_al[2];
            self.biquad_al[5] = 2.0 * (k * k - 1.0) * norm;
            self.biquad_al[6] = (1.0 - k / self.biquad_al[1] + k * k) * norm;
        }
        if type_val == 3 {
            let k = f64::tan(std::f64::consts::PI * self.biquad_al[0]);
            let norm: f64 = 1.0 / (1.0 + k / self.biquad_al[1] + k * k);
            self.biquad_al[2] = k / self.biquad_al[1] * norm;
            self.biquad_al[3] = 0.0;
            self.biquad_al[4] = -self.biquad_al[2];
            self.biquad_al[5] = 2.0 * (k * k - 1.0) * norm;
            self.biquad_al[6] = (1.0 - k / self.biquad_al[1] + k * k) * norm;
        }
        if type_val == 4 {
            let k = f64::tan(std::f64::consts::PI * self.biquad_al[0]);
            let norm: f64 = 1.0 / (1.0 + k / self.biquad_al[1] + k * k);
            self.biquad_al[2] = (1.0 + k * k) * norm;
            self.biquad_al[3] = 2.0 * (k * k - 1.0) * norm;
            self.biquad_al[4] = self.biquad_al[2];
            self.biquad_al[5] = self.biquad_al[3];
            self.biquad_al[6] = (1.0 - k / self.biquad_al[1] + k * k) * norm;
        }
        {
            let mut x: i32 = 0;
            while x < 7 {
                self.biquad_ar[x as usize] = {
                    self.biquad_bl[x as usize] = {
                        self.biquad_br[x as usize] = self.biquad_al[x as usize];
                        self.biquad_br[x as usize]
                    };
                    self.biquad_bl[x as usize]
                };
                x += 1;
            }
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l = f64::sin(input_sample_l);
            input_sample_r = f64::sin(input_sample_r);
            let temp_sample_l: f64;
            let temp_sample_r: f64;
            if self.flip {
                temp_sample_l = input_sample_l * self.biquad_al[2] + self.biquad_al[7];
                self.biquad_al[7] = input_sample_l * self.biquad_al[3]
                    - temp_sample_l * self.biquad_al[5]
                    + self.biquad_al[8];
                self.biquad_al[8] =
                    input_sample_l * self.biquad_al[4] - temp_sample_l * self.biquad_al[6];
                input_sample_l = temp_sample_l;
                temp_sample_r = input_sample_r * self.biquad_ar[2] + self.biquad_ar[7];
                self.biquad_ar[7] = input_sample_r * self.biquad_ar[3]
                    - temp_sample_r * self.biquad_ar[5]
                    + self.biquad_ar[8];
                self.biquad_ar[8] =
                    input_sample_r * self.biquad_ar[4] - temp_sample_r * self.biquad_ar[6];
                input_sample_r = temp_sample_r;
            } else {
                temp_sample_l = input_sample_l * self.biquad_bl[2] + self.biquad_bl[7];
                self.biquad_bl[7] = input_sample_l * self.biquad_bl[3]
                    - temp_sample_l * self.biquad_bl[5]
                    + self.biquad_bl[8];
                self.biquad_bl[8] =
                    input_sample_l * self.biquad_bl[4] - temp_sample_l * self.biquad_bl[6];
                input_sample_l = temp_sample_l;
                temp_sample_r = input_sample_r * self.biquad_br[2] + self.biquad_br[7];
                self.biquad_br[7] = input_sample_r * self.biquad_br[3]
                    - temp_sample_r * self.biquad_br[5]
                    + self.biquad_br[8];
                self.biquad_br[8] =
                    input_sample_r * self.biquad_br[4] - temp_sample_r * self.biquad_br[6];
                input_sample_r = temp_sample_r;
            }
            self.flip = !self.flip;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_l = f64::asin(input_sample_l);
            input_sample_r = f64::asin(input_sample_r);
            if wet < 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - f64::abs(wet));
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - f64::abs(wet));
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
