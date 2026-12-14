//! Srsly3 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Srsly3",
    "rssrsn",
    &[
        Parameter::new("Center", 0.5),
        Parameter::new("Space", 0.5),
        Parameter::new("Level", 1.0),
        Parameter::new("Q", 0.5),
        Parameter::new("Nonlin", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    biquad_m2: [f64; 9],
    biquad_m7: [f64; 9],
    biquad_m10: [f64; 9],
    biquad_l3: [f64; 9],
    biquad_l7: [f64; 9],
    biquad_r3: [f64; 9],
    biquad_r7: [f64; 9],
    biquad_s3: [f64; 9],
    biquad_s5: [f64; 9],
    noise: crate::noise::Stereo,
}

impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_center, control_space, control_level, control_q, control_nonlin, control_dry_wet] =
            params;
        let mut sample_rate_val: f64 = sample_rate;
        if sample_rate_val < 22000.0 {
            sample_rate_val = 22000.0;
        }
        self.biquad_m2[0] = 2000.0 / sample_rate_val;
        self.biquad_m7[0] = 7000.0 / sample_rate_val;
        self.biquad_m10[0] = 10000.0 / sample_rate_val;
        self.biquad_l3[0] = 3000.0 / sample_rate_val;
        self.biquad_l7[0] = 7000.0 / sample_rate_val;
        self.biquad_r3[0] = 3000.0 / sample_rate_val;
        self.biquad_r7[0] = 7000.0 / sample_rate_val;
        self.biquad_s3[0] = 3000.0 / sample_rate_val;
        self.biquad_s5[0] = 5000.0 / sample_rate_val;
        let focus_m: f64 = 15.0 - f64::from(control_center) * 10.0;
        let focus_s: f64 = 21.0 - f64::from(control_space) * 15.0;
        let q = f64::from(control_q) + 0.25;
        let mut gain_m = f64::from(control_center) * 2.0;
        let mut gain_s = f64::from(control_space) * 2.0;
        if gain_s > 1.0 {
            gain_m /= gain_s;
            gain_s *= gain_s;
        }
        if gain_m > 1.0 {
            gain_m = 1.0;
        }
        self.biquad_m2[1] = focus_m * 0.25 * q;
        self.biquad_m7[1] = focus_m * q;
        self.biquad_m10[1] = focus_m * q;
        self.biquad_s3[1] = focus_m * q;
        self.biquad_s5[1] = focus_m * q;
        self.biquad_l3[1] = focus_s * q;
        self.biquad_l7[1] = focus_s * q;
        self.biquad_r3[1] = focus_s * q;
        self.biquad_r7[1] = focus_s * q;
        let mut k = f64::tan(std::f64::consts::PI * self.biquad_m2[0]);
        let mut norm: f64 = 1.0 / (1.0 + k / self.biquad_m2[1] + k * k);
        self.biquad_m2[2] = k / self.biquad_m2[1] * norm;
        self.biquad_m2[4] = -self.biquad_m2[2];
        self.biquad_m2[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_m2[6] = (1.0 - k / self.biquad_m2[1] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_m7[0]);
        norm = 1.0 / (1.0 + k / self.biquad_m7[1] + k * k);
        self.biquad_m7[2] = k / self.biquad_m7[1] * norm;
        self.biquad_m7[4] = -self.biquad_m7[2];
        self.biquad_m7[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_m7[6] = (1.0 - k / self.biquad_m7[1] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_m10[0]);
        norm = 1.0 / (1.0 + k / self.biquad_m10[1] + k * k);
        self.biquad_m10[2] = k / self.biquad_m10[1] * norm;
        self.biquad_m10[4] = -self.biquad_m10[2];
        self.biquad_m10[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_m10[6] = (1.0 - k / self.biquad_m10[1] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_l3[0]);
        norm = 1.0 / (1.0 + k / self.biquad_l3[1] + k * k);
        self.biquad_l3[2] = k / self.biquad_l3[1] * norm;
        self.biquad_l3[4] = -self.biquad_l3[2];
        self.biquad_l3[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_l3[6] = (1.0 - k / self.biquad_l3[1] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_l7[0]);
        norm = 1.0 / (1.0 + k / self.biquad_l7[1] + k * k);
        self.biquad_l7[2] = k / self.biquad_l7[1] * norm;
        self.biquad_l7[4] = -self.biquad_l7[2];
        self.biquad_l7[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_l7[6] = (1.0 - k / self.biquad_l7[1] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_r3[0]);
        norm = 1.0 / (1.0 + k / self.biquad_r3[1] + k * k);
        self.biquad_r3[2] = k / self.biquad_r3[1] * norm;
        self.biquad_r3[4] = -self.biquad_r3[2];
        self.biquad_r3[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_r3[6] = (1.0 - k / self.biquad_r3[1] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_r7[0]);
        norm = 1.0 / (1.0 + k / self.biquad_r7[1] + k * k);
        self.biquad_r7[2] = k / self.biquad_r7[1] * norm;
        self.biquad_r7[4] = -self.biquad_r7[2];
        self.biquad_r7[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_r7[6] = (1.0 - k / self.biquad_r7[1] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_s3[0]);
        norm = 1.0 / (1.0 + k / self.biquad_s3[1] + k * k);
        self.biquad_s3[2] = k / self.biquad_s3[1] * norm;
        self.biquad_s3[4] = -self.biquad_s3[2];
        self.biquad_s3[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_s3[6] = (1.0 - k / self.biquad_s3[1] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_s5[0]);
        norm = 1.0 / (1.0 + k / self.biquad_s5[1] + k * k);
        self.biquad_s5[2] = k / self.biquad_s5[1] * norm;
        self.biquad_s5[4] = -self.biquad_s5[2];
        self.biquad_s5[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_s5[6] = (1.0 - k / self.biquad_s5[1] + k * k) * norm;
        let depth_m = f64::powf(f64::from(control_center), 2.0) * 2.0;
        let depth_s = f64::powf(f64::from(control_space), 2.0) * 2.0;
        let level = f64::from(control_level);
        let non_lin = f64::powf(f64::from(control_nonlin), 2.0);
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let mut mid: f64 = input_sample_l + input_sample_r;
            let rawmid: f64 = mid * 0.5;
            let mut side: f64 = input_sample_l - input_sample_r;
            let boostside: f64 = side * depth_s;
            let mut dia0 = f64::abs(self.biquad_m2[2] * (1.0 + mid * non_lin));
            if dia0 > 1.0 {
                dia0 = 1.0;
            }
            let mut temp_sample: f64 = mid * dia0 + self.biquad_m2[7];
            self.biquad_m2[7] = -temp_sample * self.biquad_m2[5] + self.biquad_m2[8];
            self.biquad_m2[8] = mid * -dia0 - temp_sample * self.biquad_m2[6];
            let m2_sample: f64 = temp_sample;
            dia0 = f64::abs(self.biquad_m7[2] * (1.0 + mid * non_lin));
            if dia0 > 1.0 {
                dia0 = 1.0;
            }
            temp_sample = mid * dia0 + self.biquad_m7[7];
            self.biquad_m7[7] = -temp_sample * self.biquad_m7[5] + self.biquad_m7[8];
            self.biquad_m7[8] = mid * -dia0 - temp_sample * self.biquad_m7[6];
            let m7_sample: f64 = -temp_sample * 2.0;
            dia0 = f64::abs(self.biquad_m10[2] * (1.0 + mid * non_lin));
            if dia0 > 1.0 {
                dia0 = 1.0;
            }
            temp_sample = mid * dia0 + self.biquad_m10[7];
            self.biquad_m10[7] = -temp_sample * self.biquad_m10[5] + self.biquad_m10[8];
            self.biquad_m10[8] = mid * -dia0 - temp_sample * self.biquad_m10[6];
            let m10_sample: f64 = -temp_sample * 2.0;
            dia0 = f64::abs(self.biquad_s3[2] * (1.0 + side * non_lin));
            if dia0 > 1.0 {
                dia0 = 1.0;
            }
            temp_sample = side * dia0 + self.biquad_s3[7];
            self.biquad_s3[7] = -temp_sample * self.biquad_s3[5] + self.biquad_s3[8];
            self.biquad_s3[8] = side * -dia0 - temp_sample * self.biquad_s3[6];
            let s3_sample: f64 = temp_sample * 2.0;
            dia0 = f64::abs(self.biquad_s5[2] * (1.0 + side * non_lin));
            if dia0 > 1.0 {
                dia0 = 1.0;
            }
            temp_sample = side * dia0 + self.biquad_s5[7];
            self.biquad_s5[7] = -temp_sample * self.biquad_s5[5] + self.biquad_s5[8];
            self.biquad_s5[8] = side * -dia0 - temp_sample * self.biquad_s5[6];
            let s5_sample: f64 = -temp_sample * 5.0;
            mid = (m2_sample + m7_sample + m10_sample) * depth_m;
            side = (s3_sample + s5_sample + boostside) * depth_s;
            let ms_out_sample_l: f64 = (mid + side) / 2.0;
            let ms_out_sample_r: f64 = (mid - side) / 2.0;
            let iso_sample_l: f64 = input_sample_l - rawmid;
            let iso_sample_r: f64 = input_sample_r - rawmid;
            dia0 = f64::abs(self.biquad_l3[2] * (1.0 + iso_sample_l * non_lin));
            if dia0 > 1.0 {
                dia0 = 1.0;
            }
            temp_sample = iso_sample_l * dia0 + self.biquad_l3[7];
            self.biquad_l3[7] = -temp_sample * self.biquad_l3[5] + self.biquad_l3[8];
            self.biquad_l3[8] = iso_sample_l * -dia0 - temp_sample * self.biquad_l3[6];
            let l3_sample: f64 = temp_sample;
            dia0 = f64::abs(self.biquad_r3[2] * (1.0 + iso_sample_r * non_lin));
            if dia0 > 1.0 {
                dia0 = 1.0;
            }
            temp_sample = iso_sample_r * dia0 + self.biquad_r3[7];
            self.biquad_r3[7] = -temp_sample * self.biquad_r3[5] + self.biquad_r3[8];
            self.biquad_r3[8] = iso_sample_r * -dia0 - temp_sample * self.biquad_r3[6];
            let r3_sample: f64 = temp_sample;
            dia0 = f64::abs(self.biquad_l7[2] * (1.0 + iso_sample_l * non_lin));
            if dia0 > 1.0 {
                dia0 = 1.0;
            }
            temp_sample = iso_sample_l * dia0 + self.biquad_l7[7];
            self.biquad_l7[7] = -temp_sample * self.biquad_l7[5] + self.biquad_l7[8];
            self.biquad_l7[8] = iso_sample_l * -dia0 - temp_sample * self.biquad_l7[6];
            let l7_sample: f64 = temp_sample * 3.0;
            dia0 = f64::abs(self.biquad_r7[2] * (1.0 + iso_sample_r * non_lin));
            if dia0 > 1.0 {
                dia0 = 1.0;
            }
            temp_sample = iso_sample_r * dia0 + self.biquad_r7[7];
            self.biquad_r7[7] = -temp_sample * self.biquad_r7[5] + self.biquad_r7[8];
            self.biquad_r7[8] = iso_sample_r * -dia0 - temp_sample * self.biquad_r7[6];
            let r7_sample: f64 = temp_sample * 3.0;
            let processing_l: f64 = ms_out_sample_l + (l3_sample + l7_sample) * depth_s;
            let processing_r: f64 = ms_out_sample_r + (r3_sample + r7_sample) * depth_s;
            mid = input_sample_l + input_sample_r;
            side = input_sample_l - input_sample_r;
            mid *= gain_m;
            side *= gain_s;
            input_sample_l = (mid + side) / 2.0 + processing_l;
            input_sample_r = (mid - side) / 2.0 + processing_r;
            if level < 1.0 {
                input_sample_l *= level;
                input_sample_r *= level;
            }
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
