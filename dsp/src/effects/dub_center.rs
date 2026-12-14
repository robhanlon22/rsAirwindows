//! DubCenter · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DubCenter",
    "rsdbct",
    &[
        Parameter::new("TGrind", 0.9),
        Parameter::new("Grd/Out", 0.5).linear(-1.0, 1.0),
        Parameter::new("XOver", 0.74),
        Parameter::new("BsDrive", 1.0),
        Parameter::new("BsVoice", 0.95),
        Parameter::new("BassOut", 0.5).linear(-1.0, 1.0),
        Parameter::new("SbDrive", 0.2),
        Parameter::new("SbVoice", 0.2),
        Parameter::new("SubOut", 0.5).linear(-1.0, 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    iir_drive_sample_al: f64,
    iir_drive_sample_bl: f64,
    iir_drive_sample_cl: f64,
    iir_drive_sample_dl: f64,
    iir_drive_sample_el: f64,
    iir_drive_sample_fl: f64,
    iir_drive_sample_ar: f64,
    iir_drive_sample_br: f64,
    iir_drive_sample_cr: f64,
    iir_drive_sample_dr: f64,
    iir_drive_sample_er: f64,
    iir_drive_sample_fr: f64,
    flip: bool,
    bflip: i32,
    was_negative: bool,
    sub_octave: bool,
    iir_head_bump_a: f64,
    iir_head_bump_b: f64,
    iir_head_bump_c: f64,
    iir_sub_bump_a: f64,
    iir_sub_bump_b: f64,
    iir_sub_bump_c: f64,
    last_head_bump: f64,
    last_sub_bump: f64,
    iir_sample_a: f64,
    iir_sample_b: f64,
    iir_sample_c: f64,
    iir_sample_d: f64,
    iir_sample_e: f64,
    iir_sample_f: f64,
    iir_sample_g: f64,
    iir_sample_h: f64,
    iir_sample_i: f64,
    iir_sample_j: f64,
    iir_sample_k: f64,
    iir_sample_l: f64,
    iir_sample_m: f64,
    iir_sample_n: f64,
    iir_sample_o: f64,
    iir_sample_p: f64,
    iir_sample_q: f64,
    iir_sample_r: f64,
    iir_sample_s: f64,
    iir_sample_t: f64,
    iir_sample_u: f64,
    iir_sample_v: f64,
    iir_sample_w: f64,
    iir_sample_x: f64,
    iir_sample_y: f64,
    iir_sample_z: f64,
    osc_gate: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            iir_drive_sample_al: 0.0,
            iir_drive_sample_bl: 0.0,
            iir_drive_sample_cl: 0.0,
            iir_drive_sample_dl: 0.0,
            iir_drive_sample_el: 0.0,
            iir_drive_sample_fl: 0.0,
            iir_drive_sample_ar: 0.0,
            iir_drive_sample_br: 0.0,
            iir_drive_sample_cr: 0.0,
            iir_drive_sample_dr: 0.0,
            iir_drive_sample_er: 0.0,
            iir_drive_sample_fr: 0.0,
            flip: false,
            bflip: 0,
            was_negative: false,
            sub_octave: false,
            iir_head_bump_a: 0.0,
            iir_head_bump_b: 0.0,
            iir_head_bump_c: 0.0,
            iir_sub_bump_a: 0.0,
            iir_sub_bump_b: 0.0,
            iir_sub_bump_c: 0.0,
            last_head_bump: 0.0,
            last_sub_bump: 0.0,
            iir_sample_a: 0.0,
            iir_sample_b: 0.0,
            iir_sample_c: 0.0,
            iir_sample_d: 0.0,
            iir_sample_e: 0.0,
            iir_sample_f: 0.0,
            iir_sample_g: 0.0,
            iir_sample_h: 0.0,
            iir_sample_i: 0.0,
            iir_sample_j: 0.0,
            iir_sample_k: 0.0,
            iir_sample_l: 0.0,
            iir_sample_m: 0.0,
            iir_sample_n: 0.0,
            iir_sample_o: 0.0,
            iir_sample_p: 0.0,
            iir_sample_q: 0.0,
            iir_sample_r: 0.0,
            iir_sample_s: 0.0,
            iir_sample_t: 0.0,
            iir_sample_u: 0.0,
            iir_sample_v: 0.0,
            iir_sample_w: 0.0,
            iir_sample_x: 0.0,
            iir_sample_y: 0.0,
            iir_sample_z: 0.0,
            osc_gate: 1.0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<10> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_t_grind, control_grd_out, control_x_over, control_bs_drive, control_bs_voice, control_bass_out, control_sb_drive, control_sb_voice, control_sub_out, control_dry_wet] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let driveone = f64::powf(f64::from(control_t_grind) * 3.0, 2.0);
        let driveoutput = f64::from(control_grd_out) * 2.0 - 1.0;
        let iir_amount = (f64::from(control_x_over) * 0.33 + 0.1) / overallscale;
        let mut ata_lowpass_l: f64;
        let mut ata_lowpass_r: f64;
        let mut ata_lowpass: f64;
        let mut randy: f64;
        let mut invrandy: f64;
        let mut head_bump: f64 = 0.0;
        let bass_gain = f64::from(control_bs_drive) * 0.1;
        let head_bump_freq = (f64::from(control_bs_voice) * 0.1 + 0.0001) / overallscale;
        let iir_bmount: f64 = head_bump_freq / 44.1;
        let alt_bmount: f64 = 1.0 - iir_bmount;
        let bass_out_gain = f64::from(control_bass_out) * 2.0 - 1.0;
        let mut sub_bump: f64;
        let sub_gain = f64::from(control_sb_drive) * 0.1;
        let sub_bump_freq = (f64::from(control_sb_voice) * 0.1 + 0.0001) / overallscale;
        let iir_cmount: f64 = sub_bump_freq / 44.1;
        let alt_cmount: f64 = 1.0 - iir_cmount;
        let sub_out_gain = f64::from(control_sub_out) * 2.0 - 1.0;
        let mut clamp: f64;
        let mut out: f64;
        let fuzz: f64 = 0.111;
        let wet = f64::from(control_dry_wet);
        let glitch: f64 = 0.6;
        let mut temp_sample: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.osc_gate += f64::abs((input_sample_l + input_sample_r) * 5.0);
            self.osc_gate -= 0.001;
            self.osc_gate = self.osc_gate.clamp(0.0, 1.0);
            clamp = 1.0 - self.osc_gate;
            clamp *= 1e-05;
            if self.flip {
                temp_sample = input_sample_l;
                self.iir_drive_sample_al =
                    self.iir_drive_sample_al * (1.0 - iir_amount) + input_sample_l * iir_amount;
                input_sample_l -= self.iir_drive_sample_al;
                self.iir_drive_sample_cl =
                    self.iir_drive_sample_cl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                input_sample_l -= self.iir_drive_sample_cl;
                self.iir_drive_sample_el =
                    self.iir_drive_sample_el * (1.0 - iir_amount) + input_sample_l * iir_amount;
                input_sample_l -= self.iir_drive_sample_el;
                ata_lowpass_l = temp_sample - input_sample_l;
                temp_sample = input_sample_r;
                self.iir_drive_sample_ar =
                    self.iir_drive_sample_ar * (1.0 - iir_amount) + input_sample_r * iir_amount;
                input_sample_r -= self.iir_drive_sample_ar;
                self.iir_drive_sample_cr =
                    self.iir_drive_sample_cr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                input_sample_r -= self.iir_drive_sample_cr;
                self.iir_drive_sample_er =
                    self.iir_drive_sample_er * (1.0 - iir_amount) + input_sample_r * iir_amount;
                input_sample_r -= self.iir_drive_sample_er;
                ata_lowpass_r = temp_sample - input_sample_r;
            } else {
                temp_sample = input_sample_l;
                self.iir_drive_sample_bl =
                    self.iir_drive_sample_bl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                input_sample_l -= self.iir_drive_sample_bl;
                self.iir_drive_sample_dl =
                    self.iir_drive_sample_dl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                input_sample_l -= self.iir_drive_sample_dl;
                self.iir_drive_sample_fl =
                    self.iir_drive_sample_fl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                input_sample_l -= self.iir_drive_sample_fl;
                ata_lowpass_l = temp_sample - input_sample_l;
                temp_sample = input_sample_r;
                self.iir_drive_sample_br =
                    self.iir_drive_sample_br * (1.0 - iir_amount) + input_sample_r * iir_amount;
                input_sample_r -= self.iir_drive_sample_br;
                self.iir_drive_sample_dr =
                    self.iir_drive_sample_dr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                input_sample_r -= self.iir_drive_sample_dr;
                self.iir_drive_sample_fr =
                    self.iir_drive_sample_fr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                input_sample_r -= self.iir_drive_sample_fr;
                ata_lowpass_r = temp_sample - input_sample_r;
            }
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            out = driveone;
            while out > glitch {
                out -= glitch;
                input_sample_l -= input_sample_l
                    * (f64::abs(input_sample_l) * glitch)
                    * (f64::abs(input_sample_l) * glitch);
                input_sample_l *= 1.0 + glitch;
            }
            input_sample_l -= input_sample_l
                * (f64::abs(input_sample_l) * out)
                * (f64::abs(input_sample_l) * out);
            input_sample_l *= 1.0 + out;
            out = driveone;
            while out > glitch {
                out -= glitch;
                input_sample_r -= input_sample_r
                    * (f64::abs(input_sample_r) * glitch)
                    * (f64::abs(input_sample_r) * glitch);
                input_sample_r *= 1.0 + glitch;
            }
            input_sample_r -= input_sample_r
                * (f64::abs(input_sample_r) * out)
                * (f64::abs(input_sample_r) * out);
            input_sample_r *= 1.0 + out;
            ata_lowpass = (ata_lowpass_l + ata_lowpass_r) / 2.0;
            if ata_lowpass > 0.0 {
                if self.was_negative {
                    self.sub_octave = !self.sub_octave;
                }
                self.was_negative = false;
            } else {
                self.was_negative = true;
            }
            randy = f64::from(self.noise.left) / crate::noise::UINT_MAX * fuzz;
            invrandy = 1.0 - randy;
            randy /= 2.0;
            self.iir_sample_a = self.iir_sample_a * alt_bmount + ata_lowpass * iir_bmount;
            ata_lowpass -= self.iir_sample_a;
            self.iir_sample_b = self.iir_sample_b * alt_bmount + ata_lowpass * iir_bmount;
            ata_lowpass -= self.iir_sample_b;
            self.iir_sample_c = self.iir_sample_c * alt_bmount + ata_lowpass * iir_bmount;
            ata_lowpass -= self.iir_sample_c;
            self.iir_sample_d = self.iir_sample_d * alt_bmount + ata_lowpass * iir_bmount;
            ata_lowpass -= self.iir_sample_d;
            self.iir_sample_e = self.iir_sample_e * alt_bmount + ata_lowpass * iir_bmount;
            ata_lowpass -= self.iir_sample_e;
            self.iir_sample_f = self.iir_sample_f * alt_bmount + ata_lowpass * iir_bmount;
            ata_lowpass -= self.iir_sample_f;
            self.iir_sample_g = self.iir_sample_g * alt_bmount + ata_lowpass * iir_bmount;
            ata_lowpass -= self.iir_sample_g;
            self.iir_sample_h = self.iir_sample_h * alt_bmount + ata_lowpass * iir_bmount;
            ata_lowpass -= self.iir_sample_h;
            self.iir_sample_i = self.iir_sample_i * alt_bmount + ata_lowpass * iir_bmount;
            ata_lowpass -= self.iir_sample_i;
            self.iir_sample_j = self.iir_sample_j * alt_bmount + ata_lowpass * iir_bmount;
            ata_lowpass -= self.iir_sample_j;
            self.iir_sample_k = self.iir_sample_k * alt_bmount + ata_lowpass * iir_bmount;
            ata_lowpass -= self.iir_sample_k;
            self.iir_sample_l = self.iir_sample_l * alt_bmount + ata_lowpass * iir_bmount;
            ata_lowpass -= self.iir_sample_l;
            self.iir_sample_m = self.iir_sample_m * alt_bmount + ata_lowpass * iir_bmount;
            ata_lowpass -= self.iir_sample_m;
            self.iir_sample_n = self.iir_sample_n * alt_bmount + ata_lowpass * iir_bmount;
            ata_lowpass -= self.iir_sample_n;
            self.iir_sample_o = self.iir_sample_o * alt_bmount + ata_lowpass * iir_bmount;
            ata_lowpass -= self.iir_sample_o;
            self.iir_sample_p = self.iir_sample_p * alt_bmount + ata_lowpass * iir_bmount;
            ata_lowpass -= self.iir_sample_p;
            self.iir_sample_q = self.iir_sample_q * alt_bmount + ata_lowpass * iir_bmount;
            ata_lowpass -= self.iir_sample_q;
            self.iir_sample_r = self.iir_sample_r * alt_bmount + ata_lowpass * iir_bmount;
            ata_lowpass -= self.iir_sample_r;
            self.iir_sample_s = self.iir_sample_s * alt_bmount + ata_lowpass * iir_bmount;
            ata_lowpass -= self.iir_sample_s;
            self.iir_sample_t = self.iir_sample_t * alt_bmount + ata_lowpass * iir_bmount;
            ata_lowpass -= self.iir_sample_t;
            self.iir_sample_u = self.iir_sample_u * alt_bmount + ata_lowpass * iir_bmount;
            ata_lowpass -= self.iir_sample_u;
            self.iir_sample_v = self.iir_sample_v * alt_bmount + ata_lowpass * iir_bmount;
            ata_lowpass -= self.iir_sample_v;
            match self.bflip {
                1 => {
                    self.iir_head_bump_a += ata_lowpass * bass_gain;
                    crate::math::cubic_feedback(&mut self.iir_head_bump_a, head_bump_freq);
                    self.iir_head_bump_a = invrandy * self.iir_head_bump_a
                        + randy * self.iir_head_bump_b
                        + randy * self.iir_head_bump_c;
                    if self.iir_head_bump_a > 0.0 {
                        self.iir_head_bump_a -= clamp;
                    }
                    if self.iir_head_bump_a < 0.0 {
                        self.iir_head_bump_a += clamp;
                    }
                    head_bump = self.iir_head_bump_a;
                }
                2 => {
                    self.iir_head_bump_b += ata_lowpass * bass_gain;
                    crate::math::cubic_feedback(&mut self.iir_head_bump_b, head_bump_freq);
                    self.iir_head_bump_b = randy * self.iir_head_bump_a
                        + invrandy * self.iir_head_bump_b
                        + randy * self.iir_head_bump_c;
                    if self.iir_head_bump_b > 0.0 {
                        self.iir_head_bump_b -= clamp;
                    }
                    if self.iir_head_bump_b < 0.0 {
                        self.iir_head_bump_b += clamp;
                    }
                    head_bump = self.iir_head_bump_b;
                }
                3 => {
                    self.iir_head_bump_c += ata_lowpass * bass_gain;
                    crate::math::cubic_feedback(&mut self.iir_head_bump_c, head_bump_freq);
                    self.iir_head_bump_c = randy * self.iir_head_bump_a
                        + randy * self.iir_head_bump_b
                        + invrandy * self.iir_head_bump_c;
                    if self.iir_head_bump_c > 0.0 {
                        self.iir_head_bump_c -= clamp;
                    }
                    if self.iir_head_bump_c < 0.0 {
                        self.iir_head_bump_c += clamp;
                    }
                    head_bump = self.iir_head_bump_c;
                }
                _ => {}
            }
            self.iir_sample_w = self.iir_sample_w * alt_bmount + head_bump * iir_bmount;
            head_bump -= self.iir_sample_w;
            self.iir_sample_x = self.iir_sample_x * alt_bmount + head_bump * iir_bmount;
            head_bump -= self.iir_sample_x;
            sub_bump = head_bump;
            self.iir_sample_y = self.iir_sample_y * alt_cmount + sub_bump * iir_cmount;
            sub_bump -= self.iir_sample_y;
            sub_bump = f64::abs(sub_bump);
            if !self.sub_octave {
                sub_bump = -sub_bump;
            }
            match self.bflip {
                1 => {
                    self.iir_sub_bump_a += sub_bump * sub_gain;
                    crate::math::cubic_feedback(&mut self.iir_sub_bump_a, sub_bump_freq);
                    self.iir_sub_bump_a = invrandy * self.iir_sub_bump_a
                        + randy * self.iir_sub_bump_b
                        + randy * self.iir_sub_bump_c;
                    if self.iir_sub_bump_a > 0.0 {
                        self.iir_sub_bump_a -= clamp;
                    }
                    if self.iir_sub_bump_a < 0.0 {
                        self.iir_sub_bump_a += clamp;
                    }
                    sub_bump = self.iir_sub_bump_a;
                }
                2 => {
                    self.iir_sub_bump_b += sub_bump * sub_gain;
                    crate::math::cubic_feedback(&mut self.iir_sub_bump_b, sub_bump_freq);
                    self.iir_sub_bump_b = randy * self.iir_sub_bump_a
                        + invrandy * self.iir_sub_bump_b
                        + randy * self.iir_sub_bump_c;
                    if self.iir_sub_bump_b > 0.0 {
                        self.iir_sub_bump_b -= clamp;
                    }
                    if self.iir_sub_bump_b < 0.0 {
                        self.iir_sub_bump_b += clamp;
                    }
                    sub_bump = self.iir_sub_bump_b;
                }
                3 => {
                    self.iir_sub_bump_c += sub_bump * sub_gain;
                    crate::math::cubic_feedback(&mut self.iir_sub_bump_c, sub_bump_freq);
                    self.iir_sub_bump_c = randy * self.iir_sub_bump_a
                        + randy * self.iir_sub_bump_b
                        + invrandy * self.iir_sub_bump_c;
                    if self.iir_sub_bump_c > 0.0 {
                        self.iir_sub_bump_c -= clamp;
                    }
                    if self.iir_sub_bump_c < 0.0 {
                        self.iir_sub_bump_c += clamp;
                    }
                    sub_bump = self.iir_sub_bump_c;
                }
                _ => {}
            }
            self.iir_sample_z = self.iir_sample_z * alt_cmount + sub_bump * iir_cmount;
            sub_bump -= self.iir_sample_z;
            input_sample_l *= driveoutput;
            input_sample_r *= driveoutput;
            input_sample_l += (head_bump + self.last_head_bump) * bass_out_gain;
            input_sample_l += (sub_bump + self.last_sub_bump) * sub_out_gain;
            input_sample_r += (head_bump + self.last_head_bump) * bass_out_gain;
            input_sample_r += (sub_bump + self.last_sub_bump) * sub_out_gain;
            self.last_head_bump = head_bump;
            self.last_sub_bump = sub_bump;
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            self.flip = !self.flip;
            self.bflip += 1;
            if self.bflip < 1 || self.bflip > 3 {
                self.bflip = 1;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
