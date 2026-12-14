//! PurestWarm3 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("PurestWarm3", "rspuwo", &[Parameter::new("Asym", 0.5)]);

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
    bip: [f64; 16],
    noise: crate::noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_asym] = params;
        let asym = (f64::from(control_asym) - 0.5) * 8.0;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if asym != 0.0 {
                let mut bip_delta: f64 = input_sample_l;
                input_sample_l *= asym;
                input_sample_l = input_sample_l
                    * input_sample_l
                    * -0.166666666666666
                    * (input_sample_l * input_sample_l)
                    + input_sample_l;
                input_sample_l /= asym;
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
                bip_delta = input_sample_r;
                input_sample_r *= asym;
                input_sample_r = input_sample_r
                    * input_sample_r
                    * -0.166666666666666
                    * (input_sample_r * input_sample_r)
                    + input_sample_r;
                input_sample_r /= asym;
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
            }
            [*left_sample, *right_sample] = self
                .noise
                .output_decorrelated([input_sample_l, input_sample_r], precision);
        }
    }
}
