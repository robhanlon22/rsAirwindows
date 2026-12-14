//! AngleEQ · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "AngleEQ",
    "rsange",
    &[
        Parameter::new("High", 0.5),
        Parameter::new("Mid", 0.4),
        Parameter::new("Low", 0.5),
        Parameter::new("HiFreq", 0.8),
        Parameter::new("MHiFreq", 0.8),
        Parameter::new("MLoFreq", 0.2),
        Parameter::new("LoFreq", 0.2),
        Parameter::new("Inv/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    iir_h_position_l: [f64; 37],
    iir_h_angle_l: [f64; 37],
    iir_mh_position_l: [f64; 37],
    iir_mh_angle_l: [f64; 37],
    iir_ml_position_l: [f64; 37],
    iir_ml_angle_l: [f64; 37],
    iir_l_position_l: [f64; 37],
    iir_l_angle_l: [f64; 37],
    iir_h_position_r: [f64; 37],
    iir_h_angle_r: [f64; 37],
    iir_mh_position_r: [f64; 37],
    iir_mh_angle_r: [f64; 37],
    iir_ml_position_r: [f64; 37],
    iir_ml_angle_r: [f64; 37],
    iir_l_position_r: [f64; 37],
    iir_l_angle_r: [f64; 37],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            iir_h_position_l: [0.0; 37],
            iir_h_angle_l: [0.0; 37],
            iir_mh_position_l: [0.0; 37],
            iir_mh_angle_l: [0.0; 37],
            iir_ml_position_l: [0.0; 37],
            iir_ml_angle_l: [0.0; 37],
            iir_l_position_l: [0.0; 37],
            iir_l_angle_l: [0.0; 37],
            iir_h_position_r: [0.0; 37],
            iir_h_angle_r: [0.0; 37],
            iir_mh_position_r: [0.0; 37],
            iir_mh_angle_r: [0.0; 37],
            iir_ml_position_r: [0.0; 37],
            iir_ml_angle_r: [0.0; 37],
            iir_l_position_r: [0.0; 37],
            iir_l_angle_r: [0.0; 37],
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<8> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 8],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_high, control_mid, control_low, control_hi_freq, control_m_hi_freq, control_m_lo_freq, control_lo_freq, control_inv_wet] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let high_vol = f64::powf(f64::from(control_high) * 2.0, 2.0);
        let mid_vol = f64::powf(f64::from(control_mid) * 2.0, 2.0);
        let low_vol = f64::powf(f64::from(control_low) * 2.0, 2.0);
        let h_freq = f64::powf(f64::from(control_hi_freq), overallscale);
        let mh_freq = f64::powf(f64::from(control_m_hi_freq), overallscale);
        let ml_freq = f64::powf(f64::from(control_m_lo_freq), overallscale + 3.0);
        let l_freq = f64::powf(f64::from(control_lo_freq), overallscale + 3.0);
        let mut dry: f64 = 2.0 - f64::from(control_inv_wet) * 2.0;
        if dry > 1.0 {
            dry = 1.0;
        }
        let wet = f64::from(control_inv_wet) * 2.0 - 1.0;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let mut mid_sample_l: f64 = input_sample_l;
            let mut mid_sample_r: f64 = input_sample_r;
            let mut high_sample_l: f64 = input_sample_l;
            let mut high_sample_r: f64 = input_sample_r;
            {
                let mut count: i32 = 0;
                while f64::from(count) < 3.0 + h_freq * 32.0 {
                    self.iir_h_angle_l[count as usize] = self.iir_h_angle_l[count as usize]
                        * (1.0 - h_freq)
                        + (input_sample_l - self.iir_h_position_l[count as usize]) * h_freq;
                    input_sample_l = (self.iir_h_position_l[count as usize]
                        + self.iir_h_angle_l[count as usize] * h_freq)
                        * (1.0 - h_freq)
                        + input_sample_l * h_freq;
                    self.iir_h_position_l[count as usize] = (self.iir_h_position_l[count as usize]
                        + self.iir_h_angle_l[count as usize] * h_freq)
                        * (1.0 - h_freq)
                        + input_sample_l * h_freq;
                    high_sample_l -= input_sample_l * (1.0 / (3.0 + h_freq * 32.0));
                    self.iir_h_angle_r[count as usize] = self.iir_h_angle_r[count as usize]
                        * (1.0 - h_freq)
                        + (input_sample_r - self.iir_h_position_r[count as usize]) * h_freq;
                    input_sample_r = (self.iir_h_position_r[count as usize]
                        + self.iir_h_angle_r[count as usize] * h_freq)
                        * (1.0 - h_freq)
                        + input_sample_r * h_freq;
                    self.iir_h_position_r[count as usize] = (self.iir_h_position_r[count as usize]
                        + self.iir_h_angle_r[count as usize] * h_freq)
                        * (1.0 - h_freq)
                        + input_sample_r * h_freq;
                    high_sample_r -= input_sample_r * (1.0 / (3.0 + h_freq * 32.0));
                    count += 1;
                }
            }
            input_sample_l = mid_sample_l;
            input_sample_r = mid_sample_r;
            {
                let mut count: i32 = 0;
                while f64::from(count) < 3.0 + ml_freq * 32.0 {
                    self.iir_mh_angle_l[count as usize] = self.iir_mh_angle_l[count as usize]
                        * (1.0 - ml_freq)
                        + (input_sample_l - self.iir_mh_position_l[count as usize]) * ml_freq;
                    input_sample_l = (self.iir_mh_position_l[count as usize]
                        + self.iir_mh_angle_l[count as usize] * ml_freq)
                        * (1.0 - ml_freq)
                        + input_sample_l * ml_freq;
                    self.iir_mh_position_l[count as usize] = (self.iir_mh_position_l
                        [count as usize]
                        + self.iir_mh_angle_l[count as usize] * ml_freq)
                        * (1.0 - ml_freq)
                        + input_sample_l * ml_freq;
                    mid_sample_l -= input_sample_l * (1.0 / (3.0 + ml_freq * 32.0));
                    self.iir_mh_angle_r[count as usize] = self.iir_mh_angle_r[count as usize]
                        * (1.0 - ml_freq)
                        + (input_sample_r - self.iir_mh_position_r[count as usize]) * ml_freq;
                    input_sample_r = (self.iir_mh_position_r[count as usize]
                        + self.iir_mh_angle_r[count as usize] * ml_freq)
                        * (1.0 - ml_freq)
                        + input_sample_r * ml_freq;
                    self.iir_mh_position_r[count as usize] = (self.iir_mh_position_r
                        [count as usize]
                        + self.iir_mh_angle_r[count as usize] * ml_freq)
                        * (1.0 - ml_freq)
                        + input_sample_r * ml_freq;
                    mid_sample_r -= input_sample_r * (1.0 / (3.0 + ml_freq * 32.0));
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while f64::from(count) < 3.0 + mh_freq * 32.0 {
                    self.iir_ml_angle_l[count as usize] = self.iir_ml_angle_l[count as usize]
                        * (1.0 - mh_freq)
                        + (mid_sample_l - self.iir_ml_position_l[count as usize]) * mh_freq;
                    mid_sample_l = (self.iir_ml_position_l[count as usize]
                        + self.iir_ml_angle_l[count as usize] * mh_freq)
                        * (1.0 - mh_freq)
                        + mid_sample_l * mh_freq;
                    self.iir_ml_position_l[count as usize] = (self.iir_ml_position_l
                        [count as usize]
                        + self.iir_ml_angle_l[count as usize] * mh_freq)
                        * (1.0 - mh_freq)
                        + mid_sample_l * mh_freq;
                    self.iir_ml_angle_r[count as usize] = self.iir_ml_angle_r[count as usize]
                        * (1.0 - mh_freq)
                        + (mid_sample_r - self.iir_ml_position_r[count as usize]) * mh_freq;
                    mid_sample_r = (self.iir_ml_position_r[count as usize]
                        + self.iir_ml_angle_r[count as usize] * mh_freq)
                        * (1.0 - mh_freq)
                        + mid_sample_r * mh_freq;
                    self.iir_ml_position_r[count as usize] = (self.iir_ml_position_r
                        [count as usize]
                        + self.iir_ml_angle_r[count as usize] * mh_freq)
                        * (1.0 - mh_freq)
                        + mid_sample_r * mh_freq;
                    count += 1;
                }
            }
            let mut low_sample_l: f64 = input_sample_l;
            let mut low_sample_r: f64 = input_sample_r;
            {
                let mut count: i32 = 0;
                while f64::from(count) < 3.0 + l_freq * 32.0 {
                    self.iir_l_angle_l[count as usize] = self.iir_l_angle_l[count as usize]
                        * (1.0 - l_freq)
                        + (low_sample_l - self.iir_l_position_l[count as usize]) * l_freq;
                    low_sample_l = (self.iir_l_position_l[count as usize]
                        + self.iir_l_angle_l[count as usize] * l_freq)
                        * (1.0 - l_freq)
                        + low_sample_l * l_freq;
                    self.iir_l_position_l[count as usize] = (self.iir_l_position_l[count as usize]
                        + self.iir_l_angle_l[count as usize] * l_freq)
                        * (1.0 - l_freq)
                        + low_sample_l * l_freq;
                    self.iir_l_angle_r[count as usize] = self.iir_l_angle_r[count as usize]
                        * (1.0 - l_freq)
                        + (low_sample_r - self.iir_l_position_r[count as usize]) * l_freq;
                    low_sample_r = (self.iir_l_position_r[count as usize]
                        + self.iir_l_angle_r[count as usize] * l_freq)
                        * (1.0 - l_freq)
                        + low_sample_r * l_freq;
                    self.iir_l_position_r[count as usize] = (self.iir_l_position_r[count as usize]
                        + self.iir_l_angle_r[count as usize] * l_freq)
                        * (1.0 - l_freq)
                        + low_sample_r * l_freq;
                    count += 1;
                }
            }
            input_sample_l = dry_sample_l * dry
                + (high_sample_l * high_vol + mid_sample_l * mid_vol + low_sample_l * low_vol)
                    * wet;
            input_sample_r = dry_sample_r * dry
                + (high_sample_r * high_vol + mid_sample_r * mid_vol + low_sample_r * low_vol)
                    * wet;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
