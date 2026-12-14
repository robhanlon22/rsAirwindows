//! BassAmp · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BassAmp",
    "rsbasa",
    &[
        Parameter::new("High", 0.75),
        Parameter::new("Dry", 0.0),
        Parameter::new("Dub", 0.75),
        Parameter::new("Sub", 0.0),
    ],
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
    liir_drive_sample_a: f64,
    liir_drive_sample_b: f64,
    liir_drive_sample_c: f64,
    liir_drive_sample_d: f64,
    liir_drive_sample_e: f64,
    liir_drive_sample_f: f64,
    l_was_negative: bool,
    l_sub_octave: bool,
    liir_head_bump_a: f64,
    liir_head_bump_b: f64,
    liir_head_bump_c: f64,
    liir_sub_bump_a: f64,
    liir_sub_bump_b: f64,
    liir_sub_bump_c: f64,
    liir_sample_a: f64,
    liir_sample_b: f64,
    liir_sample_c: f64,
    liir_sample_d: f64,
    liir_sample_e: f64,
    liir_sample_f: f64,
    liir_sample_g: f64,
    liir_sample_h: f64,
    liir_sample_i: f64,
    liir_sample_j: f64,
    liir_sample_k: f64,
    liir_sample_l: f64,
    liir_sample_m: f64,
    liir_sample_n: f64,
    liir_sample_o: f64,
    liir_sample_p: f64,
    liir_sample_q: f64,
    liir_sample_r: f64,
    liir_sample_s: f64,
    liir_sample_t: f64,
    liir_sample_u: f64,
    liir_sample_v: f64,
    liir_sample_w: f64,
    liir_sample_x: f64,
    liir_sample_y: f64,
    liir_sample_z: f64,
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
    riir_drive_sample_a: f64,
    riir_drive_sample_b: f64,
    riir_drive_sample_c: f64,
    riir_drive_sample_d: f64,
    riir_drive_sample_e: f64,
    riir_drive_sample_f: f64,
    r_was_negative: bool,
    r_sub_octave: bool,
    riir_head_bump_a: f64,
    riir_head_bump_b: f64,
    riir_head_bump_c: f64,
    riir_sub_bump_a: f64,
    riir_sub_bump_b: f64,
    riir_sub_bump_c: f64,
    riir_sample_a: f64,
    riir_sample_b: f64,
    riir_sample_c: f64,
    riir_sample_d: f64,
    riir_sample_e: f64,
    riir_sample_f: f64,
    riir_sample_g: f64,
    riir_sample_h: f64,
    riir_sample_i: f64,
    riir_sample_j: f64,
    riir_sample_k: f64,
    riir_sample_l: f64,
    riir_sample_m: f64,
    riir_sample_n: f64,
    riir_sample_o: f64,
    riir_sample_p: f64,
    riir_sample_q: f64,
    riir_sample_r: f64,
    riir_sample_s: f64,
    riir_sample_t: f64,
    riir_sample_u: f64,
    riir_sample_v: f64,
    riir_sample_w: f64,
    riir_sample_x: f64,
    riir_sample_y: f64,
    riir_sample_z: f64,
    ata_k1: f64,
    ata_k2: f64,
    ata_k3: f64,
    ata_k4: f64,
    ata_k5: f64,
    ata_k6: f64,
    ata_k7: f64,
    ata_k8: f64,
    flip: bool,
    bflip: i32,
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
            liir_drive_sample_a: 0.0,
            liir_drive_sample_b: 0.0,
            liir_drive_sample_c: 0.0,
            liir_drive_sample_d: 0.0,
            liir_drive_sample_e: 0.0,
            liir_drive_sample_f: 0.0,
            l_was_negative: false,
            l_sub_octave: false,
            liir_head_bump_a: 0.0,
            liir_head_bump_b: 0.0,
            liir_head_bump_c: 0.0,
            liir_sub_bump_a: 0.0,
            liir_sub_bump_b: 0.0,
            liir_sub_bump_c: 0.0,
            liir_sample_a: 0.0,
            liir_sample_b: 0.0,
            liir_sample_c: 0.0,
            liir_sample_d: 0.0,
            liir_sample_e: 0.0,
            liir_sample_f: 0.0,
            liir_sample_g: 0.0,
            liir_sample_h: 0.0,
            liir_sample_i: 0.0,
            liir_sample_j: 0.0,
            liir_sample_k: 0.0,
            liir_sample_l: 0.0,
            liir_sample_m: 0.0,
            liir_sample_n: 0.0,
            liir_sample_o: 0.0,
            liir_sample_p: 0.0,
            liir_sample_q: 0.0,
            liir_sample_r: 0.0,
            liir_sample_s: 0.0,
            liir_sample_t: 0.0,
            liir_sample_u: 0.0,
            liir_sample_v: 0.0,
            liir_sample_w: 0.0,
            liir_sample_x: 0.0,
            liir_sample_y: 0.0,
            liir_sample_z: 0.0,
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
            riir_drive_sample_a: 0.0,
            riir_drive_sample_b: 0.0,
            riir_drive_sample_c: 0.0,
            riir_drive_sample_d: 0.0,
            riir_drive_sample_e: 0.0,
            riir_drive_sample_f: 0.0,
            r_was_negative: false,
            r_sub_octave: false,
            riir_head_bump_a: 0.0,
            riir_head_bump_b: 0.0,
            riir_head_bump_c: 0.0,
            riir_sub_bump_a: 0.0,
            riir_sub_bump_b: 0.0,
            riir_sub_bump_c: 0.0,
            riir_sample_a: 0.0,
            riir_sample_b: 0.0,
            riir_sample_c: 0.0,
            riir_sample_d: 0.0,
            riir_sample_e: 0.0,
            riir_sample_f: 0.0,
            riir_sample_g: 0.0,
            riir_sample_h: 0.0,
            riir_sample_i: 0.0,
            riir_sample_j: 0.0,
            riir_sample_k: 0.0,
            riir_sample_l: 0.0,
            riir_sample_m: 0.0,
            riir_sample_n: 0.0,
            riir_sample_o: 0.0,
            riir_sample_p: 0.0,
            riir_sample_q: 0.0,
            riir_sample_r: 0.0,
            riir_sample_s: 0.0,
            riir_sample_t: 0.0,
            riir_sample_u: 0.0,
            riir_sample_v: 0.0,
            riir_sample_w: 0.0,
            riir_sample_x: 0.0,
            riir_sample_y: 0.0,
            riir_sample_z: 0.0,
            ata_k1: -0.646,
            ata_k2: 0.311,
            ata_k3: 0.114,
            ata_k4: 0.886,
            ata_k5: 0.122,
            ata_k6: -0.093,
            ata_k7: 0.057,
            ata_k8: -0.023,
            flip: false,
            bflip: 0,
            noise: crate::noise::Stereo::default(),
        }
    }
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
        let &[control_high, control_dry, control_dub, control_sub] = params;
        let overallscale = crate::math::scale(sample_rate);
        let cont_high = f64::from(control_high);
        let dry = f64::from(control_dry);
        let cont_dub = f64::from(control_dub) * 1.3;
        let cont_sub = f64::from(control_sub) / 2.0;
        let driveone = f64::powf(cont_high * 3.0, 2.0);
        let driveoutput: f64 = cont_high;
        let iir_amount: f64 = 0.344 / overallscale;
        let bass_gain: f64 = cont_dub * 0.1;
        let head_bump_freq: f64 = (bass_gain + 0.0001) / overallscale;
        let bass_out_gain: f64 = cont_dub * 0.2;
        let sub_gain: f64 = cont_sub * 0.1;
        let sub_bump_freq: f64 = (sub_gain + 0.0001) / overallscale;
        let sub_out_gain: f64 = cont_sub * 0.3;
        let iir_hp_amount: f64 = 1.4e-06 / overallscale;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let mut linput_sample: f64 = *left_sample;
            let mut rinput_sample: f64 = *right_sample;
            if f64::abs(linput_sample)
                < (if precision.is_single() {
                    1.18e-37
                } else {
                    1.18e-43
                })
            {
                linput_sample = f64::from(self.noise.left)
                    * (if precision.is_single() {
                        1.18e-37
                    } else {
                        1.18e-43
                    });
            }
            if f64::abs(rinput_sample)
                < (if precision.is_single() {
                    1.18e-37
                } else {
                    1.18e-43
                })
            {
                rinput_sample = f64::from(self.noise.right)
                    * (if precision.is_single() {
                        1.18e-37
                    } else {
                        1.18e-43
                    });
            }
            self.lata_dry_sample = linput_sample;
            self.lata_halfway_sample = (linput_sample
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
            self.lata_last1_sample = linput_sample;
            self.rata_dry_sample = rinput_sample;
            self.rata_halfway_sample = (rinput_sample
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
            self.rata_last1_sample = rinput_sample;
            let mut correction: f64;
            let mut subtract_sample: f64;
            let mut temp_sample: f64;
            let lata_halfway_lowpass: f64;
            let rata_halfway_lowpass: f64;
            if self.flip {
                temp_sample = {
                    subtract_sample = self.lata_halfway_sample;
                    subtract_sample
                };
                self.liir_drive_sample_a =
                    self.liir_drive_sample_a * (1.0 - iir_amount) + temp_sample * iir_amount;
                temp_sample -= self.liir_drive_sample_a;
                correction = self.liir_drive_sample_a;
                self.liir_drive_sample_c =
                    self.liir_drive_sample_c * (1.0 - iir_amount) + temp_sample * iir_amount;
                temp_sample -= self.liir_drive_sample_c;
                correction += self.liir_drive_sample_c;
                self.liir_drive_sample_e =
                    self.liir_drive_sample_e * (1.0 - iir_amount) + temp_sample * iir_amount;

                correction += self.liir_drive_sample_e;
                self.lata_halfway_sample -= correction;
                lata_halfway_lowpass = subtract_sample - self.lata_halfway_sample;
                temp_sample = {
                    subtract_sample = self.rata_halfway_sample;
                    subtract_sample
                };
                self.riir_drive_sample_a =
                    self.riir_drive_sample_a * (1.0 - iir_amount) + temp_sample * iir_amount;
                temp_sample -= self.riir_drive_sample_a;
                correction = self.riir_drive_sample_a;
                self.riir_drive_sample_c =
                    self.riir_drive_sample_c * (1.0 - iir_amount) + temp_sample * iir_amount;
                temp_sample -= self.riir_drive_sample_c;
                correction += self.riir_drive_sample_c;
                self.riir_drive_sample_e =
                    self.riir_drive_sample_e * (1.0 - iir_amount) + temp_sample * iir_amount;

                correction += self.riir_drive_sample_e;
                self.rata_halfway_sample -= correction;
                rata_halfway_lowpass = subtract_sample - self.rata_halfway_sample;
            } else {
                temp_sample = {
                    subtract_sample = self.lata_halfway_sample;
                    subtract_sample
                };
                self.liir_drive_sample_b =
                    self.liir_drive_sample_b * (1.0 - iir_amount) + temp_sample * iir_amount;
                temp_sample -= self.liir_drive_sample_b;
                correction = self.liir_drive_sample_b;
                self.liir_drive_sample_d =
                    self.liir_drive_sample_d * (1.0 - iir_amount) + temp_sample * iir_amount;
                temp_sample -= self.liir_drive_sample_d;
                correction += self.liir_drive_sample_d;
                self.liir_drive_sample_f =
                    self.liir_drive_sample_f * (1.0 - iir_amount) + temp_sample * iir_amount;

                correction += self.liir_drive_sample_f;
                self.lata_halfway_sample -= correction;
                lata_halfway_lowpass = subtract_sample - self.lata_halfway_sample;
                temp_sample = {
                    subtract_sample = self.rata_halfway_sample;
                    subtract_sample
                };
                self.riir_drive_sample_b =
                    self.riir_drive_sample_b * (1.0 - iir_amount) + temp_sample * iir_amount;
                temp_sample -= self.riir_drive_sample_b;
                correction = self.riir_drive_sample_b;
                self.riir_drive_sample_d =
                    self.riir_drive_sample_d * (1.0 - iir_amount) + temp_sample * iir_amount;
                temp_sample -= self.riir_drive_sample_d;
                correction += self.riir_drive_sample_d;
                self.riir_drive_sample_f =
                    self.riir_drive_sample_f * (1.0 - iir_amount) + temp_sample * iir_amount;

                correction += self.riir_drive_sample_f;
                self.rata_halfway_sample -= correction;
                rata_halfway_lowpass = subtract_sample - self.rata_halfway_sample;
            }
            self.lata_halfway_sample = self.lata_halfway_sample.clamp(-1.0, 1.0);
            self.rata_halfway_sample = self.rata_halfway_sample.clamp(-1.0, 1.0);
            let mut drivetwo: f64 = driveone;
            while drivetwo > 0.6 {
                drivetwo -= 0.6;
                self.lata_halfway_sample -= self.lata_halfway_sample
                    * (f64::abs(self.lata_halfway_sample) * 0.6)
                    * (f64::abs(self.lata_halfway_sample) * 0.6);
                self.rata_halfway_sample -= self.rata_halfway_sample
                    * (f64::abs(self.rata_halfway_sample) * 0.6)
                    * (f64::abs(self.rata_halfway_sample) * 0.6);
                self.lata_halfway_sample *= 1.0 + 0.6;
                self.rata_halfway_sample *= 1.0 + 0.6;
            }
            self.lata_halfway_sample -= self.lata_halfway_sample
                * (f64::abs(self.lata_halfway_sample) * drivetwo)
                * (f64::abs(self.lata_halfway_sample) * drivetwo);
            self.rata_halfway_sample -= self.rata_halfway_sample
                * (f64::abs(self.rata_halfway_sample) * drivetwo)
                * (f64::abs(self.rata_halfway_sample) * drivetwo);
            self.lata_halfway_sample *= 1.0 + drivetwo;
            self.rata_halfway_sample *= 1.0 + drivetwo;
            let mut lata_lowpass: f64;
            let mut rata_lowpass: f64;
            if self.flip {
                temp_sample = {
                    subtract_sample = linput_sample;
                    subtract_sample
                };
                self.liir_drive_sample_a =
                    self.liir_drive_sample_a * (1.0 - iir_amount) + temp_sample * iir_amount;
                temp_sample -= self.liir_drive_sample_a;
                correction = self.liir_drive_sample_a;
                self.liir_drive_sample_c =
                    self.liir_drive_sample_c * (1.0 - iir_amount) + temp_sample * iir_amount;
                temp_sample -= self.liir_drive_sample_c;
                correction += self.liir_drive_sample_c;
                self.liir_drive_sample_e =
                    self.liir_drive_sample_e * (1.0 - iir_amount) + temp_sample * iir_amount;

                correction += self.liir_drive_sample_e;
                linput_sample -= correction;
                lata_lowpass = subtract_sample - linput_sample;
                temp_sample = {
                    subtract_sample = rinput_sample;
                    subtract_sample
                };
                self.riir_drive_sample_a =
                    self.riir_drive_sample_a * (1.0 - iir_amount) + temp_sample * iir_amount;
                temp_sample -= self.riir_drive_sample_a;
                correction = self.riir_drive_sample_a;
                self.riir_drive_sample_c =
                    self.riir_drive_sample_c * (1.0 - iir_amount) + temp_sample * iir_amount;
                temp_sample -= self.riir_drive_sample_c;
                correction += self.riir_drive_sample_c;
                self.riir_drive_sample_e =
                    self.riir_drive_sample_e * (1.0 - iir_amount) + temp_sample * iir_amount;

                correction += self.riir_drive_sample_e;
                rinput_sample -= correction;
                rata_lowpass = subtract_sample - rinput_sample;
            } else {
                temp_sample = {
                    subtract_sample = linput_sample;
                    subtract_sample
                };
                self.liir_drive_sample_b =
                    self.liir_drive_sample_b * (1.0 - iir_amount) + temp_sample * iir_amount;
                temp_sample -= self.liir_drive_sample_b;
                correction = self.liir_drive_sample_b;
                self.liir_drive_sample_d =
                    self.liir_drive_sample_d * (1.0 - iir_amount) + temp_sample * iir_amount;
                temp_sample -= self.liir_drive_sample_d;
                correction += self.liir_drive_sample_d;
                self.liir_drive_sample_f =
                    self.liir_drive_sample_f * (1.0 - iir_amount) + temp_sample * iir_amount;

                correction += self.liir_drive_sample_f;
                linput_sample -= correction;
                lata_lowpass = subtract_sample - linput_sample;
                temp_sample = {
                    subtract_sample = rinput_sample;
                    subtract_sample
                };
                self.riir_drive_sample_b =
                    self.riir_drive_sample_b * (1.0 - iir_amount) + temp_sample * iir_amount;
                temp_sample -= self.riir_drive_sample_b;
                correction = self.riir_drive_sample_b;
                self.riir_drive_sample_d =
                    self.riir_drive_sample_d * (1.0 - iir_amount) + temp_sample * iir_amount;
                temp_sample -= self.riir_drive_sample_d;
                correction += self.riir_drive_sample_d;
                self.riir_drive_sample_f =
                    self.riir_drive_sample_f * (1.0 - iir_amount) + temp_sample * iir_amount;

                correction += self.riir_drive_sample_f;
                rinput_sample -= correction;
                rata_lowpass = subtract_sample - rinput_sample;
            }
            linput_sample = linput_sample.clamp(-1.0, 1.0);
            rinput_sample = rinput_sample.clamp(-1.0, 1.0);
            drivetwo = driveone;
            while drivetwo > 0.6 {
                drivetwo -= 0.6;
                linput_sample -= linput_sample
                    * (f64::abs(linput_sample) * 0.6)
                    * (f64::abs(linput_sample) * 0.6);
                rinput_sample -= rinput_sample
                    * (f64::abs(rinput_sample) * 0.6)
                    * (f64::abs(rinput_sample) * 0.6);
                linput_sample *= 1.0 + 0.6;
                rinput_sample *= 1.0 + 0.6;
            }
            linput_sample -= linput_sample
                * (f64::abs(linput_sample) * drivetwo)
                * (f64::abs(linput_sample) * drivetwo);
            rinput_sample -= rinput_sample
                * (f64::abs(rinput_sample) * drivetwo)
                * (f64::abs(rinput_sample) * drivetwo);
            linput_sample *= 1.0 + drivetwo;
            rinput_sample *= 1.0 + drivetwo;
            self.lata_half_dry_sample =
                self.lata_dry_sample * self.ata_k3 + self.lata_half_dry_sample * self.ata_k4;
            self.lata_half_diff_sample =
                (self.lata_halfway_sample - self.lata_half_dry_sample) / 2.0;
            self.lata_last_diff_sample = self.lata_diff_sample * self.ata_k5;
            self.lata_diff_sample = (linput_sample - self.lata_dry_sample) / 2.0;
            self.lata_diff_sample += self.lata_half_diff_sample;
            self.lata_diff_sample -= self.lata_last_diff_sample;
            linput_sample = self.lata_dry_sample;
            linput_sample += self.lata_diff_sample;
            self.rata_half_dry_sample =
                self.rata_dry_sample * self.ata_k3 + self.rata_half_dry_sample * self.ata_k4;
            self.rata_half_diff_sample =
                (self.rata_halfway_sample - self.rata_half_dry_sample) / 2.0;
            self.rata_last_diff_sample = self.rata_diff_sample * self.ata_k5;
            self.rata_diff_sample = (rinput_sample - self.rata_dry_sample) / 2.0;
            self.rata_diff_sample += self.rata_half_diff_sample;
            self.rata_diff_sample -= self.rata_last_diff_sample;
            rinput_sample = self.rata_dry_sample;
            rinput_sample += self.rata_diff_sample;
            lata_lowpass += lata_halfway_lowpass;
            rata_lowpass += rata_halfway_lowpass;
            let randy: f64 = f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.0555;
            match self.bflip {
                1 => {
                    self.liir_head_bump_a += lata_lowpass * bass_gain;
                    crate::math::cubic_feedback(&mut self.liir_head_bump_a, head_bump_freq);
                    self.liir_head_bump_a = (1.0 - randy) * self.liir_head_bump_a
                        + (if precision.is_single() {
                            randy * 0.5
                        } else {
                            randy
                        }) * self.liir_head_bump_b
                        + (if precision.is_single() {
                            randy * 0.5
                        } else {
                            randy
                        }) * self.liir_head_bump_c;
                    self.riir_head_bump_a += rata_lowpass * bass_gain;
                    crate::math::cubic_feedback(&mut self.riir_head_bump_a, head_bump_freq);
                    self.riir_head_bump_a = (1.0 - randy) * self.riir_head_bump_a
                        + (if precision.is_single() {
                            randy * 0.5
                        } else {
                            randy
                        }) * self.riir_head_bump_b
                        + (if precision.is_single() {
                            randy * 0.5
                        } else {
                            randy
                        }) * self.riir_head_bump_c;
                }
                2 => {
                    self.liir_head_bump_b += lata_lowpass * bass_gain;
                    crate::math::cubic_feedback(&mut self.liir_head_bump_b, head_bump_freq);
                    self.liir_head_bump_b = (if precision.is_single() {
                        randy * 0.5
                    } else {
                        randy
                    }) * self.liir_head_bump_a
                        + (1.0 - randy) * self.liir_head_bump_b
                        + (if precision.is_single() {
                            randy * 0.5
                        } else {
                            randy
                        }) * self.liir_head_bump_c;
                    self.riir_head_bump_b += rata_lowpass * bass_gain;
                    crate::math::cubic_feedback(&mut self.riir_head_bump_b, head_bump_freq);
                    self.riir_head_bump_b = (if precision.is_single() {
                        randy * 0.5
                    } else {
                        randy
                    }) * self.riir_head_bump_a
                        + (1.0 - randy) * self.riir_head_bump_b
                        + (if precision.is_single() {
                            randy * 0.5
                        } else {
                            randy
                        }) * self.riir_head_bump_c;
                }
                3 => {
                    self.liir_head_bump_c += lata_lowpass * bass_gain;
                    crate::math::cubic_feedback(&mut self.liir_head_bump_c, head_bump_freq);
                    self.liir_head_bump_c = (if precision.is_single() {
                        randy * 0.5
                    } else {
                        randy
                    }) * self.liir_head_bump_a
                        + (if precision.is_single() {
                            randy * 0.5
                        } else {
                            randy
                        }) * self.liir_head_bump_b
                        + (1.0 - randy) * self.liir_head_bump_c;
                    self.riir_head_bump_c += rata_lowpass * bass_gain;
                    crate::math::cubic_feedback(&mut self.riir_head_bump_c, head_bump_freq);
                    self.riir_head_bump_c = (if precision.is_single() {
                        randy * 0.5
                    } else {
                        randy
                    }) * self.riir_head_bump_a
                        + (if precision.is_single() {
                            randy * 0.5
                        } else {
                            randy
                        }) * self.riir_head_bump_b
                        + (1.0 - randy) * self.riir_head_bump_c;
                }
                _ => {}
            }
            let l_head_bump: f64 =
                self.liir_head_bump_a + self.liir_head_bump_b + self.liir_head_bump_c;
            let r_head_bump: f64 =
                self.riir_head_bump_a + self.riir_head_bump_b + self.riir_head_bump_c;
            let mut l_sub_bump = f64::abs(l_head_bump);
            let mut r_sub_bump = f64::abs(r_head_bump);
            if l_head_bump > 0.0 {
                if self.l_was_negative {
                    self.l_sub_octave = !self.l_sub_octave;
                }
                self.l_was_negative = false;
            } else {
                self.l_was_negative = true;
            }
            if r_head_bump > 0.0 {
                if self.r_was_negative {
                    self.r_sub_octave = !self.r_sub_octave;
                }
                self.r_was_negative = false;
            } else {
                self.r_was_negative = true;
            }
            if !self.l_sub_octave {
                l_sub_bump = -l_sub_bump;
            }
            if !self.r_sub_octave {
                r_sub_bump = -r_sub_bump;
            }
            match self.bflip {
                1 => {
                    self.liir_sub_bump_a += l_sub_bump * sub_gain;
                    crate::math::cubic_feedback(&mut self.liir_sub_bump_a, sub_bump_freq);
                    self.liir_sub_bump_a = (1.0 - randy) * self.liir_sub_bump_a
                        + (if precision.is_single() {
                            randy * 0.5
                        } else {
                            randy
                        }) * self.liir_sub_bump_b
                        + (if precision.is_single() {
                            randy * 0.5
                        } else {
                            randy
                        }) * self.liir_sub_bump_c;
                    self.riir_sub_bump_a += r_sub_bump * sub_gain;
                    crate::math::cubic_feedback(&mut self.riir_sub_bump_a, sub_bump_freq);
                    self.riir_sub_bump_a = (1.0 - randy) * self.riir_sub_bump_a
                        + (if precision.is_single() {
                            randy * 0.5
                        } else {
                            randy
                        }) * self.riir_sub_bump_b
                        + (if precision.is_single() {
                            randy * 0.5
                        } else {
                            randy
                        }) * self.riir_sub_bump_c;
                }
                2 => {
                    self.liir_sub_bump_b += l_sub_bump * sub_gain;
                    crate::math::cubic_feedback(&mut self.liir_sub_bump_b, sub_bump_freq);
                    self.liir_sub_bump_b = (if precision.is_single() {
                        randy * 0.5
                    } else {
                        randy
                    }) * self.liir_sub_bump_a
                        + (1.0 - randy) * self.liir_sub_bump_b
                        + (if precision.is_single() {
                            randy * 0.5
                        } else {
                            randy
                        }) * self.liir_sub_bump_c;
                    self.riir_sub_bump_b += r_sub_bump * sub_gain;
                    crate::math::cubic_feedback(&mut self.riir_sub_bump_b, sub_bump_freq);
                    self.riir_sub_bump_b = (if precision.is_single() {
                        randy * 0.5
                    } else {
                        randy
                    }) * self.riir_sub_bump_a
                        + (1.0 - randy) * self.riir_sub_bump_b
                        + (if precision.is_single() {
                            randy * 0.5
                        } else {
                            randy
                        }) * self.riir_sub_bump_c;
                }
                3 => {
                    self.liir_sub_bump_c += l_sub_bump * sub_gain;
                    crate::math::cubic_feedback(&mut self.liir_sub_bump_c, sub_bump_freq);
                    self.liir_sub_bump_c = (if precision.is_single() {
                        randy * 0.5
                    } else {
                        randy
                    }) * self.liir_sub_bump_a
                        + (if precision.is_single() {
                            randy * 0.5
                        } else {
                            randy
                        }) * self.liir_sub_bump_b
                        + (1.0 - randy) * self.liir_sub_bump_c;
                    self.riir_sub_bump_c += r_sub_bump * sub_gain;
                    crate::math::cubic_feedback(&mut self.riir_sub_bump_c, sub_bump_freq);
                    self.riir_sub_bump_c = (if precision.is_single() {
                        randy * 0.5
                    } else {
                        randy
                    }) * self.riir_sub_bump_a
                        + (if precision.is_single() {
                            randy * 0.5
                        } else {
                            randy
                        }) * self.riir_sub_bump_b
                        + (1.0 - randy) * self.riir_sub_bump_c;
                }
                _ => {}
            }
            l_sub_bump = self.liir_sub_bump_a + self.liir_sub_bump_b + self.liir_sub_bump_c;
            r_sub_bump = self.riir_sub_bump_a + self.riir_sub_bump_b + self.riir_sub_bump_c;
            self.flip = !self.flip;
            self.bflip += 1;
            if self.bflip < 1 || self.bflip > 3 {
                self.bflip = 1;
            }
            linput_sample *= driveoutput;
            rinput_sample *= driveoutput;
            correction = self.lata_dry_sample * dry;
            correction += l_head_bump * bass_out_gain;
            correction += l_sub_bump * sub_out_gain;
            linput_sample += correction;
            correction = self.rata_dry_sample * dry;
            correction += r_head_bump * bass_out_gain;
            correction += r_sub_bump * sub_out_gain;
            rinput_sample += correction;
            temp_sample = linput_sample;
            self.liir_sample_a =
                self.liir_sample_a * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.liir_sample_a;
            correction = self.liir_sample_a;
            self.liir_sample_b =
                self.liir_sample_b * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.liir_sample_b;
            correction += self.liir_sample_b;
            self.liir_sample_c =
                self.liir_sample_c * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.liir_sample_c;
            correction += self.liir_sample_c;
            self.liir_sample_d =
                self.liir_sample_d * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.liir_sample_d;
            correction += self.liir_sample_d;
            self.liir_sample_e =
                self.liir_sample_e * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.liir_sample_e;
            correction += self.liir_sample_e;
            self.liir_sample_f =
                self.liir_sample_f * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.liir_sample_f;
            correction += self.liir_sample_f;
            self.liir_sample_g =
                self.liir_sample_g * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.liir_sample_g;
            correction += self.liir_sample_g;
            self.liir_sample_h =
                self.liir_sample_h * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.liir_sample_h;
            correction += self.liir_sample_h;
            self.liir_sample_i =
                self.liir_sample_i * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.liir_sample_i;
            correction += self.liir_sample_i;
            self.liir_sample_j =
                self.liir_sample_j * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.liir_sample_j;
            correction += self.liir_sample_j;
            self.liir_sample_k =
                self.liir_sample_k * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.liir_sample_k;
            correction += self.liir_sample_k;
            self.liir_sample_l =
                self.liir_sample_l * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.liir_sample_l;
            correction += self.liir_sample_l;
            self.liir_sample_m =
                self.liir_sample_m * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.liir_sample_m;
            correction += self.liir_sample_m;
            self.liir_sample_n =
                self.liir_sample_n * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.liir_sample_n;
            correction += self.liir_sample_n;
            self.liir_sample_o =
                self.liir_sample_o * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.liir_sample_o;
            correction += self.liir_sample_o;
            self.liir_sample_p =
                self.liir_sample_p * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.liir_sample_p;
            correction += self.liir_sample_p;
            self.liir_sample_q =
                self.liir_sample_q * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.liir_sample_q;
            correction += self.liir_sample_q;
            self.liir_sample_r =
                self.liir_sample_r * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.liir_sample_r;
            correction += self.liir_sample_r;
            self.liir_sample_s =
                self.liir_sample_s * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.liir_sample_s;
            correction += self.liir_sample_s;
            self.liir_sample_t =
                self.liir_sample_t * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.liir_sample_t;
            correction += self.liir_sample_t;
            self.liir_sample_u =
                self.liir_sample_u * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.liir_sample_u;
            correction += self.liir_sample_u;
            self.liir_sample_v =
                self.liir_sample_v * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.liir_sample_v;
            correction += self.liir_sample_v;
            self.liir_sample_w =
                self.liir_sample_w * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.liir_sample_w;
            correction += self.liir_sample_w;
            self.liir_sample_x =
                self.liir_sample_x * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.liir_sample_x;
            correction += self.liir_sample_x;
            self.liir_sample_y =
                self.liir_sample_y * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.liir_sample_y;
            correction += self.liir_sample_y;
            self.liir_sample_z =
                self.liir_sample_z * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;

            correction += self.liir_sample_z;
            linput_sample -= correction;
            temp_sample = rinput_sample;
            self.riir_sample_a =
                self.riir_sample_a * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.riir_sample_a;
            correction = self.riir_sample_a;
            self.riir_sample_b =
                self.riir_sample_b * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.riir_sample_b;
            correction += self.riir_sample_b;
            self.riir_sample_c =
                self.riir_sample_c * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.riir_sample_c;
            correction += self.riir_sample_c;
            self.riir_sample_d =
                self.riir_sample_d * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.riir_sample_d;
            correction += self.riir_sample_d;
            self.riir_sample_e =
                self.riir_sample_e * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.riir_sample_e;
            correction += self.riir_sample_e;
            self.riir_sample_f =
                self.riir_sample_f * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.riir_sample_f;
            correction += self.riir_sample_f;
            self.riir_sample_g =
                self.riir_sample_g * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.riir_sample_g;
            correction += self.riir_sample_g;
            self.riir_sample_h =
                self.riir_sample_h * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.riir_sample_h;
            correction += self.riir_sample_h;
            self.riir_sample_i =
                self.riir_sample_i * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.riir_sample_i;
            correction += self.riir_sample_i;
            self.riir_sample_j =
                self.riir_sample_j * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.riir_sample_j;
            correction += self.riir_sample_j;
            self.riir_sample_k =
                self.riir_sample_k * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.riir_sample_k;
            correction += self.riir_sample_k;
            self.riir_sample_l =
                self.riir_sample_l * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.riir_sample_l;
            correction += self.riir_sample_l;
            self.riir_sample_m =
                self.riir_sample_m * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.riir_sample_m;
            correction += self.riir_sample_m;
            self.riir_sample_n =
                self.riir_sample_n * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.riir_sample_n;
            correction += self.riir_sample_n;
            self.riir_sample_o =
                self.riir_sample_o * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.riir_sample_o;
            correction += self.riir_sample_o;
            self.riir_sample_p =
                self.riir_sample_p * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.riir_sample_p;
            correction += self.riir_sample_p;
            self.riir_sample_q =
                self.riir_sample_q * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.riir_sample_q;
            correction += self.riir_sample_q;
            self.riir_sample_r =
                self.riir_sample_r * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.riir_sample_r;
            correction += self.riir_sample_r;
            self.riir_sample_s =
                self.riir_sample_s * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.riir_sample_s;
            correction += self.riir_sample_s;
            self.riir_sample_t =
                self.riir_sample_t * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.riir_sample_t;
            correction += self.riir_sample_t;
            self.riir_sample_u =
                self.riir_sample_u * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.riir_sample_u;
            correction += self.riir_sample_u;
            self.riir_sample_v =
                self.riir_sample_v * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.riir_sample_v;
            correction += self.riir_sample_v;
            self.riir_sample_w =
                self.riir_sample_w * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.riir_sample_w;
            correction += self.riir_sample_w;
            self.riir_sample_x =
                self.riir_sample_x * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.riir_sample_x;
            correction += self.riir_sample_x;
            self.riir_sample_y =
                self.riir_sample_y * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;
            temp_sample -= self.riir_sample_y;
            correction += self.riir_sample_y;
            self.riir_sample_z =
                self.riir_sample_z * (1.0 - iir_hp_amount) + temp_sample * iir_hp_amount;

            correction += self.riir_sample_z;
            rinput_sample -= correction;
            crate::noise::xorshift(&mut self.noise.left);
            crate::noise::xorshift(&mut self.noise.right);
            if precision.is_single() {
                crate::noise::dither(&mut linput_sample, self.noise.left, 5.5e-36);
                crate::noise::dither(&mut rinput_sample, self.noise.right, 5.5e-36);
            }
            *left_sample = linput_sample;
            *right_sample = rinput_sample;
        }
    }
}
