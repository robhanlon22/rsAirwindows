//! Weave · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Weave",
    "rsweav",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("Smooth", 0.5),
        Parameter::new("Output", 1.0),
    ],
);

const BEZIER_INPUT_A: usize = 0;
const BEZIER_INPUT_B: usize = 1;
const BEZIER_INPUT_C: usize = 2;
const BEZIER_INPUT_OUT: usize = 3;
const BEZIER_OUTPUT_A: usize = 4;
const BEZIER_OUTPUT_B: usize = 5;
const BEZIER_OUTPUT_C: usize = 6;
const BEZIER_OUTPUT_OUT: usize = 7;
const BEZIER_CYCLE: usize = 8;
const BIP_DV_LA: usize = 0;
const BIP_DV_LB: usize = 1;
const BIP_DV_LC: usize = 2;
const BIP_DV_LD: usize = 3;
const BIP_PV_LA: usize = 4;
const BIP_PV_LB: usize = 5;
const BIP_PV_LC: usize = 6;
const BIP_PV_LD: usize = 7;
const BIP_DV_RA: usize = 8;
const BIP_DV_RB: usize = 9;
const BIP_DV_RC: usize = 10;
const BIP_DV_RD: usize = 11;
const BIP_PV_RA: usize = 12;
const BIP_PV_RB: usize = 13;
const BIP_PV_RC: usize = 14;
const BIP_PV_RD: usize = 15;
#[derive(Debug, Default)]
struct State {
    bezier: [f64; 9],
    bip: [f64; 16],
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
        let &[control_input, control_smooth, control_output] = params;
        let overallscale = crate::math::scale(sample_rate);
        let input = f64::from(control_input);
        let mut bezier_rez: f64 = f64::max(
            f64::powf((1.0 - f64::from(control_smooth)) * 0.25, 3.0) / overallscale,
            1e-05,
        );
        let mut stepped: i32 = 999999;
        if bezier_rez > 1e-06 {
            stepped = (1.0 / bezier_rez) as i32;
        }
        bezier_rez = 0.99999999 / f64::from(stepped);
        let bezier_trim: f64 = 1.0 - bezier_rez * (f64::from(stepped) / (f64::from(stepped) + 1.0));
        let output = f64::from(control_output);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            self.bezier[BEZIER_CYCLE] += bezier_rez;
            if self.bezier[BEZIER_CYCLE] > bezier_trim {
                self.bezier[BEZIER_CYCLE] = 0.0;
                self.bezier[BEZIER_INPUT_C] = self.bezier[BEZIER_INPUT_B];
                self.bezier[BEZIER_INPUT_B] = self.bezier[BEZIER_INPUT_A];
                self.bezier[BEZIER_OUTPUT_C] = self.bezier[BEZIER_OUTPUT_B];
                self.bezier[BEZIER_OUTPUT_B] = self.bezier[BEZIER_OUTPUT_A];
                self.bezier[BEZIER_INPUT_A] = input * 10.0;
                self.bezier[BEZIER_OUTPUT_A] = output;
            }
            let lerp: f64 = self.bezier[BEZIER_CYCLE];
            self.bezier[BEZIER_INPUT_OUT] = (self.bezier[BEZIER_INPUT_B]
                + self.bezier[BEZIER_INPUT_C] * (1.0 - lerp) * (1.0 - lerp)
                + self.bezier[BEZIER_INPUT_B] * 2.0 * (1.0 - lerp) * lerp
                + self.bezier[BEZIER_INPUT_A] * lerp * lerp)
                * 0.5;
            self.bezier[BEZIER_OUTPUT_OUT] = (self.bezier[BEZIER_OUTPUT_B]
                + self.bezier[BEZIER_OUTPUT_C] * (1.0 - lerp) * (1.0 - lerp)
                + self.bezier[BEZIER_OUTPUT_B] * 2.0 * (1.0 - lerp) * lerp
                + self.bezier[BEZIER_OUTPUT_A] * lerp * lerp)
                * 0.5;
            input_sample_l *= self.bezier[BEZIER_INPUT_OUT];
            let mut bip_delta: f64 = input_sample_l;
            if input_sample_l != 0.0 {
                input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                input_sample_l *= 1.27;
                let weave = f64::sqrt(f64::abs(input_sample_l));
                let mut spiral: f64 = input_sample_l * weave;
                let mut x_: f64 = spiral;
                x_ *= x_;
                let mut temp: f64 = spiral * x_;
                spiral -= temp * 0.16666666666666666;
                temp *= x_;
                spiral += temp * 0.008333333333333333;
                temp *= x_;
                spiral -= temp * 0.0001984126984126984;
                temp *= x_;
                spiral += temp * 2.7557319223985893e-06;
                temp *= x_;
                spiral -= temp * 2.505210838544172e-08;
                temp *= x_;
                spiral += temp * 1.6059043836821613e-10;
                temp *= x_;
                spiral -= temp * 7.647163731819816e-13;
                temp *= x_;
                spiral += temp * 2.8114572543455206e-15;
                temp *= x_;
                spiral -= temp * 8.22063524662433e-18;
                temp *= x_;
                spiral += temp * 1.957294106339126e-20;
                input_sample_l = spiral / weave;
            }
            self.bip[BIP_DV_LA] = bip_delta - input_sample_l;
            self.bip[BIP_DV_LB] = self.bip[BIP_PV_LA] - self.bip[BIP_DV_LA];
            self.bip[BIP_PV_LA] = self.bip[BIP_DV_LA];
            self.bip[BIP_DV_LC] = self.bip[BIP_PV_LB] - self.bip[BIP_DV_LB];
            self.bip[BIP_PV_LB] = self.bip[BIP_DV_LB];
            self.bip[BIP_DV_LD] = self.bip[BIP_PV_LC] - self.bip[BIP_DV_LC];
            self.bip[BIP_PV_LC] = self.bip[BIP_DV_LC];
            let mut bip_dv_e: f64 = self.bip[BIP_PV_LD] - self.bip[BIP_DV_LD];
            self.bip[BIP_PV_LD] = self.bip[BIP_DV_LD];
            input_sample_l *= 1.0
                + f64::abs(self.bip[BIP_DV_LC]) * 0.0618
                + f64::abs(self.bip[BIP_DV_LD]) * -0.05982
                + f64::abs(bip_dv_e) * 0.0206;
            input_sample_l *= self.bezier[BEZIER_OUTPUT_OUT];
            input_sample_r *= self.bezier[BEZIER_INPUT_OUT];
            bip_delta = input_sample_r;
            if input_sample_r != 0.0 {
                input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                input_sample_r *= 1.27;
                let weave = f64::sqrt(f64::abs(input_sample_r));
                let mut spiral: f64 = input_sample_r * weave;
                let mut x_: f64 = spiral;
                x_ *= x_;
                let mut temp: f64 = spiral * x_;
                spiral -= temp * 0.16666666666666666;
                temp *= x_;
                spiral += temp * 0.008333333333333333;
                temp *= x_;
                spiral -= temp * 0.0001984126984126984;
                temp *= x_;
                spiral += temp * 2.7557319223985893e-06;
                temp *= x_;
                spiral -= temp * 2.505210838544172e-08;
                temp *= x_;
                spiral += temp * 1.6059043836821613e-10;
                temp *= x_;
                spiral -= temp * 7.647163731819816e-13;
                temp *= x_;
                spiral += temp * 2.8114572543455206e-15;
                temp *= x_;
                spiral -= temp * 8.22063524662433e-18;
                temp *= x_;
                spiral += temp * 1.957294106339126e-20;
                input_sample_r = spiral / weave;
            }
            self.bip[BIP_DV_RA] = bip_delta - input_sample_r;
            self.bip[BIP_DV_RB] = self.bip[BIP_PV_RA] - self.bip[BIP_DV_RA];
            self.bip[BIP_PV_RA] = self.bip[BIP_DV_RA];
            self.bip[BIP_DV_RC] = self.bip[BIP_PV_RB] - self.bip[BIP_DV_RB];
            self.bip[BIP_PV_RB] = self.bip[BIP_DV_RB];
            self.bip[BIP_DV_RD] = self.bip[BIP_PV_RC] - self.bip[BIP_DV_RC];
            self.bip[BIP_PV_RC] = self.bip[BIP_DV_RC];
            bip_dv_e = self.bip[BIP_PV_RD] - self.bip[BIP_DV_RD];
            self.bip[BIP_PV_RD] = self.bip[BIP_DV_RD];
            input_sample_r *= 1.0
                + f64::abs(self.bip[BIP_DV_RC]) * 0.0618
                + f64::abs(self.bip[BIP_DV_RD]) * -0.05982
                + f64::abs(bip_dv_e) * 0.0206;
            input_sample_r *= self.bezier[BEZIER_OUTPUT_OUT];
            [*left_sample, *right_sample] = self
                .noise
                .output_decorrelated([input_sample_l, input_sample_r], precision);
        }
    }
}
