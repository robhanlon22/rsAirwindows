//! YNotLowpass · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "YNotLowpass",
    "rsyloq",
    &[
        Parameter::new("Gain", 0.1),
        Parameter::new("Freq", 0.5),
        Parameter::new("Reson8", 0.1),
        Parameter::new("ResEdge", 0.1),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

const BIQ_FREQ: usize = 0;
const BIQ_RESO: usize = 1;
const BIQ_A0: usize = 2;
const BIQ_A1: usize = 3;
const BIQ_A2: usize = 4;
const BIQ_B1: usize = 5;
const BIQ_B2: usize = 6;
const BIQ_S_L1: usize = 7;
const BIQ_S_L2: usize = 8;
const BIQ_S_R1: usize = 9;
const BIQ_S_R2: usize = 10;
#[derive(Debug, Default)]
struct State {
    biquad: [f64; 11],
    fix_a: crate::biquad::Stereo,
    fix_b: crate::biquad::Stereo,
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
        let &[control_gain, control_freq, control_reson8, control_res_edge, control_output, control_dry_wet] =
            params;
        let in_trim = f64::from(control_gain) * 10.0;
        self.biquad[BIQ_FREQ] = f64::powf(f64::from(control_freq), 3.0) * 20000.0;
        if self.biquad[BIQ_FREQ] < 15.0 {
            self.biquad[BIQ_FREQ] = 15.0;
        }
        self.biquad[BIQ_FREQ] /= sample_rate;
        self.biquad[BIQ_RESO] = f64::powf(f64::from(control_reson8), 2.0) * 15.0 + 0.5571;
        let mut k = f64::tan(std::f64::consts::PI * self.biquad[BIQ_FREQ]);
        let mut norm: f64 = 1.0 / (1.0 + k / self.biquad[BIQ_RESO] + k * k);
        self.biquad[BIQ_A0] = k * k * norm;
        self.biquad[BIQ_A1] = 2.0 * self.biquad[BIQ_A0];
        self.biquad[BIQ_A2] = self.biquad[BIQ_A0];
        self.biquad[BIQ_B1] = 2.0 * (k * k - 1.0) * norm;
        self.biquad[BIQ_B2] = (1.0 - k / self.biquad[BIQ_RESO] + k * k) * norm;
        let pow_factor = f64::powf(f64::from(control_res_edge) + 0.9, 4.0);
        let out_trim = f64::from(control_output);
        let wet = f64::from(control_dry_wet);
        self.fix_b.freq = 20000.0 / sample_rate;
        self.fix_a.freq = self.fix_b.freq;
        self.fix_b.reso = 0.7071;
        self.fix_a.reso = self.fix_b.reso;
        k = f64::tan(std::f64::consts::PI * self.fix_a.freq);
        norm = 1.0 / (1.0 + k / self.fix_a.reso + k * k);
        self.fix_b.a0 = k * k * norm;
        self.fix_a.a0 = self.fix_b.a0;
        self.fix_b.a1 = 2.0 * self.fix_a.a0;
        self.fix_a.a1 = self.fix_b.a1;
        self.fix_b.a2 = self.fix_a.a0;
        self.fix_a.a2 = self.fix_b.a2;
        self.fix_b.b1 = 2.0 * (k * k - 1.0) * norm;
        self.fix_a.b1 = self.fix_b.b1;
        self.fix_b.b2 = (1.0 - k / self.fix_a.reso + k * k) * norm;
        self.fix_a.b2 = self.fix_b.b2;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l *= in_trim;
            input_sample_r *= in_trim;
            let mut temp: f64 = self.fix_a.left(input_sample_l);
            input_sample_l = temp;
            temp = self.fix_a.right(input_sample_r);
            input_sample_r = temp;
            if input_sample_l > 1.0 {
                input_sample_l = 1.0;
            } else if input_sample_l > 0.0 {
                input_sample_l = 1.0 - f64::powf(1.0 - input_sample_l, pow_factor);
            }
            if input_sample_l < -1.0 {
                input_sample_l = -1.0;
            } else if input_sample_l < 0.0 {
                input_sample_l = -1.0 + f64::powf(1.0 + input_sample_l, pow_factor);
            }
            if input_sample_r > 1.0 {
                input_sample_r = 1.0;
            } else if input_sample_r > 0.0 {
                input_sample_r = 1.0 - f64::powf(1.0 - input_sample_r, pow_factor);
            }
            if input_sample_r < -1.0 {
                input_sample_r = -1.0;
            } else if input_sample_r < 0.0 {
                input_sample_r = -1.0 + f64::powf(1.0 + input_sample_r, pow_factor);
            }
            temp = input_sample_l * self.biquad[BIQ_A0] + self.biquad[BIQ_S_L1];
            self.biquad[BIQ_S_L1] = input_sample_l * self.biquad[BIQ_A1]
                - temp * self.biquad[BIQ_B1]
                + self.biquad[BIQ_S_L2];
            self.biquad[BIQ_S_L2] =
                input_sample_l * self.biquad[BIQ_A2] - temp * self.biquad[BIQ_B2];
            input_sample_l = temp;
            temp = input_sample_r * self.biquad[BIQ_A0] + self.biquad[BIQ_S_R1];
            self.biquad[BIQ_S_R1] = input_sample_r * self.biquad[BIQ_A1]
                - temp * self.biquad[BIQ_B1]
                + self.biquad[BIQ_S_R2];
            self.biquad[BIQ_S_R2] =
                input_sample_r * self.biquad[BIQ_A2] - temp * self.biquad[BIQ_B2];
            input_sample_r = temp;
            if input_sample_l > 1.0 {
                input_sample_l = 1.0;
            } else if input_sample_l > 0.0 {
                input_sample_l = 1.0 - f64::powf(1.0 - input_sample_l, 1.0 / pow_factor);
            }
            if input_sample_l < -1.0 {
                input_sample_l = -1.0;
            } else if input_sample_l < 0.0 {
                input_sample_l = -1.0 + f64::powf(1.0 + input_sample_l, 1.0 / pow_factor);
            }
            if input_sample_r > 1.0 {
                input_sample_r = 1.0;
            } else if input_sample_r > 0.0 {
                input_sample_r = 1.0 - f64::powf(1.0 - input_sample_r, 1.0 / pow_factor);
            }
            if input_sample_r < -1.0 {
                input_sample_r = -1.0;
            } else if input_sample_r < 0.0 {
                input_sample_r = -1.0 + f64::powf(1.0 + input_sample_r, 1.0 / pow_factor);
            }
            input_sample_l *= out_trim;
            input_sample_r *= out_trim;
            temp = self.fix_b.left(input_sample_l);
            input_sample_l = temp;
            temp = self.fix_b.right(input_sample_r);
            input_sample_r = temp;
            if wet < 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
