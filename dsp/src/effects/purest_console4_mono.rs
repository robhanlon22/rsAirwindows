//! PurestConsole4Mono · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<State, _>(
    "PurestConsole4Mono",
    "rspc4m",
    &[
        Parameter::new("Cha/Bus", 0.0).unit("mode"),
        Parameter::new("Smooth", 0.5),
        Parameter::new("Fader", 1.0),
    ],
);

const BEZIER_GAIN_L_A: usize = 0;
const BEZIER_GAIN_L_B: usize = 1;
const BEZIER_GAIN_L_C: usize = 2;
const BEZIER_GAIN_L_OUT: usize = 3;
const BEZIER_CYCLE: usize = 4;
const BIP_DV_A: usize = 0;
const BIP_DV_B: usize = 1;
const BIP_DV_C: usize = 2;
const BIP_DV_D: usize = 3;
const BIP_PV_A: usize = 4;
const BIP_PV_B: usize = 5;
const BIP_PV_C: usize = 6;
const BIP_PV_D: usize = 7;
#[derive(Debug)]
struct State {
    bezier: [f64; 5],
    bip: [f64; 8],
    fpd: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            bezier: [0.0; 5],
            bip: [0.0; 8],
            fpd: 123456789,
        }
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_cha_bus, control_smooth, control_fader] = params;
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
        for (left_sample, _right_sample) in left.iter_mut().zip(right) {
            let mut input_sample_l: f64 = crate::noise::denormal(*left_sample, self.fpd);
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
                self.bip[BIP_DV_A] = dry_l - input_sample_l;
                self.bip[BIP_DV_B] = self.bip[BIP_PV_A] - self.bip[BIP_DV_A];
                self.bip[BIP_PV_A] = self.bip[BIP_DV_A];
                self.bip[BIP_DV_C] = self.bip[BIP_PV_B] - self.bip[BIP_DV_B];
                self.bip[BIP_PV_B] = self.bip[BIP_DV_B];
                self.bip[BIP_DV_D] = self.bip[BIP_PV_C] - self.bip[BIP_DV_C];
                self.bip[BIP_PV_C] = self.bip[BIP_DV_C];
                let bip_dv_e: f64 = self.bip[BIP_PV_D] - self.bip[BIP_DV_D];
                self.bip[BIP_PV_D] = self.bip[BIP_DV_D];
                input_sample_l *= 1.0
                    + f64::abs(self.bip[BIP_DV_C]) * 0.0618
                    + f64::abs(self.bip[BIP_DV_D]) * -0.05982
                    + f64::abs(bip_dv_e) * 0.0206;
                if plugin_mode < f64::from(1.0f32) {
                    input_sample_l = dry_l * (1.0 - (plugin_mode - 0.5) * 2.0)
                        + input_sample_l * ((plugin_mode - 0.5) * 2.0);
                }
            }
            self.bezier[BEZIER_CYCLE] += bezier_rez;
            if self.bezier[BEZIER_CYCLE] > bezier_trim {
                self.bezier[BEZIER_CYCLE] = 0.0;
                self.bezier[BEZIER_GAIN_L_C] = self.bezier[BEZIER_GAIN_L_B];
                self.bezier[BEZIER_GAIN_L_B] = self.bezier[BEZIER_GAIN_L_A];
                self.bezier[BEZIER_GAIN_L_A] = f64::from(control_fader);
            }
            let lerp: f64 = self.bezier[BEZIER_CYCLE];
            if self.bezier[BEZIER_GAIN_L_OUT] != self.bezier[BEZIER_GAIN_L_A] {
                self.bezier[BEZIER_GAIN_L_OUT] = (self.bezier[BEZIER_GAIN_L_B]
                    + self.bezier[BEZIER_GAIN_L_C] * (1.0 - lerp) * (1.0 - lerp)
                    + self.bezier[BEZIER_GAIN_L_B] * 2.0 * (1.0 - lerp) * lerp
                    + self.bezier[BEZIER_GAIN_L_A] * lerp * lerp)
                    * 0.5;
            }
            input_sample_l *= self.bezier[BEZIER_GAIN_L_OUT];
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
                self.bip[BIP_DV_A] = dry_l - input_sample_l;
                self.bip[BIP_DV_B] = self.bip[BIP_PV_A] - self.bip[BIP_DV_A];
                self.bip[BIP_PV_A] = self.bip[BIP_DV_A];
                self.bip[BIP_DV_C] = self.bip[BIP_PV_B] - self.bip[BIP_DV_B];
                self.bip[BIP_PV_B] = self.bip[BIP_DV_B];
                self.bip[BIP_DV_D] = self.bip[BIP_PV_C] - self.bip[BIP_DV_C];
                self.bip[BIP_PV_C] = self.bip[BIP_DV_C];
                let bip_dv_e: f64 = self.bip[BIP_PV_D] - self.bip[BIP_DV_D];
                self.bip[BIP_PV_D] = self.bip[BIP_DV_D];
                input_sample_l *= 1.0
                    + f64::abs(self.bip[BIP_DV_C]) * 0.0618
                    + f64::abs(self.bip[BIP_DV_D]) * -0.05982
                    + f64::abs(bip_dv_e) * 0.0206;
                if plugin_mode > f64::from(0.0f32) {
                    input_sample_l =
                        input_sample_l * (1.0 - plugin_mode * 2.0) + dry_l * (plugin_mode * 2.0);
                }
            }

            let expon: i32 = crate::noise::exponent(f64::from(input_sample_l as f32));
            crate::noise::xorshift(&mut self.fpd);
            input_sample_l += (f64::from(self.fpd) - 2147483647.0)
                * 3.553e-44
                * f64::powf(2.0, f64::from(expon + 62));
            *left_sample = input_sample_l;
        }
    }
}
