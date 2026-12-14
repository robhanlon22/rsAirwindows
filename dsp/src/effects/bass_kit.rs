//! BassKit · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BassKit",
    "rsbskt",
    &[
        Parameter::new("Drive", 0.5),
        Parameter::new("Voicing", 0.5),
        Parameter::new("BassOut", 0.5).linear(-1.0, 1.0),
        Parameter::new("SubOut", 0.5).linear(-1.0, 1.0),
    ],
);

#[derive(Debug)]
struct State {
    iir_drive_sample_a: f64,
    iir_drive_sample_b: f64,
    iir_drive_sample_c: f64,
    iir_drive_sample_d: f64,
    iir_drive_sample_e: f64,
    iir_drive_sample_f: f64,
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
            iir_drive_sample_a: 0.0,
            iir_drive_sample_b: 0.0,
            iir_drive_sample_c: 0.0,
            iir_drive_sample_d: 0.0,
            iir_drive_sample_e: 0.0,
            iir_drive_sample_f: 0.0,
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

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_drive, control_voicing, control_bass_out, control_sub_out] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut ata_lowpass: f64;
        let mut randy: f64;
        let mut invrandy: f64;
        let mut head_bump: f64 = 0.0;
        let bass_gain = f64::from(control_drive) * 0.1;
        let head_bump_freq = (f64::from(control_voicing) * 0.1 + 0.02) / overallscale;
        let iir_amount: f64 = head_bump_freq / 44.1;
        let bass_out_gain: f64 = (f64::from(control_bass_out) * 2.0 - 1.0)
            * f64::abs(f64::from(control_bass_out) * 2.0 - 1.0);
        let mut sub_bump: f64;
        let sub_out_gain: f64 = (f64::from(control_sub_out) * 2.0 - 1.0)
            * f64::abs(f64::from(control_sub_out) * 2.0 - 1.0)
            * 4.0;
        let mut clamp: f64;
        let fuzz: f64 = 0.111;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            ata_lowpass = (input_sample_l + input_sample_r) / 2.0;
            self.iir_drive_sample_a =
                self.iir_drive_sample_a * (1.0 - head_bump_freq) + ata_lowpass * head_bump_freq;
            ata_lowpass = self.iir_drive_sample_a;
            self.iir_drive_sample_b =
                self.iir_drive_sample_b * (1.0 - head_bump_freq) + ata_lowpass * head_bump_freq;
            ata_lowpass = self.iir_drive_sample_b;
            self.osc_gate += f64::abs(ata_lowpass * 10.0);
            self.osc_gate -= 0.001;
            self.osc_gate = self.osc_gate.clamp(0.0, 1.0);
            clamp = 1.0 - self.osc_gate;
            clamp *= 1e-05;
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
            self.iir_sample_a = self.iir_sample_a * (1.0 - iir_amount) + ata_lowpass * iir_amount;
            ata_lowpass -= self.iir_sample_a;
            self.iir_sample_b = self.iir_sample_b * (1.0 - iir_amount) + ata_lowpass * iir_amount;
            ata_lowpass -= self.iir_sample_b;
            self.iir_sample_c = self.iir_sample_c * (1.0 - iir_amount) + ata_lowpass * iir_amount;
            ata_lowpass -= self.iir_sample_c;
            self.iir_sample_d = self.iir_sample_d * (1.0 - iir_amount) + ata_lowpass * iir_amount;
            ata_lowpass -= self.iir_sample_d;
            self.iir_sample_e = self.iir_sample_e * (1.0 - iir_amount) + ata_lowpass * iir_amount;
            ata_lowpass -= self.iir_sample_e;
            self.iir_sample_f = self.iir_sample_f * (1.0 - iir_amount) + ata_lowpass * iir_amount;
            ata_lowpass -= self.iir_sample_f;
            self.iir_sample_g = self.iir_sample_g * (1.0 - iir_amount) + ata_lowpass * iir_amount;
            ata_lowpass -= self.iir_sample_g;
            self.iir_sample_h = self.iir_sample_h * (1.0 - iir_amount) + ata_lowpass * iir_amount;
            ata_lowpass -= self.iir_sample_h;
            self.iir_sample_i = self.iir_sample_i * (1.0 - iir_amount) + ata_lowpass * iir_amount;
            ata_lowpass -= self.iir_sample_i;
            self.iir_sample_j = self.iir_sample_j * (1.0 - iir_amount) + ata_lowpass * iir_amount;
            ata_lowpass -= self.iir_sample_j;
            self.iir_sample_k = self.iir_sample_k * (1.0 - iir_amount) + ata_lowpass * iir_amount;
            ata_lowpass -= self.iir_sample_k;
            self.iir_sample_l = self.iir_sample_l * (1.0 - iir_amount) + ata_lowpass * iir_amount;
            ata_lowpass -= self.iir_sample_l;
            self.iir_sample_m = self.iir_sample_m * (1.0 - iir_amount) + ata_lowpass * iir_amount;
            ata_lowpass -= self.iir_sample_m;
            self.iir_sample_n = self.iir_sample_n * (1.0 - iir_amount) + ata_lowpass * iir_amount;
            ata_lowpass -= self.iir_sample_n;
            self.iir_sample_o = self.iir_sample_o * (1.0 - iir_amount) + ata_lowpass * iir_amount;
            ata_lowpass -= self.iir_sample_o;
            self.iir_sample_p = self.iir_sample_p * (1.0 - iir_amount) + ata_lowpass * iir_amount;
            ata_lowpass -= self.iir_sample_p;
            self.iir_sample_q = self.iir_sample_q * (1.0 - iir_amount) + ata_lowpass * iir_amount;
            ata_lowpass -= self.iir_sample_q;
            self.iir_sample_r = self.iir_sample_r * (1.0 - iir_amount) + ata_lowpass * iir_amount;
            ata_lowpass -= self.iir_sample_r;
            self.iir_sample_s = self.iir_sample_s * (1.0 - iir_amount) + ata_lowpass * iir_amount;
            ata_lowpass -= self.iir_sample_s;
            self.iir_sample_t = self.iir_sample_t * (1.0 - iir_amount) + ata_lowpass * iir_amount;
            ata_lowpass -= self.iir_sample_t;
            self.iir_sample_u = self.iir_sample_u * (1.0 - iir_amount) + ata_lowpass * iir_amount;
            ata_lowpass -= self.iir_sample_u;
            self.iir_sample_v = self.iir_sample_v * (1.0 - iir_amount) + ata_lowpass * iir_amount;
            ata_lowpass -= self.iir_sample_v;
            match self.bflip {
                1 => {
                    self.iir_head_bump_a += ata_lowpass * bass_gain;
                    self.iir_head_bump_a -= self.iir_head_bump_a
                        * self.iir_head_bump_a
                        * self.iir_head_bump_a
                        * head_bump_freq;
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
                    self.iir_head_bump_b -= self.iir_head_bump_b
                        * self.iir_head_bump_b
                        * self.iir_head_bump_b
                        * head_bump_freq;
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
                    self.iir_head_bump_c -= self.iir_head_bump_c
                        * self.iir_head_bump_c
                        * self.iir_head_bump_c
                        * head_bump_freq;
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
            self.iir_sample_w = self.iir_sample_w * (1.0 - iir_amount) + head_bump * iir_amount;
            head_bump -= self.iir_sample_w;
            self.iir_sample_x = self.iir_sample_x * (1.0 - iir_amount) + head_bump * iir_amount;
            head_bump -= self.iir_sample_x;
            sub_bump = head_bump;
            self.iir_sample_y = self.iir_sample_y * (1.0 - iir_amount) + sub_bump * iir_amount;
            sub_bump -= self.iir_sample_y;
            self.iir_drive_sample_c =
                self.iir_drive_sample_c * (1.0 - head_bump_freq) + sub_bump * head_bump_freq;
            sub_bump = self.iir_drive_sample_c;
            self.iir_drive_sample_d =
                self.iir_drive_sample_d * (1.0 - head_bump_freq) + sub_bump * head_bump_freq;
            sub_bump = self.iir_drive_sample_d;
            sub_bump = f64::abs(sub_bump);
            if !self.sub_octave {
                sub_bump = -sub_bump;
            }
            match self.bflip {
                1 => {
                    self.iir_sub_bump_a += sub_bump;
                    self.iir_sub_bump_a -= self.iir_sub_bump_a
                        * self.iir_sub_bump_a
                        * self.iir_sub_bump_a
                        * head_bump_freq;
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
                    self.iir_sub_bump_b += sub_bump;
                    self.iir_sub_bump_b -= self.iir_sub_bump_b
                        * self.iir_sub_bump_b
                        * self.iir_sub_bump_b
                        * head_bump_freq;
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
                    self.iir_sub_bump_c += sub_bump;
                    self.iir_sub_bump_c -= self.iir_sub_bump_c
                        * self.iir_sub_bump_c
                        * self.iir_sub_bump_c
                        * head_bump_freq;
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
            self.iir_sample_z =
                self.iir_sample_z * (1.0 - head_bump_freq) + sub_bump * head_bump_freq;
            sub_bump = self.iir_sample_z;
            self.iir_drive_sample_e =
                self.iir_drive_sample_e * (1.0 - iir_amount) + sub_bump * iir_amount;
            sub_bump = self.iir_drive_sample_e;
            self.iir_drive_sample_f =
                self.iir_drive_sample_f * (1.0 - iir_amount) + sub_bump * iir_amount;
            sub_bump = self.iir_drive_sample_f;
            input_sample_l += head_bump * bass_out_gain;
            input_sample_l += sub_bump * sub_out_gain;
            input_sample_r += head_bump * bass_out_gain;
            input_sample_r += sub_bump * sub_out_gain;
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
