//! Cabs2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Cabs2",
    "rscab2",
    &[
        Parameter::new("Lowpass", 1.0),
        Parameter::new("Hipass", 0.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    iir_h_position_l: [f64; 23],
    iir_h_angle_l: [f64; 23],
    iir_h_position_r: [f64; 23],
    iir_h_angle_r: [f64; 23],
    h_bypass: bool,
    iir_l_position_l: [f64; 15],
    iir_l_angle_l: [f64; 15],
    iir_l_position_r: [f64; 15],
    iir_l_angle_r: [f64; 15],
    l_bypass: bool,
    noise: crate::noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_lowpass, control_hipass] = params;
        let overallscale = crate::math::scale(sample_rate);
        let l_freq = f64::powf(f64::max(f64::from(control_lowpass), 0.002), overallscale);
        let h_freq = f64::powf(f64::from(control_hipass), overallscale + 2.0);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if h_freq > 0.0 {
                let mut low_sample_l: f64 = input_sample_l;
                let mut low_sample_r: f64 = input_sample_r;
                for count in 0i32..21 {
                    self.iir_h_angle_l[count as usize] = self.iir_h_angle_l[count as usize]
                        * (1.0 - h_freq)
                        + (low_sample_l - self.iir_h_position_l[count as usize]) * h_freq;
                    low_sample_l = (self.iir_h_position_l[count as usize]
                        + self.iir_h_angle_l[count as usize] * h_freq)
                        * (1.0 - h_freq)
                        + low_sample_l * h_freq;
                    self.iir_h_position_l[count as usize] = (self.iir_h_position_l[count as usize]
                        + self.iir_h_angle_l[count as usize] * h_freq)
                        * (1.0 - h_freq)
                        + low_sample_l * h_freq;
                    input_sample_l -= low_sample_l * (1.0 / 21.0);
                    self.iir_h_angle_r[count as usize] = self.iir_h_angle_r[count as usize]
                        * (1.0 - h_freq)
                        + (low_sample_r - self.iir_h_position_r[count as usize]) * h_freq;
                    low_sample_r = (self.iir_h_position_r[count as usize]
                        + self.iir_h_angle_r[count as usize] * h_freq)
                        * (1.0 - h_freq)
                        + low_sample_r * h_freq;
                    self.iir_h_position_r[count as usize] = (self.iir_h_position_r[count as usize]
                        + self.iir_h_angle_r[count as usize] * h_freq)
                        * (1.0 - h_freq)
                        + low_sample_r * h_freq;
                    input_sample_r -= low_sample_r * (1.0 / 21.0);
                }
                self.h_bypass = false;
            } else if !self.h_bypass {
                self.h_bypass = true;
                for count in 0i32..22 {
                    self.iir_h_position_l[count as usize] = 0.0;
                    self.iir_h_angle_l[count as usize] = 0.0;
                    self.iir_h_position_r[count as usize] = 0.0;
                    self.iir_h_angle_r[count as usize] = 0.0;
                }
            }
            if l_freq < 1.0 {
                for count in 0i32..13 {
                    self.iir_l_angle_l[count as usize] = self.iir_l_angle_l[count as usize]
                        * (1.0 - l_freq)
                        + (input_sample_l - self.iir_l_position_l[count as usize]) * l_freq;
                    input_sample_l = (self.iir_l_position_l[count as usize]
                        + self.iir_l_angle_l[count as usize] * l_freq)
                        * (1.0 - l_freq)
                        + input_sample_l * l_freq;
                    self.iir_l_position_l[count as usize] = (self.iir_l_position_l[count as usize]
                        + self.iir_l_angle_l[count as usize] * l_freq)
                        * (1.0 - l_freq)
                        + input_sample_l * l_freq;
                    self.iir_l_angle_r[count as usize] = self.iir_l_angle_r[count as usize]
                        * (1.0 - l_freq)
                        + (input_sample_r - self.iir_l_position_r[count as usize]) * l_freq;
                    input_sample_r = (self.iir_l_position_r[count as usize]
                        + self.iir_l_angle_r[count as usize] * l_freq)
                        * (1.0 - l_freq)
                        + input_sample_r * l_freq;
                    self.iir_l_position_r[count as usize] = (self.iir_l_position_r[count as usize]
                        + self.iir_l_angle_r[count as usize] * l_freq)
                        * (1.0 - l_freq)
                        + input_sample_r * l_freq;
                }
                self.l_bypass = false;
            } else if !self.l_bypass {
                self.l_bypass = true;
                for count in 0i32..14 {
                    self.iir_l_position_l[count as usize] = 0.0;
                    self.iir_l_angle_l[count as usize] = 0.0;
                    self.iir_l_position_r[count as usize] = 0.0;
                    self.iir_l_angle_r[count as usize] = 0.0;
                }
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
