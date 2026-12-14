//! AQuickVoiceClip · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "AQuickVoiceClip",
    "rsaqvc",
    &[Parameter::new("Highpass", 0.42)
        .curve(|x| x.powi(3) * 2070.0 + 30.0)
        .unit("Hz")],
);

#[derive(Debug)]
struct State {
    lata_last6_sample: f64,
    lata_last5_sample: f64,
    lata_last4_sample: f64,
    lata_last3_sample: f64,
    lata_last2_sample: f64,
    lata_last1_sample: f64,
    lata_halfway_sample: f64,
    lata_half_dry_sample: f64,
    lata_half_diff_sample: f64,
    lata_last_diff_sample: f64,
    lata_dry_sample: f64,
    lata_diff_sample: f64,
    rata_last6_sample: f64,
    rata_last5_sample: f64,
    rata_last4_sample: f64,
    rata_last3_sample: f64,
    rata_last2_sample: f64,
    rata_last1_sample: f64,
    rata_halfway_sample: f64,
    rata_half_dry_sample: f64,
    rata_half_diff_sample: f64,
    rata_last_diff_sample: f64,
    rata_dry_sample: f64,
    rata_diff_sample: f64,
    ata_k1: f64,
    ata_k2: f64,
    ata_k3: f64,
    ata_k4: f64,
    ata_k5: f64,
    ata_k6: f64,
    ata_k7: f64,
    ata_k8: f64,
    llast_sample: f64,
    llast_out_sample: f64,
    llast_out2_sample: f64,
    llast_out3_sample: f64,
    llp_depth: f64,
    loverall: f64,
    liir_sample_a: f64,
    liir_sample_b: f64,
    liir_sample_c: f64,
    liir_sample_d: f64,
    rlast_sample: f64,
    rlast_out_sample: f64,
    rlast_out2_sample: f64,
    rlast_out3_sample: f64,
    rlp_depth: f64,
    roverall: f64,
    riir_sample_a: f64,
    riir_sample_b: f64,
    riir_sample_c: f64,
    riir_sample_d: f64,
    flip: bool,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            lata_last6_sample: 0.0,
            lata_last5_sample: 0.0,
            lata_last4_sample: 0.0,
            lata_last3_sample: 0.0,
            lata_last2_sample: 0.0,
            lata_last1_sample: 0.0,
            lata_halfway_sample: 0.0,
            lata_half_dry_sample: 0.0,
            lata_half_diff_sample: 0.0,
            lata_last_diff_sample: 0.0,
            lata_dry_sample: 0.0,
            lata_diff_sample: 0.0,
            rata_last6_sample: 0.0,
            rata_last5_sample: 0.0,
            rata_last4_sample: 0.0,
            rata_last3_sample: 0.0,
            rata_last2_sample: 0.0,
            rata_last1_sample: 0.0,
            rata_halfway_sample: 0.0,
            rata_half_dry_sample: 0.0,
            rata_half_diff_sample: 0.0,
            rata_last_diff_sample: 0.0,
            rata_dry_sample: 0.0,
            rata_diff_sample: 0.0,
            ata_k1: -0.646,
            ata_k2: 0.311,
            ata_k3: 0.114,
            ata_k4: 0.886,
            ata_k5: 0.431,
            ata_k6: -0.093,
            ata_k7: 0.057,
            ata_k8: -0.023,
            llast_sample: 0.0,
            llast_out_sample: 0.0,
            llast_out2_sample: 0.0,
            llast_out3_sample: 0.0,
            llp_depth: 0.0,
            loverall: 0.0,
            liir_sample_a: 0.0,
            liir_sample_b: 0.0,
            liir_sample_c: 0.0,
            liir_sample_d: 0.0,
            rlast_sample: 0.0,
            rlast_out_sample: 0.0,
            rlast_out2_sample: 0.0,
            rlast_out3_sample: 0.0,
            rlp_depth: 0.0,
            roverall: 0.0,
            riir_sample_a: 0.0,
            riir_sample_b: 0.0,
            riir_sample_c: 0.0,
            riir_sample_d: 0.0,
            flip: true,
            noise: crate::noise::Stereo::default(),
        }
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
        let &[control_highpass] = params;
        let overallscale = crate::math::scale(sample_rate);
        let softness: f64 = 0.484416;
        let hardness: f64 = 1.0 - softness;
        let mut iir_amount: f64 =
            (f64::powf(f64::from(control_highpass), 3.0) * 2070.0 + 30.0) / 8000.0;
        iir_amount /= overallscale;
        let alt_amount: f64 = 1.0 - iir_amount;
        let cancelnew: f64 = 0.0682276;
        let cancelold: f64 = 1.0 - cancelnew;
        let lp_speed: f64 = 0.0009;
        let cliplevel: f64 = 0.98;
        let refclip: f64 = 0.5;
        let mut lmax_recent: f64;
        let mut lpass_through: f64;
        let mut loutput_sample: f64;
        let mut rmax_recent: f64;
        let mut rpass_through: f64;
        let mut routput_sample: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            self.lata_dry_sample = input_sample_l;
            lpass_through = self.lata_dry_sample;
            self.rata_dry_sample = input_sample_r;
            rpass_through = self.rata_dry_sample;
            self.lata_halfway_sample = (input_sample_l
                + self.lata_last1_sample
                + self.lata_last2_sample * self.ata_k1
                + self.lata_last3_sample * self.ata_k2
                + self.lata_last4_sample * self.ata_k6
                + self.lata_last5_sample * self.ata_k7
                + self.lata_last6_sample * self.ata_k8)
                / 2.0;
            self.lata_half_dry_sample = self.lata_halfway_sample;
            self.lata_last6_sample = self.lata_last5_sample;
            self.lata_last5_sample = self.lata_last4_sample;
            self.lata_last4_sample = self.lata_last3_sample;
            self.lata_last3_sample = self.lata_last2_sample;
            self.lata_last2_sample = self.lata_last1_sample;
            self.lata_last1_sample = input_sample_l;
            self.rata_halfway_sample = (input_sample_r
                + self.rata_last1_sample
                + self.rata_last2_sample * self.ata_k1
                + self.rata_last3_sample * self.ata_k2
                + self.rata_last4_sample * self.ata_k6
                + self.rata_last5_sample * self.ata_k7
                + self.rata_last6_sample * self.ata_k8)
                / 2.0;
            self.rata_half_dry_sample = self.rata_halfway_sample;
            self.rata_last6_sample = self.rata_last5_sample;
            self.rata_last5_sample = self.rata_last4_sample;
            self.rata_last4_sample = self.rata_last3_sample;
            self.rata_last3_sample = self.rata_last2_sample;
            self.rata_last2_sample = self.rata_last1_sample;
            self.rata_last1_sample = input_sample_r;
            lmax_recent = f64::abs(self.lata_last6_sample);
            if f64::abs(self.lata_last5_sample) > lmax_recent {
                lmax_recent = f64::abs(self.lata_last5_sample);
            }
            if f64::abs(self.lata_last4_sample) > lmax_recent {
                lmax_recent = f64::abs(self.lata_last4_sample);
            }
            if f64::abs(self.lata_last3_sample) > lmax_recent {
                lmax_recent = f64::abs(self.lata_last3_sample);
            }
            if f64::abs(self.lata_last2_sample) > lmax_recent {
                lmax_recent = f64::abs(self.lata_last2_sample);
            }
            if f64::abs(self.lata_last1_sample) > lmax_recent {
                lmax_recent = f64::abs(self.lata_last1_sample);
            }
            if f64::abs(input_sample_l) > lmax_recent {
                lmax_recent = f64::abs(input_sample_l);
            }
            rmax_recent = f64::abs(self.rata_last6_sample);
            if f64::abs(self.rata_last5_sample) > rmax_recent {
                rmax_recent = f64::abs(self.rata_last5_sample);
            }
            if f64::abs(self.rata_last4_sample) > rmax_recent {
                rmax_recent = f64::abs(self.rata_last4_sample);
            }
            if f64::abs(self.rata_last3_sample) > rmax_recent {
                rmax_recent = f64::abs(self.rata_last3_sample);
            }
            if f64::abs(self.rata_last2_sample) > rmax_recent {
                rmax_recent = f64::abs(self.rata_last2_sample);
            }
            if f64::abs(self.rata_last1_sample) > rmax_recent {
                rmax_recent = f64::abs(self.rata_last1_sample);
            }
            if f64::abs(input_sample_r) > rmax_recent {
                rmax_recent = f64::abs(input_sample_r);
            }
            lmax_recent *= 2.0;
            rmax_recent *= 2.0;
            if lmax_recent > 1.0 {
                lmax_recent = 1.0;
            }
            if rmax_recent > 1.0 {
                rmax_recent = 1.0;
            }
            self.lata_halfway_sample -= self.loverall;
            self.rata_halfway_sample -= self.roverall;
            if self.llast_sample >= refclip {
                self.llp_depth += 0.1;
                if self.lata_halfway_sample < refclip {
                    self.llast_sample = refclip * hardness + self.lata_halfway_sample * softness;
                } else {
                    self.llast_sample = refclip;
                }
            }
            if self.llast_sample <= -refclip {
                self.llp_depth += 0.1;
                if self.lata_halfway_sample > -refclip {
                    self.llast_sample = -refclip * hardness + self.lata_halfway_sample * softness;
                } else {
                    self.llast_sample = -refclip;
                }
            }
            if self.lata_halfway_sample > refclip {
                self.llp_depth += 0.1;
                if self.llast_sample < refclip {
                    self.lata_halfway_sample = refclip * hardness + self.llast_sample * softness;
                } else {
                    self.lata_halfway_sample = refclip;
                }
            }
            if self.lata_halfway_sample < -refclip {
                self.llp_depth += 0.1;
                if self.llast_sample > -refclip {
                    self.lata_halfway_sample = -refclip * hardness + self.llast_sample * softness;
                } else {
                    self.lata_halfway_sample = -refclip;
                }
            }
            if self.rlast_sample >= refclip {
                self.rlp_depth += 0.1;
                if self.rata_halfway_sample < refclip {
                    self.rlast_sample = refclip * hardness + self.rata_halfway_sample * softness;
                } else {
                    self.rlast_sample = refclip;
                }
            }
            if self.rlast_sample <= -refclip {
                self.rlp_depth += 0.1;
                if self.rata_halfway_sample > -refclip {
                    self.rlast_sample = -refclip * hardness + self.rata_halfway_sample * softness;
                } else {
                    self.rlast_sample = -refclip;
                }
            }
            if self.rata_halfway_sample > refclip {
                self.rlp_depth += 0.1;
                if self.rlast_sample < refclip {
                    self.rata_halfway_sample = refclip * hardness + self.rlast_sample * softness;
                } else {
                    self.rata_halfway_sample = refclip;
                }
            }
            if self.rata_halfway_sample < -refclip {
                self.rlp_depth += 0.1;
                if self.rlast_sample > -refclip {
                    self.rata_halfway_sample = -refclip * hardness + self.rlast_sample * softness;
                } else {
                    self.rata_halfway_sample = -refclip;
                }
            }
            loutput_sample = self.llast_sample;
            routput_sample = self.rlast_sample;
            self.llast_sample = self.lata_halfway_sample;
            self.rlast_sample = self.rata_halfway_sample;
            self.lata_halfway_sample = loutput_sample;
            self.rata_halfway_sample = routput_sample;
            input_sample_l -= self.loverall;
            input_sample_r -= self.roverall;
            if self.llast_sample >= refclip {
                self.llp_depth += 0.1;
                if input_sample_l < refclip {
                    self.llast_sample = refclip * hardness + input_sample_l * softness;
                } else {
                    self.llast_sample = refclip;
                }
            }
            if self.llast_sample <= -refclip {
                self.llp_depth += 0.1;
                if input_sample_l > -refclip {
                    self.llast_sample = -refclip * hardness + input_sample_l * softness;
                } else {
                    self.llast_sample = -refclip;
                }
            }
            if input_sample_l > refclip {
                self.llp_depth += 0.1;
                if self.llast_sample < refclip {
                    input_sample_l = refclip * hardness + self.llast_sample * softness;
                } else {
                    input_sample_l = refclip;
                }
            }
            if input_sample_l < -refclip {
                self.llp_depth += 0.1;
                if self.llast_sample > -refclip {
                    input_sample_l = -refclip * hardness + self.llast_sample * softness;
                } else {
                    input_sample_l = -refclip;
                }
            }
            if self.rlast_sample >= refclip {
                self.rlp_depth += 0.1;
                if input_sample_r < refclip {
                    self.rlast_sample = refclip * hardness + input_sample_r * softness;
                } else {
                    self.rlast_sample = refclip;
                }
            }
            if self.rlast_sample <= -refclip {
                self.rlp_depth += 0.1;
                if input_sample_r > -refclip {
                    self.rlast_sample = -refclip * hardness + input_sample_r * softness;
                } else {
                    self.rlast_sample = -refclip;
                }
            }
            if input_sample_r > refclip {
                self.rlp_depth += 0.1;
                if self.rlast_sample < refclip {
                    input_sample_r = refclip * hardness + self.rlast_sample * softness;
                } else {
                    input_sample_r = refclip;
                }
            }
            if input_sample_r < -refclip {
                self.rlp_depth += 0.1;
                if self.rlast_sample > -refclip {
                    input_sample_r = -refclip * hardness + self.rlast_sample * softness;
                } else {
                    input_sample_r = -refclip;
                }
            }
            loutput_sample = self.llast_sample;
            routput_sample = self.rlast_sample;
            self.llast_sample = input_sample_l;
            self.rlast_sample = input_sample_r;
            input_sample_l = loutput_sample;
            input_sample_r = routput_sample;
            self.lata_half_dry_sample =
                self.lata_dry_sample * self.ata_k3 + self.lata_half_dry_sample * self.ata_k4;
            self.lata_half_diff_sample =
                (self.lata_halfway_sample - self.lata_half_dry_sample) / 2.0;
            self.lata_last_diff_sample = self.lata_diff_sample * self.ata_k5;
            self.lata_diff_sample = (input_sample_l - self.lata_dry_sample) / 2.0;
            self.lata_diff_sample += self.lata_half_diff_sample;
            self.lata_diff_sample -= self.lata_last_diff_sample;
            input_sample_l = self.lata_dry_sample;
            input_sample_l += self.lata_diff_sample;
            self.rata_half_dry_sample =
                self.rata_dry_sample * self.ata_k3 + self.rata_half_dry_sample * self.ata_k4;
            self.rata_half_diff_sample =
                (self.rata_halfway_sample - self.rata_half_dry_sample) / 2.0;
            self.rata_last_diff_sample = self.rata_diff_sample * self.ata_k5;
            self.rata_diff_sample = (input_sample_r - self.rata_dry_sample) / 2.0;
            self.rata_diff_sample += self.rata_half_diff_sample;
            self.rata_diff_sample -= self.rata_last_diff_sample;
            input_sample_r = self.rata_dry_sample;
            input_sample_r += self.rata_diff_sample;
            self.loverall = self.loverall * cancelold + self.lata_diff_sample * cancelnew;
            self.roverall = self.roverall * cancelold + self.rata_diff_sample * cancelnew;
            if self.flip {
                self.liir_sample_a = self.liir_sample_a * alt_amount + input_sample_l * iir_amount;
                input_sample_l -= self.liir_sample_a;
                self.liir_sample_c = self.liir_sample_c * alt_amount + lpass_through * iir_amount;
                lpass_through -= self.liir_sample_c;
                self.riir_sample_a = self.riir_sample_a * alt_amount + input_sample_r * iir_amount;
                input_sample_r -= self.riir_sample_a;
                self.riir_sample_c = self.riir_sample_c * alt_amount + rpass_through * iir_amount;
                rpass_through -= self.riir_sample_c;
            } else {
                self.liir_sample_b = self.liir_sample_b * alt_amount + input_sample_l * iir_amount;
                input_sample_l -= self.liir_sample_b;
                self.liir_sample_d = self.liir_sample_d * alt_amount + lpass_through * iir_amount;
                lpass_through -= self.liir_sample_d;
                self.riir_sample_b = self.riir_sample_b * alt_amount + input_sample_r * iir_amount;
                input_sample_r -= self.riir_sample_b;
                self.riir_sample_d = self.riir_sample_d * alt_amount + rpass_through * iir_amount;
                rpass_through -= self.riir_sample_d;
            }
            self.flip = !self.flip;
            self.llast_out3_sample = self.llast_out2_sample;
            self.llast_out2_sample = self.llast_out_sample;
            self.llast_out_sample = input_sample_l;
            self.rlast_out3_sample = self.rlast_out2_sample;
            self.rlast_out2_sample = self.rlast_out_sample;
            self.rlast_out_sample = input_sample_r;
            self.llp_depth -= lp_speed;
            self.rlp_depth -= lp_speed;
            if self.llp_depth > 0.0 {
                if self.llp_depth > 1.0 {
                    self.llp_depth = 1.0;
                }
                input_sample_l *= 1.0 - self.llp_depth;
                input_sample_l +=
                    (self.llast_out_sample + self.llast_out2_sample + self.llast_out3_sample) / 3.6
                        * self.llp_depth;
            }
            if self.rlp_depth > 0.0 {
                if self.rlp_depth > 1.0 {
                    self.rlp_depth = 1.0;
                }
                input_sample_r *= 1.0 - self.rlp_depth;
                input_sample_r +=
                    (self.rlast_out_sample + self.rlast_out2_sample + self.rlast_out3_sample) / 3.6
                        * self.rlp_depth;
            }
            if self.llp_depth < 0.0 {
                self.llp_depth = 0.0;
            }
            if self.rlp_depth < 0.0 {
                self.rlp_depth = 0.0;
            }
            crate::noise::xorshift(&mut self.noise.left);
            crate::noise::xorshift(&mut self.noise.right);
            if precision.is_single() {
                crate::noise::dither(&mut input_sample_l, self.noise.left, 5.5e-36);
                crate::noise::dither(&mut input_sample_r, self.noise.right, 5.5e-36);
            }
            input_sample_l *= 1.0 - lmax_recent;
            input_sample_r *= 1.0 - rmax_recent;
            input_sample_l += lpass_through * lmax_recent;
            input_sample_r += rpass_through * rmax_recent;
            if input_sample_l > cliplevel {
                input_sample_l = cliplevel;
            }
            if input_sample_l < -cliplevel {
                input_sample_l = -cliplevel;
            }
            if input_sample_r > cliplevel {
                input_sample_r = cliplevel;
            }
            if input_sample_r < -cliplevel {
                input_sample_r = -cliplevel;
            }
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
