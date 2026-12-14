//! RetroBass · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("RetroBass", "rsrtbs", &[Parameter::new("Freq", 0.5)]);

const BIP_DRB_LA: usize = 0;
const BIP_DRB_LB: usize = 1;
const BIP_DRB_LC: usize = 2;
const BIP_DRB_LD: usize = 3;
const BIP_PRB_LA: usize = 4;
const BIP_PRB_LB: usize = 5;
const BIP_PRB_LC: usize = 6;
const BIP_PRB_LD: usize = 7;
const BIP_DRB_RA: usize = 8;
const BIP_DRB_RB: usize = 9;
const BIP_DRB_RC: usize = 10;
const BIP_DRB_RD: usize = 11;
const BIP_PRB_RA: usize = 12;
const BIP_PRB_RB: usize = 13;
const BIP_PRB_RC: usize = 14;
const BIP_PRB_RD: usize = 15;
#[derive(Debug)]
struct State {
    rb_sample_l: f64,
    rb_sample_r: f64,
    bip: [f64; 16],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            rb_sample_l: 0.0,
            rb_sample_r: 0.0,
            bip: [0.0; 16],
            noise: crate::noise::Stereo::default(),
        };
        state.rb_sample_l = state.rb_sample_r;
        state
    }
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_freq] = params;
        let overallscale = crate::math::scale(sample_rate);
        let rb_amount = f64::powf(f64::from(control_freq) * 0.5, 2.0) / overallscale;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            self.rb_sample_l = self.rb_sample_l * (1.0 - rb_amount) + input_sample_l * rb_amount;
            if f64::abs(self.rb_sample_l) > 1.18e-37 {
                let bip_delta: f64 = input_sample_l;
                input_sample_l *= self.rb_sample_l * 0.96;
                input_sample_l = input_sample_l
                    * input_sample_l
                    * -0.166666666666666
                    * (input_sample_l * input_sample_l)
                    + input_sample_l;
                input_sample_l /= self.rb_sample_l * 0.96;
                self.bip[BIP_DRB_LA] = bip_delta - input_sample_l;
                self.bip[BIP_DRB_LB] = self.bip[BIP_PRB_LA] - self.bip[BIP_DRB_LA];
                self.bip[BIP_PRB_LA] = self.bip[BIP_DRB_LA];
                self.bip[BIP_DRB_LC] = self.bip[BIP_PRB_LB] - self.bip[BIP_DRB_LB];
                self.bip[BIP_PRB_LB] = self.bip[BIP_DRB_LB];
                self.bip[BIP_DRB_LD] = self.bip[BIP_PRB_LC] - self.bip[BIP_DRB_LC];
                self.bip[BIP_PRB_LC] = self.bip[BIP_DRB_LC];
                let bip_drb_e: f64 = self.bip[BIP_PRB_LD] - self.bip[BIP_DRB_LD];
                self.bip[BIP_PRB_LD] = self.bip[BIP_DRB_LD];
                input_sample_l *= 1.0
                    + f64::abs(self.bip[BIP_DRB_LC]) * 0.0618
                    + f64::abs(self.bip[BIP_DRB_LD]) * -0.05982
                    + f64::abs(bip_drb_e) * 0.0206;
            }
            input_sample_l -= self.rb_sample_l * 0.92;
            self.rb_sample_r = self.rb_sample_r * (1.0 - rb_amount) + input_sample_r * rb_amount;
            if f64::abs(self.rb_sample_r) > 1.18e-37 {
                let bip_delta: f64 = input_sample_r;
                input_sample_r *= self.rb_sample_r * 0.96;
                input_sample_r = input_sample_r
                    * input_sample_r
                    * -0.166666666666666
                    * (input_sample_r * input_sample_r)
                    + input_sample_r;
                input_sample_r /= self.rb_sample_r * 0.96;
                self.bip[BIP_DRB_RA] = bip_delta - input_sample_r;
                self.bip[BIP_DRB_RB] = self.bip[BIP_PRB_RA] - self.bip[BIP_DRB_RA];
                self.bip[BIP_PRB_RA] = self.bip[BIP_DRB_RA];
                self.bip[BIP_DRB_RC] = self.bip[BIP_PRB_RB] - self.bip[BIP_DRB_RB];
                self.bip[BIP_PRB_RB] = self.bip[BIP_DRB_RB];
                self.bip[BIP_DRB_RD] = self.bip[BIP_PRB_RC] - self.bip[BIP_DRB_RC];
                self.bip[BIP_PRB_RC] = self.bip[BIP_DRB_RC];
                let bip_drb_e: f64 = self.bip[BIP_PRB_RD] - self.bip[BIP_DRB_RD];
                self.bip[BIP_PRB_RD] = self.bip[BIP_DRB_RD];
                input_sample_r *= 1.0
                    + f64::abs(self.bip[BIP_DRB_RC]) * 0.0618
                    + f64::abs(self.bip[BIP_DRB_RD]) * -0.05982
                    + f64::abs(bip_drb_e) * 0.0206;
            }
            input_sample_r -= self.rb_sample_r * 0.92;
            [*left_sample, *right_sample] = self
                .noise
                .output_decorrelated([input_sample_l, input_sample_r], precision);
        }
    }
}
