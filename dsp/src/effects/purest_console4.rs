//! PurestConsole4 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PurestConsole4",
    "rspc4a",
    &[
        Parameter::new("Cha/Bus", 0.0).unit("mode"),
        Parameter::new("Smooth", 0.5),
        Parameter::new("Pan", 0.5),
        Parameter::new("Fader", 1.0),
    ],
);

const BEZIER_GAIN_L_A: usize = 0;
const BEZIER_GAIN_L_B: usize = 1;
const BEZIER_GAIN_L_C: usize = 2;
const BEZIER_GAIN_L_OUT: usize = 3;
const BEZIER_GAIN_R_A: usize = 4;
const BEZIER_GAIN_R_B: usize = 5;
const BEZIER_GAIN_R_C: usize = 6;
const BEZIER_GAIN_R_OUT: usize = 7;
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

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_cha_bus, control_smooth, control_pan, control_fader] = params;
        let overallscale = crate::math::scale(sample_rate);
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
        let plugin_mode = f64::from(control_cha_bus);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if plugin_mode > 0.5 {
                let dry_l: f64 = input_sample_l;
                input_sample_l = input_sample_l.clamp(-1.1, 1.1);
                let mut x_: f64 = input_sample_l;
                x_ *= x_;
                let mut temp: f64 = input_sample_l * x_;
                input_sample_l += temp * 0.16666666666666666;
                temp *= x_;
                input_sample_l += temp * 0.075;
                temp *= x_;
                input_sample_l += temp * 0.044642857142857144;
                temp *= x_;
                input_sample_l += temp * 0.030381944444444444;
                temp *= x_;
                input_sample_l += temp * 0.022372159090909092;
                temp *= x_;
                input_sample_l += temp * 0.017352764423076924;
                temp *= x_;
                input_sample_l += temp * 0.01396484375;
                temp *= x_;
                input_sample_l += temp * 0.011551800896139705;
                temp *= x_;
                input_sample_l += temp * 0.009761609529194078;
                temp *= x_;
                input_sample_l += temp * 0.008390335809616815;
                self.bip[BIP_DV_LA] = dry_l - input_sample_l;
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
                let dry_r: f64 = input_sample_r;
                input_sample_r = input_sample_r.clamp(-1.1, 1.1);
                x_ = input_sample_r;
                x_ *= x_;
                temp = input_sample_r * x_;
                input_sample_r += temp * 0.16666666666666666;
                temp *= x_;
                input_sample_r += temp * 0.075;
                temp *= x_;
                input_sample_r += temp * 0.044642857142857144;
                temp *= x_;
                input_sample_r += temp * 0.030381944444444444;
                temp *= x_;
                input_sample_r += temp * 0.022372159090909092;
                temp *= x_;
                input_sample_r += temp * 0.017352764423076924;
                temp *= x_;
                input_sample_r += temp * 0.01396484375;
                temp *= x_;
                input_sample_r += temp * 0.011551800896139705;
                temp *= x_;
                input_sample_r += temp * 0.009761609529194078;
                temp *= x_;
                input_sample_r += temp * 0.008390335809616815;
                self.bip[BIP_DV_RA] = dry_r - input_sample_r;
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
                if plugin_mode < f64::from(1.0f32) {
                    input_sample_l = dry_l * (1.0 - (plugin_mode - 0.5) * 2.0)
                        + input_sample_l * ((plugin_mode - 0.5) * 2.0);
                    input_sample_r = dry_r * (1.0 - (plugin_mode - 0.5) * 2.0)
                        + input_sample_r * ((plugin_mode - 0.5) * 2.0);
                }
            }
            self.bezier[BEZIER_CYCLE] += bezier_rez;
            if self.bezier[BEZIER_CYCLE] > bezier_trim {
                self.bezier[BEZIER_CYCLE] = 0.0;
                self.bezier[BEZIER_GAIN_L_C] = self.bezier[BEZIER_GAIN_L_B];
                self.bezier[BEZIER_GAIN_L_B] = self.bezier[BEZIER_GAIN_L_A];
                self.bezier[BEZIER_GAIN_R_C] = self.bezier[BEZIER_GAIN_R_B];
                self.bezier[BEZIER_GAIN_R_B] = self.bezier[BEZIER_GAIN_R_A];
                let gain = f64::from(control_fader) * 1.414213562373094;
                self.bezier[BEZIER_GAIN_L_A] = gain
                    * f64::sin(
                        std::f64::consts::FRAC_PI_2
                            - f64::from(control_pan) * std::f64::consts::FRAC_PI_2,
                    );
                self.bezier[BEZIER_GAIN_R_A] =
                    gain * f64::sin(f64::from(control_pan) * std::f64::consts::FRAC_PI_2);
            }
            let lerp: f64 = self.bezier[BEZIER_CYCLE];
            if self.bezier[BEZIER_GAIN_L_OUT] != self.bezier[BEZIER_GAIN_L_A] {
                self.bezier[BEZIER_GAIN_L_OUT] = (self.bezier[BEZIER_GAIN_L_B]
                    + self.bezier[BEZIER_GAIN_L_C] * (1.0 - lerp) * (1.0 - lerp)
                    + self.bezier[BEZIER_GAIN_L_B] * 2.0 * (1.0 - lerp) * lerp
                    + self.bezier[BEZIER_GAIN_L_A] * lerp * lerp)
                    * 0.5;
            }
            if self.bezier[BEZIER_GAIN_R_OUT] != self.bezier[BEZIER_GAIN_R_A] {
                self.bezier[BEZIER_GAIN_R_OUT] = (self.bezier[BEZIER_GAIN_R_B]
                    + self.bezier[BEZIER_GAIN_R_C] * (1.0 - lerp) * (1.0 - lerp)
                    + self.bezier[BEZIER_GAIN_R_B] * 2.0 * (1.0 - lerp) * lerp
                    + self.bezier[BEZIER_GAIN_R_A] * lerp * lerp)
                    * 0.5;
            }
            input_sample_l *= self.bezier[BEZIER_GAIN_L_OUT];
            input_sample_r *= self.bezier[BEZIER_GAIN_R_OUT];
            if plugin_mode <= 0.5 {
                let dry_l: f64 = input_sample_l;
                input_sample_l =
                    input_sample_l.clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
                let mut x_: f64 = input_sample_l;
                x_ *= x_;
                let mut temp: f64 = input_sample_l * x_;
                input_sample_l -= temp * 0.16666666666666666;
                temp *= x_;
                input_sample_l += temp * 0.008333333333333333;
                temp *= x_;
                input_sample_l -= temp * 0.0001984126984126984;
                temp *= x_;
                input_sample_l += temp * 2.7557319223985893e-06;
                temp *= x_;
                input_sample_l -= temp * 2.505210838544172e-08;
                temp *= x_;
                input_sample_l += temp * 1.6059043836821613e-10;
                temp *= x_;
                input_sample_l -= temp * 7.647163731819816e-13;
                temp *= x_;
                input_sample_l += temp * 2.8114572543455206e-15;
                temp *= x_;
                input_sample_l -= temp * 8.22063524662433e-18;
                temp *= x_;
                input_sample_l += temp * 1.957294106339126e-20;
                self.bip[BIP_DV_LA] = dry_l - input_sample_l;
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
                let dry_r: f64 = input_sample_r;
                input_sample_r =
                    input_sample_r.clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
                x_ = input_sample_r;
                x_ *= x_;
                temp = input_sample_r * x_;
                input_sample_r -= temp * 0.16666666666666666;
                temp *= x_;
                input_sample_r += temp * 0.008333333333333333;
                temp *= x_;
                input_sample_r -= temp * 0.0001984126984126984;
                temp *= x_;
                input_sample_r += temp * 2.7557319223985893e-06;
                temp *= x_;
                input_sample_r -= temp * 2.505210838544172e-08;
                temp *= x_;
                input_sample_r += temp * 1.6059043836821613e-10;
                temp *= x_;
                input_sample_r -= temp * 7.647163731819816e-13;
                temp *= x_;
                input_sample_r += temp * 2.8114572543455206e-15;
                temp *= x_;
                input_sample_r -= temp * 8.22063524662433e-18;
                temp *= x_;
                input_sample_r += temp * 1.957294106339126e-20;
                self.bip[BIP_DV_RA] = dry_r - input_sample_r;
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
                if plugin_mode > f64::from(0.0f32) {
                    input_sample_l =
                        input_sample_l * (1.0 - plugin_mode * 2.0) + dry_l * (plugin_mode * 2.0);
                    input_sample_r =
                        input_sample_r * (1.0 - plugin_mode * 2.0) + dry_r * (plugin_mode * 2.0);
                }
            }
            [*left_sample, *right_sample] = self
                .noise
                .output_decorrelated([input_sample_l, input_sample_r], precision);
        }
    }
}
