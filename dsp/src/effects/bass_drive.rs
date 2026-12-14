//! BassDrive · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BassDrive",
    "rsbsdr",
    &[
        Parameter::new("Presnce", 0.5),
        Parameter::new("High", 0.5),
        Parameter::new("Mid", 0.5),
        Parameter::new("Low", 0.5),
        Parameter::new("Drive", 0.5),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    presence_in_al: [f64; 7],
    presence_out_al: [f64; 7],
    high_in_al: [f64; 7],
    high_out_al: [f64; 7],
    mid_in_al: [f64; 7],
    mid_out_al: [f64; 7],
    low_in_al: [f64; 7],
    low_out_al: [f64; 7],
    presence_in_bl: [f64; 7],
    presence_out_bl: [f64; 7],
    high_in_bl: [f64; 7],
    high_out_bl: [f64; 7],
    mid_in_bl: [f64; 7],
    mid_out_bl: [f64; 7],
    low_in_bl: [f64; 7],
    low_out_bl: [f64; 7],
    presence_in_ar: [f64; 7],
    presence_out_ar: [f64; 7],
    high_in_ar: [f64; 7],
    high_out_ar: [f64; 7],
    mid_in_ar: [f64; 7],
    mid_out_ar: [f64; 7],
    low_in_ar: [f64; 7],
    low_out_ar: [f64; 7],
    presence_in_br: [f64; 7],
    presence_out_br: [f64; 7],
    high_in_br: [f64; 7],
    high_out_br: [f64; 7],
    mid_in_br: [f64; 7],
    mid_out_br: [f64; 7],
    low_in_br: [f64; 7],
    low_out_br: [f64; 7],
    flip: bool,
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_presnce, control_high, control_mid, control_low, control_drive] = params;
        let mut sum_l: f64;
        let mut sum_r: f64;
        let presence = f64::powf(f64::from(control_presnce), 5.0) * 8.0;
        let high = f64::powf(f64::from(control_high), 3.0) * 4.0;
        let mid = f64::powf(f64::from(control_mid), 2.0);
        let low = f64::from(control_low) / 4.0;
        let drive = f64::from(control_drive) * 2.0;
        let mut bridgerectifier: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            sum_l = 0.0;
            sum_r = 0.0;
            if self.flip {
                self.presence_in_al[0] = self.presence_in_al[1];
                self.presence_in_al[1] = self.presence_in_al[2];
                self.presence_in_al[2] = self.presence_in_al[3];
                self.presence_in_al[3] = self.presence_in_al[4];
                self.presence_in_al[4] = self.presence_in_al[5];
                self.presence_in_al[5] = self.presence_in_al[6];
                self.presence_in_al[6] = input_sample_l * presence;
                self.presence_out_al[2] = self.presence_out_al[3];
                self.presence_out_al[3] = self.presence_out_al[4];
                self.presence_out_al[4] = self.presence_out_al[5];
                self.presence_out_al[5] = self.presence_out_al[6];
                self.presence_out_al[6] = self.presence_in_al[0]
                    + self.presence_in_al[6]
                    + 1.9152966321 * (self.presence_in_al[1] + self.presence_in_al[5])
                    - (self.presence_in_al[2] + self.presence_in_al[4])
                    - 3.8305932641 * self.presence_in_al[3]
                    + -0.2828214615 * self.presence_out_al[2]
                    + 0.2613069963 * self.presence_out_al[3]
                    + -0.8628193852 * self.presence_out_al[4]
                    + 0.5387164389 * self.presence_out_al[5];
                bridgerectifier = f64::abs(self.presence_out_al[6]);
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if self.presence_out_al[6] > 0.0 {
                    sum_l += bridgerectifier;
                } else {
                    sum_l -= bridgerectifier;
                }
                self.presence_in_ar[0] = self.presence_in_ar[1];
                self.presence_in_ar[1] = self.presence_in_ar[2];
                self.presence_in_ar[2] = self.presence_in_ar[3];
                self.presence_in_ar[3] = self.presence_in_ar[4];
                self.presence_in_ar[4] = self.presence_in_ar[5];
                self.presence_in_ar[5] = self.presence_in_ar[6];
                self.presence_in_ar[6] = input_sample_r * presence;
                self.presence_out_ar[2] = self.presence_out_ar[3];
                self.presence_out_ar[3] = self.presence_out_ar[4];
                self.presence_out_ar[4] = self.presence_out_ar[5];
                self.presence_out_ar[5] = self.presence_out_ar[6];
                self.presence_out_ar[6] = self.presence_in_ar[0]
                    + self.presence_in_ar[6]
                    + 1.9152966321 * (self.presence_in_ar[1] + self.presence_in_ar[5])
                    - (self.presence_in_ar[2] + self.presence_in_ar[4])
                    - 3.8305932641 * self.presence_in_ar[3]
                    + -0.2828214615 * self.presence_out_ar[2]
                    + 0.2613069963 * self.presence_out_ar[3]
                    + -0.8628193852 * self.presence_out_ar[4]
                    + 0.5387164389 * self.presence_out_ar[5];
                bridgerectifier = f64::abs(self.presence_out_ar[6]);
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if self.presence_out_ar[6] > 0.0 {
                    sum_r += bridgerectifier;
                } else {
                    sum_r -= bridgerectifier;
                }
                self.high_in_al[0] = self.high_in_al[1];
                self.high_in_al[1] = self.high_in_al[2];
                self.high_in_al[2] = self.high_in_al[3];
                self.high_in_al[3] = self.high_in_al[4];
                self.high_in_al[4] = self.high_in_al[5];
                self.high_in_al[5] = self.high_in_al[6];
                bridgerectifier = f64::abs(input_sample_l) * high;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if input_sample_l > 0.0 {
                    self.high_in_al[6] = bridgerectifier;
                } else {
                    self.high_in_al[6] = -bridgerectifier;
                }
                self.high_in_al[6] *= high;
                self.high_out_al[2] = self.high_out_al[3];
                self.high_out_al[3] = self.high_out_al[4];
                self.high_out_al[4] = self.high_out_al[5];
                self.high_out_al[5] = self.high_out_al[6];
                self.high_out_al[6] = self.high_in_al[0] + self.high_in_al[6]
                    - 0.5141967433 * (self.high_in_al[1] + self.high_in_al[5])
                    - (self.high_in_al[2] + self.high_in_al[4])
                    + 1.0283934866 * self.high_in_al[3]
                    + -0.2828214615 * self.high_out_al[2]
                    + 1.0195930909 * self.high_out_al[3]
                    + -1.9633013869 * self.high_out_al[4]
                    + 2.1020162751 * self.high_out_al[5];
                bridgerectifier = f64::abs(self.high_out_al[6]);
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if self.high_out_al[6] > 0.0 {
                    sum_l += bridgerectifier;
                } else {
                    sum_l -= bridgerectifier;
                }
                self.high_in_ar[0] = self.high_in_ar[1];
                self.high_in_ar[1] = self.high_in_ar[2];
                self.high_in_ar[2] = self.high_in_ar[3];
                self.high_in_ar[3] = self.high_in_ar[4];
                self.high_in_ar[4] = self.high_in_ar[5];
                self.high_in_ar[5] = self.high_in_ar[6];
                bridgerectifier = f64::abs(input_sample_r) * high;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if input_sample_r > 0.0 {
                    self.high_in_ar[6] = bridgerectifier;
                } else {
                    self.high_in_ar[6] = -bridgerectifier;
                }
                self.high_in_ar[6] *= high;
                self.high_out_ar[2] = self.high_out_ar[3];
                self.high_out_ar[3] = self.high_out_ar[4];
                self.high_out_ar[4] = self.high_out_ar[5];
                self.high_out_ar[5] = self.high_out_ar[6];
                self.high_out_ar[6] = self.high_in_ar[0] + self.high_in_ar[6]
                    - 0.5141967433 * (self.high_in_ar[1] + self.high_in_ar[5])
                    - (self.high_in_ar[2] + self.high_in_ar[4])
                    + 1.0283934866 * self.high_in_ar[3]
                    + -0.2828214615 * self.high_out_ar[2]
                    + 1.0195930909 * self.high_out_ar[3]
                    + -1.9633013869 * self.high_out_ar[4]
                    + 2.1020162751 * self.high_out_ar[5];
                bridgerectifier = f64::abs(self.high_out_ar[6]);
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if self.high_out_ar[6] > 0.0 {
                    sum_r += bridgerectifier;
                } else {
                    sum_r -= bridgerectifier;
                }
                self.mid_in_al[0] = self.mid_in_al[1];
                self.mid_in_al[1] = self.mid_in_al[2];
                self.mid_in_al[2] = self.mid_in_al[3];
                self.mid_in_al[3] = self.mid_in_al[4];
                self.mid_in_al[4] = self.mid_in_al[5];
                self.mid_in_al[5] = self.mid_in_al[6];
                bridgerectifier = f64::abs(input_sample_l) * mid;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if input_sample_l > 0.0 {
                    self.mid_in_al[6] = bridgerectifier;
                } else {
                    self.mid_in_al[6] = -bridgerectifier;
                }
                self.mid_in_al[6] *= mid;
                self.mid_out_al[2] = self.mid_out_al[3];
                self.mid_out_al[3] = self.mid_out_al[4];
                self.mid_out_al[4] = self.mid_out_al[5];
                self.mid_out_al[5] = self.mid_out_al[6];
                self.mid_out_al[6] = self.mid_in_al[0] + self.mid_in_al[6]
                    - 1.179025779 * (self.mid_in_al[1] + self.mid_in_al[5])
                    - (self.mid_in_al[2] + self.mid_in_al[4])
                    + 2.358051558 * self.mid_in_al[3]
                    + -0.6292082828 * self.mid_out_al[2]
                    + 2.7785843605 * self.mid_out_al[3]
                    + -4.6638295236 * self.mid_out_al[4]
                    + 3.5142515802 * self.mid_out_al[5];
                sum_l += self.mid_out_al[6];
                self.mid_in_ar[0] = self.mid_in_ar[1];
                self.mid_in_ar[1] = self.mid_in_ar[2];
                self.mid_in_ar[2] = self.mid_in_ar[3];
                self.mid_in_ar[3] = self.mid_in_ar[4];
                self.mid_in_ar[4] = self.mid_in_ar[5];
                self.mid_in_ar[5] = self.mid_in_ar[6];
                bridgerectifier = f64::abs(input_sample_r) * mid;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if input_sample_r > 0.0 {
                    self.mid_in_ar[6] = bridgerectifier;
                } else {
                    self.mid_in_ar[6] = -bridgerectifier;
                }
                self.mid_in_ar[6] *= mid;
                self.mid_out_ar[2] = self.mid_out_ar[3];
                self.mid_out_ar[3] = self.mid_out_ar[4];
                self.mid_out_ar[4] = self.mid_out_ar[5];
                self.mid_out_ar[5] = self.mid_out_ar[6];
                self.mid_out_ar[6] = self.mid_in_ar[0] + self.mid_in_ar[6]
                    - 1.179025779 * (self.mid_in_ar[1] + self.mid_in_ar[5])
                    - (self.mid_in_ar[2] + self.mid_in_ar[4])
                    + 2.358051558 * self.mid_in_ar[3]
                    + -0.6292082828 * self.mid_out_ar[2]
                    + 2.7785843605 * self.mid_out_ar[3]
                    + -4.6638295236 * self.mid_out_ar[4]
                    + 3.5142515802 * self.mid_out_ar[5];
                sum_r += self.mid_out_ar[6];
                self.low_in_al[0] = self.low_in_al[1];
                self.low_in_al[1] = self.low_in_al[2];
                self.low_in_al[2] = self.low_in_al[3];
                self.low_in_al[3] = self.low_in_al[4];
                self.low_in_al[4] = self.low_in_al[5];
                self.low_in_al[5] = self.low_in_al[6];
                bridgerectifier = f64::abs(input_sample_l) * low;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if input_sample_l > 0.0 {
                    self.low_in_al[6] = bridgerectifier;
                } else {
                    self.low_in_al[6] = -bridgerectifier;
                }
                self.low_in_al[6] *= low;
                self.low_out_al[2] = self.low_out_al[3];
                self.low_out_al[3] = self.low_out_al[4];
                self.low_out_al[4] = self.low_out_al[5];
                self.low_out_al[5] = self.low_out_al[6];
                self.low_out_al[6] = self.low_in_al[0] + self.low_in_al[6]
                    - 1.9193504547 * (self.low_in_al[1] + self.low_in_al[5])
                    - (self.low_in_al[2] + self.low_in_al[4])
                    + 3.8387009093 * self.low_in_al[3]
                    + -0.9195964462 * self.low_out_al[2]
                    + 3.7538173833 * self.low_out_al[3]
                    + -5.7487775603 * self.low_out_al[4]
                    + 3.9145559258 * self.low_out_al[5];
                sum_l += self.low_out_al[6];
                self.low_in_ar[0] = self.low_in_ar[1];
                self.low_in_ar[1] = self.low_in_ar[2];
                self.low_in_ar[2] = self.low_in_ar[3];
                self.low_in_ar[3] = self.low_in_ar[4];
                self.low_in_ar[4] = self.low_in_ar[5];
                self.low_in_ar[5] = self.low_in_ar[6];
                bridgerectifier = f64::abs(input_sample_r) * low;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if input_sample_r > 0.0 {
                    self.low_in_ar[6] = bridgerectifier;
                } else {
                    self.low_in_ar[6] = -bridgerectifier;
                }
                self.low_in_ar[6] *= low;
                self.low_out_ar[2] = self.low_out_ar[3];
                self.low_out_ar[3] = self.low_out_ar[4];
                self.low_out_ar[4] = self.low_out_ar[5];
                self.low_out_ar[5] = self.low_out_ar[6];
                self.low_out_ar[6] = self.low_in_ar[0] + self.low_in_ar[6]
                    - 1.9193504547 * (self.low_in_ar[1] + self.low_in_ar[5])
                    - (self.low_in_ar[2] + self.low_in_ar[4])
                    + 3.8387009093 * self.low_in_ar[3]
                    + -0.9195964462 * self.low_out_ar[2]
                    + 3.7538173833 * self.low_out_ar[3]
                    + -5.7487775603 * self.low_out_ar[4]
                    + 3.9145559258 * self.low_out_ar[5];
                sum_r += self.low_out_ar[6];
            } else {
                self.presence_in_bl[0] = self.presence_in_bl[1];
                self.presence_in_bl[1] = self.presence_in_bl[2];
                self.presence_in_bl[2] = self.presence_in_bl[3];
                self.presence_in_bl[3] = self.presence_in_bl[4];
                self.presence_in_bl[4] = self.presence_in_bl[5];
                self.presence_in_bl[5] = self.presence_in_bl[6];
                self.presence_in_bl[6] = input_sample_l * presence;
                self.presence_out_bl[2] = self.presence_out_bl[3];
                self.presence_out_bl[3] = self.presence_out_bl[4];
                self.presence_out_bl[4] = self.presence_out_bl[5];
                self.presence_out_bl[5] = self.presence_out_bl[6];
                self.presence_out_bl[6] = self.presence_in_bl[0]
                    + self.presence_in_bl[6]
                    + 1.9152966321 * (self.presence_in_bl[1] + self.presence_in_bl[5])
                    - (self.presence_in_bl[2] + self.presence_in_bl[4])
                    - 3.8305932641 * self.presence_in_bl[3]
                    + -0.2828214615 * self.presence_out_bl[2]
                    + 0.2613069963 * self.presence_out_bl[3]
                    + -0.8628193852 * self.presence_out_bl[4]
                    + 0.5387164389 * self.presence_out_bl[5];
                bridgerectifier = f64::abs(self.presence_out_bl[6]);
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if self.presence_out_bl[6] > 0.0 {
                    sum_l += bridgerectifier;
                } else {
                    sum_l -= bridgerectifier;
                }
                self.presence_in_br[0] = self.presence_in_br[1];
                self.presence_in_br[1] = self.presence_in_br[2];
                self.presence_in_br[2] = self.presence_in_br[3];
                self.presence_in_br[3] = self.presence_in_br[4];
                self.presence_in_br[4] = self.presence_in_br[5];
                self.presence_in_br[5] = self.presence_in_br[6];
                self.presence_in_br[6] = input_sample_r * presence;
                self.presence_out_br[2] = self.presence_out_br[3];
                self.presence_out_br[3] = self.presence_out_br[4];
                self.presence_out_br[4] = self.presence_out_br[5];
                self.presence_out_br[5] = self.presence_out_br[6];
                self.presence_out_br[6] = self.presence_in_br[0]
                    + self.presence_in_br[6]
                    + 1.9152966321 * (self.presence_in_br[1] + self.presence_in_br[5])
                    - (self.presence_in_br[2] + self.presence_in_br[4])
                    - 3.8305932641 * self.presence_in_br[3]
                    + -0.2828214615 * self.presence_out_br[2]
                    + 0.2613069963 * self.presence_out_br[3]
                    + -0.8628193852 * self.presence_out_br[4]
                    + 0.5387164389 * self.presence_out_br[5];
                bridgerectifier = f64::abs(self.presence_out_br[6]);
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if self.presence_out_br[6] > 0.0 {
                    sum_r += bridgerectifier;
                } else {
                    sum_r -= bridgerectifier;
                }
                self.high_in_bl[0] = self.high_in_bl[1];
                self.high_in_bl[1] = self.high_in_bl[2];
                self.high_in_bl[2] = self.high_in_bl[3];
                self.high_in_bl[3] = self.high_in_bl[4];
                self.high_in_bl[4] = self.high_in_bl[5];
                self.high_in_bl[5] = self.high_in_bl[6];
                bridgerectifier = f64::abs(input_sample_l) * high;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if input_sample_l > 0.0 {
                    self.high_in_bl[6] = bridgerectifier;
                } else {
                    self.high_in_bl[6] = -bridgerectifier;
                }
                self.high_in_bl[6] *= high;
                self.high_out_bl[2] = self.high_out_bl[3];
                self.high_out_bl[3] = self.high_out_bl[4];
                self.high_out_bl[4] = self.high_out_bl[5];
                self.high_out_bl[5] = self.high_out_bl[6];
                self.high_out_bl[6] = self.high_in_bl[0] + self.high_in_bl[6]
                    - 0.5141967433 * (self.high_in_bl[1] + self.high_in_bl[5])
                    - (self.high_in_bl[2] + self.high_in_bl[4])
                    + 1.0283934866 * self.high_in_bl[3]
                    + -0.2828214615 * self.high_out_bl[2]
                    + 1.0195930909 * self.high_out_bl[3]
                    + -1.9633013869 * self.high_out_bl[4]
                    + 2.1020162751 * self.high_out_bl[5];
                bridgerectifier = f64::abs(self.high_out_bl[6]);
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if self.high_out_bl[6] > 0.0 {
                    sum_l += bridgerectifier;
                } else {
                    sum_l -= bridgerectifier;
                }
                self.high_in_br[0] = self.high_in_br[1];
                self.high_in_br[1] = self.high_in_br[2];
                self.high_in_br[2] = self.high_in_br[3];
                self.high_in_br[3] = self.high_in_br[4];
                self.high_in_br[4] = self.high_in_br[5];
                self.high_in_br[5] = self.high_in_br[6];
                bridgerectifier = f64::abs(input_sample_r) * high;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if input_sample_r > 0.0 {
                    self.high_in_br[6] = bridgerectifier;
                } else {
                    self.high_in_br[6] = -bridgerectifier;
                }
                self.high_in_br[6] *= high;
                self.high_out_br[2] = self.high_out_br[3];
                self.high_out_br[3] = self.high_out_br[4];
                self.high_out_br[4] = self.high_out_br[5];
                self.high_out_br[5] = self.high_out_br[6];
                self.high_out_br[6] = self.high_in_br[0] + self.high_in_br[6]
                    - 0.5141967433 * (self.high_in_br[1] + self.high_in_br[5])
                    - (self.high_in_br[2] + self.high_in_br[4])
                    + 1.0283934866 * self.high_in_br[3]
                    + -0.2828214615 * self.high_out_br[2]
                    + 1.0195930909 * self.high_out_br[3]
                    + -1.9633013869 * self.high_out_br[4]
                    + 2.1020162751 * self.high_out_br[5];
                bridgerectifier = f64::abs(self.high_out_br[6]);
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if self.high_out_br[6] > 0.0 {
                    sum_r += bridgerectifier;
                } else {
                    sum_r -= bridgerectifier;
                }
                self.mid_in_bl[0] = self.mid_in_bl[1];
                self.mid_in_bl[1] = self.mid_in_bl[2];
                self.mid_in_bl[2] = self.mid_in_bl[3];
                self.mid_in_bl[3] = self.mid_in_bl[4];
                self.mid_in_bl[4] = self.mid_in_bl[5];
                self.mid_in_bl[5] = self.mid_in_bl[6];
                bridgerectifier = f64::abs(input_sample_l) * mid;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if input_sample_l > 0.0 {
                    self.mid_in_bl[6] = bridgerectifier;
                } else {
                    self.mid_in_bl[6] = -bridgerectifier;
                }
                self.mid_in_bl[6] *= mid;
                self.mid_out_bl[2] = self.mid_out_bl[3];
                self.mid_out_bl[3] = self.mid_out_bl[4];
                self.mid_out_bl[4] = self.mid_out_bl[5];
                self.mid_out_bl[5] = self.mid_out_bl[6];
                self.mid_out_bl[6] = self.mid_in_bl[0] + self.mid_in_bl[6]
                    - 1.179025779 * (self.mid_in_bl[1] + self.mid_in_bl[5])
                    - (self.mid_in_bl[2] + self.mid_in_bl[4])
                    + 2.358051558 * self.mid_in_bl[3]
                    + -0.6292082828 * self.mid_out_bl[2]
                    + 2.7785843605 * self.mid_out_bl[3]
                    + -4.6638295236 * self.mid_out_bl[4]
                    + 3.5142515802 * self.mid_out_bl[5];
                sum_l += self.mid_out_bl[6];
                self.mid_in_br[0] = self.mid_in_br[1];
                self.mid_in_br[1] = self.mid_in_br[2];
                self.mid_in_br[2] = self.mid_in_br[3];
                self.mid_in_br[3] = self.mid_in_br[4];
                self.mid_in_br[4] = self.mid_in_br[5];
                self.mid_in_br[5] = self.mid_in_br[6];
                bridgerectifier = f64::abs(input_sample_r) * mid;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if input_sample_r > 0.0 {
                    self.mid_in_br[6] = bridgerectifier;
                } else {
                    self.mid_in_br[6] = -bridgerectifier;
                }
                self.mid_in_br[6] *= mid;
                self.mid_out_br[2] = self.mid_out_br[3];
                self.mid_out_br[3] = self.mid_out_br[4];
                self.mid_out_br[4] = self.mid_out_br[5];
                self.mid_out_br[5] = self.mid_out_br[6];
                self.mid_out_br[6] = self.mid_in_br[0] + self.mid_in_br[6]
                    - 1.179025779 * (self.mid_in_br[1] + self.mid_in_br[5])
                    - (self.mid_in_br[2] + self.mid_in_br[4])
                    + 2.358051558 * self.mid_in_br[3]
                    + -0.6292082828 * self.mid_out_br[2]
                    + 2.7785843605 * self.mid_out_br[3]
                    + -4.6638295236 * self.mid_out_br[4]
                    + 3.5142515802 * self.mid_out_br[5];
                sum_r += self.mid_out_br[6];
                self.low_in_bl[0] = self.low_in_bl[1];
                self.low_in_bl[1] = self.low_in_bl[2];
                self.low_in_bl[2] = self.low_in_bl[3];
                self.low_in_bl[3] = self.low_in_bl[4];
                self.low_in_bl[4] = self.low_in_bl[5];
                self.low_in_bl[5] = self.low_in_bl[6];
                bridgerectifier = f64::abs(input_sample_l) * low;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if input_sample_l > 0.0 {
                    self.low_in_bl[6] = bridgerectifier;
                } else {
                    self.low_in_bl[6] = -bridgerectifier;
                }
                self.low_in_bl[6] *= low;
                self.low_out_bl[2] = self.low_out_bl[3];
                self.low_out_bl[3] = self.low_out_bl[4];
                self.low_out_bl[4] = self.low_out_bl[5];
                self.low_out_bl[5] = self.low_out_bl[6];
                self.low_out_bl[6] = self.low_in_bl[0] + self.low_in_bl[6]
                    - 1.9193504547 * (self.low_in_bl[1] + self.low_in_bl[5])
                    - (self.low_in_bl[2] + self.low_in_bl[4])
                    + 3.8387009093 * self.low_in_bl[3]
                    + -0.9195964462 * self.low_out_bl[2]
                    + 3.7538173833 * self.low_out_bl[3]
                    + -5.7487775603 * self.low_out_bl[4]
                    + 3.9145559258 * self.low_out_bl[5];
                sum_l += self.low_out_bl[6];
                self.low_in_br[0] = self.low_in_br[1];
                self.low_in_br[1] = self.low_in_br[2];
                self.low_in_br[2] = self.low_in_br[3];
                self.low_in_br[3] = self.low_in_br[4];
                self.low_in_br[4] = self.low_in_br[5];
                self.low_in_br[5] = self.low_in_br[6];
                bridgerectifier = f64::abs(input_sample_r) * low;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if input_sample_r > 0.0 {
                    self.low_in_br[6] = bridgerectifier;
                } else {
                    self.low_in_br[6] = -bridgerectifier;
                }
                self.low_in_br[6] *= low;
                self.low_out_br[2] = self.low_out_br[3];
                self.low_out_br[3] = self.low_out_br[4];
                self.low_out_br[4] = self.low_out_br[5];
                self.low_out_br[5] = self.low_out_br[6];
                self.low_out_br[6] = self.low_in_br[0] + self.low_in_br[6]
                    - 1.9193504547 * (self.low_in_br[1] + self.low_in_br[5])
                    - (self.low_in_br[2] + self.low_in_br[4])
                    + 3.8387009093 * self.low_in_br[3]
                    + -0.9195964462 * self.low_out_br[2]
                    + 3.7538173833 * self.low_out_br[3]
                    + -5.7487775603 * self.low_out_br[4]
                    + 3.9145559258 * self.low_out_br[5];
                sum_r += self.low_out_br[6];
            }
            input_sample_l = f64::abs(sum_l) * drive;
            if input_sample_l > 1.57079633 {
                input_sample_l = 1.57079633;
            }
            input_sample_l = f64::sin(input_sample_l);
            if sum_l < 0.0 {
                input_sample_l = -input_sample_l;
            }
            input_sample_r = f64::abs(sum_r) * drive;
            if input_sample_r > 1.57079633 {
                input_sample_r = 1.57079633;
            }
            input_sample_r = f64::sin(input_sample_r);
            if sum_r < 0.0 {
                input_sample_r = -input_sample_r;
            }
            self.flip = !self.flip;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
