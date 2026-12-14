//! DubSub2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DubSub2",
    "rsdbsc",
    &[
        Parameter::new("HeadBmp", 0.5),
        Parameter::new("HeadFrq", 0.5)
            .curve(|x| x * x * 175.0 + 25.0)
            .unit("Hz"),
        Parameter::new("Dry/Wet", 0.5),
    ],
);

const HDB_FREQ: usize = 0;
const HDB_RESO: usize = 1;
const HDB_A0: usize = 2;
const HDB_A1: usize = 3;
const HDB_A2: usize = 4;
const HDB_B1: usize = 5;
const HDB_B2: usize = 6;
const HDB_S_L1: usize = 7;
const HDB_S_L2: usize = 8;
const HDB_S_R1: usize = 9;
const HDB_S_R2: usize = 10;
#[derive(Debug, Default)]
struct State {
    head_bump_l: f64,
    head_bump_r: f64,
    hdb_a: [f64; 11],
    hdb_b: [f64; 11],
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
        let &[control_head_bmp, control_head_frq, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let head_bump_drive = f64::from(control_head_bmp) * 0.1 / overallscale;
        self.hdb_a[HDB_FREQ] =
            (f64::from(control_head_frq * control_head_frq) * 175.0 + 25.0) / sample_rate;
        self.hdb_b[HDB_FREQ] = self.hdb_a[HDB_FREQ] * 0.9375;
        self.hdb_b[HDB_RESO] = {
            self.hdb_a[HDB_RESO] = 0.6180339887498949;
            self.hdb_a[HDB_RESO]
        };
        self.hdb_b[HDB_A1] = {
            self.hdb_a[HDB_A1] = 0.0;
            self.hdb_a[HDB_A1]
        };
        let mut k = f64::tan(std::f64::consts::PI * self.hdb_a[HDB_FREQ]);
        let mut norm: f64 = 1.0 / (1.0 + k / self.hdb_a[HDB_RESO] + k * k);
        self.hdb_a[HDB_A0] = k / self.hdb_a[HDB_RESO] * norm;
        self.hdb_a[HDB_A2] = -self.hdb_a[HDB_A0];
        self.hdb_a[HDB_B1] = 2.0 * (k * k - 1.0) * norm;
        self.hdb_a[HDB_B2] = (1.0 - k / self.hdb_a[HDB_RESO] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.hdb_b[HDB_FREQ]);
        norm = 1.0 / (1.0 + k / self.hdb_b[HDB_RESO] + k * k);
        self.hdb_b[HDB_A0] = k / self.hdb_b[HDB_RESO] * norm;
        self.hdb_b[HDB_A2] = -self.hdb_b[HDB_A0];
        self.hdb_b[HDB_B1] = 2.0 * (k * k - 1.0) * norm;
        self.hdb_b[HDB_B2] = (1.0 - k / self.hdb_b[HDB_RESO] + k * k) * norm;
        let head_wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.head_bump_l += input_sample_l * head_bump_drive;
            self.head_bump_l -= self.head_bump_l
                * self.head_bump_l
                * self.head_bump_l
                * (0.0618 / f64::sqrt(overallscale));
            self.head_bump_r += input_sample_r * head_bump_drive;
            self.head_bump_r -= self.head_bump_r
                * self.head_bump_r
                * self.head_bump_r
                * (0.0618 / f64::sqrt(overallscale));
            let head_biq_sample_l: f64 =
                self.head_bump_l * self.hdb_a[HDB_A0] + self.hdb_a[HDB_S_L1];
            self.hdb_a[HDB_S_L1] = self.head_bump_l * self.hdb_a[HDB_A1]
                - head_biq_sample_l * self.hdb_a[HDB_B1]
                + self.hdb_a[HDB_S_L2];
            self.hdb_a[HDB_S_L2] =
                self.head_bump_l * self.hdb_a[HDB_A2] - head_biq_sample_l * self.hdb_a[HDB_B2];
            let head_bump_sample_l: f64 =
                head_biq_sample_l * self.hdb_b[HDB_A0] + self.hdb_b[HDB_S_L1];
            self.hdb_b[HDB_S_L1] = head_biq_sample_l * self.hdb_b[HDB_A1]
                - head_bump_sample_l * self.hdb_b[HDB_B1]
                + self.hdb_b[HDB_S_L2];
            self.hdb_b[HDB_S_L2] =
                head_biq_sample_l * self.hdb_b[HDB_A2] - head_bump_sample_l * self.hdb_b[HDB_B2];
            let head_biq_sample_r: f64 =
                self.head_bump_r * self.hdb_a[HDB_A0] + self.hdb_a[HDB_S_R1];
            self.hdb_a[HDB_S_R1] = self.head_bump_r * self.hdb_a[HDB_A1]
                - head_biq_sample_r * self.hdb_a[HDB_B1]
                + self.hdb_a[HDB_S_R2];
            self.hdb_a[HDB_S_R2] =
                self.head_bump_r * self.hdb_a[HDB_A2] - head_biq_sample_r * self.hdb_a[HDB_B2];
            let head_bump_sample_r: f64 =
                head_biq_sample_r * self.hdb_b[HDB_A0] + self.hdb_b[HDB_S_R1];
            self.hdb_b[HDB_S_R1] = head_biq_sample_r * self.hdb_b[HDB_A1]
                - head_bump_sample_r * self.hdb_b[HDB_B1]
                + self.hdb_b[HDB_S_R2];
            self.hdb_b[HDB_S_R2] =
                head_biq_sample_r * self.hdb_b[HDB_A2] - head_bump_sample_r * self.hdb_b[HDB_B2];
            input_sample_l = head_bump_sample_l * head_wet + dry_sample_l * (1.0 - head_wet);
            input_sample_r = head_bump_sample_r * head_wet + dry_sample_r * (1.0 - head_wet);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
