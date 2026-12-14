//! DitherFloat · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DitherFloat",
    "rsdthf",
    &[
        Parameter::new("Offset", 0.0).curve(|x| (x * 32.0).trunc()),
        Parameter::new("Dither", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_offset, control_dither] = params;
        let float_offset: i32 = (control_offset * 32.0f32) as i32;
        let blend = f64::from(control_dither);
        let mut gain: f64 = 0.0;
        match float_offset {
            0 => {
                gain = 1.0;
            }
            1 => {
                gain = 2.0;
            }
            2 => {
                gain = 4.0;
            }
            3 => {
                gain = 8.0;
            }
            4 => {
                gain = 16.0;
            }
            5 => {
                gain = 32.0;
            }
            6 => {
                gain = 64.0;
            }
            7 => {
                gain = 128.0;
            }
            8 => {
                gain = 256.0;
            }
            9 => {
                gain = 512.0;
            }
            10 => {
                gain = 1024.0;
            }
            11 => {
                gain = 2048.0;
            }
            12 => {
                gain = 4096.0;
            }
            13 => {
                gain = 8192.0;
            }
            14 => {
                gain = 16384.0;
            }
            15 => {
                gain = 32768.0;
            }
            16 => {
                gain = 65536.0;
            }
            17 => {
                gain = 131072.0;
            }
            18 => {
                gain = 262144.0;
            }
            19 => {
                gain = 524288.0;
            }
            20 => {
                gain = 1048576.0;
            }
            21 => {
                gain = 2097152.0;
            }
            22 => {
                gain = 4194304.0;
            }
            23 => {
                gain = 8388608.0;
            }
            24 => {
                gain = 16777216.0;
            }
            25 => {
                gain = 33554432.0;
            }
            26 => {
                gain = 67108864.0;
            }
            27 => {
                gain = 134217728.0;
            }
            28 => {
                gain = 268435456.0;
            }
            29 => {
                gain = 536870912.0;
            }
            30 => {
                gain = 1073741824.0;
            }
            31 => {
                gain = 2147483648.0;
            }
            32 => {
                gain = 4294967296.0;
            }
            _ => {}
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let mut input_sample_l: f64 = *left_sample + (gain - 1.0);
            let mut input_sample_r: f64 = *right_sample + (gain - 1.0);
            let mut expon: i32;
            expon = crate::noise::exponent(f64::from(input_sample_l as f32));
            crate::noise::xorshift(&mut self.noise.left);
            input_sample_l += f64::from(self.noise.left)
                * 3.4e-36
                * f64::powf(2.0, f64::from(expon + 62))
                * blend;
            expon = crate::noise::exponent(f64::from(input_sample_r as f32));
            crate::noise::xorshift(&mut self.noise.right);
            input_sample_r += f64::from(self.noise.right)
                * 3.4e-36
                * f64::powf(2.0, f64::from(expon + 62))
                * blend;
            input_sample_l = f64::from(input_sample_l as f32);
            input_sample_r = f64::from(input_sample_r as f32);
            *left_sample = input_sample_l - (gain - 1.0);
            *right_sample = input_sample_r - (gain - 1.0);
        }
    }
}
