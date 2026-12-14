//! ElectroHat · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&["Syn Hat", "Electro", "Dense", "606 St", "808 St", "909 St"]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ElectroHat",
    "rselec",
    &[
        Parameter::new("HiHat", 0.0).menu(MODES),
        Parameter::new("Trim", 0.5),
        Parameter::new("Bright", 1.0),
        Parameter::new("Output", 0.1),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    stored_sample_l: f64,
    stored_sample_r: f64,
    last_sample_l: f64,
    last_sample_r: f64,
    tik: i32,
    lok: i32,
    flip: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            stored_sample_l: 0.0,
            stored_sample_r: 0.0,
            last_sample_l: 0.0,
            last_sample_r: 0.0,
            tik: 3746926,
            lok: 0,
            flip: true,
        }
    }
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_hi_hat, control_trim, control_bright, control_output, control_dry_wet] =
            params;
        let mut high_sample: bool = false;
        if sample_rate as f32 > 64000.0f32 {
            high_sample = true;
        }
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        let mut temp_sample_l: f64;
        let mut temp_sample_r: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut de_syn = MODES.index(control_hi_hat) as i32 + 1;
        let mut increment = f64::from(control_trim);
        let mut brighten = f64::from(control_bright);
        let outputlevel = f64::from(control_output);
        let wet = f64::from(control_dry_wet);
        if de_syn == 4 {
            de_syn = 1;
            increment = 0.411;
            brighten = 0.87;
        }
        if de_syn == 5 {
            de_syn = 2;
            increment = 0.111;
            brighten = 1.0;
        }
        if de_syn == 6 {
            de_syn = 2;
            increment = 0.299;
            brighten = 0.359;
        }
        let mut tok = i32::wrapping_add(de_syn, 1);
        increment *= 0.98;
        increment += 0.01;
        increment += f64::from(tok);
        let fos_a: f64 = increment;
        let fos_b: f64 = fos_a * increment;
        let fos_c: f64 = fos_b * increment;
        let fos_d: f64 = fos_c * increment;
        let fos_e: f64 = fos_d * increment;
        let fos_f: f64 = fos_e * increment;
        let pos_a: i32 = fos_a as i32;
        let pos_b: i32 = fos_b as i32;
        let pos_c: i32 = fos_c as i32;
        let pos_d: i32 = fos_d as i32;
        let pos_e: i32 = fos_e as i32;
        let pos_f: i32 = fos_f as i32;
        let pos_g: i32 = i32::wrapping_mul(
            i32::wrapping_mul(
                i32::wrapping_mul(i32::wrapping_mul(pos_f, pos_e), pos_d),
                pos_c,
            ),
            pos_b,
        );
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            input_sample_l = *left_sample;
            input_sample_r = *right_sample;
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            input_sample_l = f64::abs(input_sample_l) * outputlevel;
            input_sample_r = f64::abs(input_sample_r) * outputlevel;
            if self.flip {
                self.tik += 1;
                self.tik %= pos_g;
                tok = i32::wrapping_mul(self.tik, self.tik);
                tok %= pos_f;
                tok = i32::wrapping_mul(tok, tok);
                tok %= pos_e;
                tok = i32::wrapping_mul(tok, tok);
                tok %= pos_d;
                tok = i32::wrapping_mul(tok, tok);
                tok %= pos_c;
                tok = i32::wrapping_mul(tok, tok);
                tok %= pos_b;
                tok = i32::wrapping_mul(tok, tok);
                tok %= pos_a;
                input_sample_l *= f64::from(tok);
                if i32::wrapping_abs(i32::wrapping_sub(self.lok, tok))
                    < i32::wrapping_abs(i32::wrapping_add(self.lok, tok))
                    && de_syn == 1
                {
                    input_sample_l *= f64::from(-tok);
                }
                if i32::wrapping_abs(i32::wrapping_sub(self.lok, tok))
                    > i32::wrapping_abs(i32::wrapping_add(self.lok, tok))
                    && de_syn == 2
                {
                    input_sample_l *= f64::from(-tok);
                }
                if i32::wrapping_abs(i32::wrapping_sub(self.lok, tok))
                    < i32::wrapping_abs(i32::wrapping_add(self.lok, tok))
                    && de_syn == 3
                {
                    input_sample_l *= f64::from(-tok);
                }
                input_sample_r *= f64::from(tok);
                if i32::wrapping_abs(i32::wrapping_sub(self.lok, tok))
                    < i32::wrapping_abs(i32::wrapping_add(self.lok, tok))
                    && de_syn == 1
                {
                    input_sample_r *= f64::from(-tok);
                }
                if i32::wrapping_abs(i32::wrapping_sub(self.lok, tok))
                    > i32::wrapping_abs(i32::wrapping_add(self.lok, tok))
                    && de_syn == 2
                {
                    input_sample_r *= f64::from(-tok);
                }
                if i32::wrapping_abs(i32::wrapping_sub(self.lok, tok))
                    < i32::wrapping_abs(i32::wrapping_add(self.lok, tok))
                    && de_syn == 3
                {
                    input_sample_r *= f64::from(-tok);
                }
                self.lok = tok;
                temp_sample_l = input_sample_l;
                input_sample_l -= self.last_sample_l * brighten;
                self.last_sample_l = temp_sample_l;
                temp_sample_r = input_sample_r;
                input_sample_r -= self.last_sample_r * brighten;
                self.last_sample_r = temp_sample_r;
            } else {
                input_sample_l = self.last_sample_l;
                input_sample_r = self.last_sample_r;
            }
            if high_sample {
                self.flip = !self.flip;
            } else {
                self.flip = true;
            }
            temp_sample_l = input_sample_l;
            input_sample_l += self.stored_sample_l;
            self.stored_sample_l = temp_sample_l;
            temp_sample_r = input_sample_r;
            input_sample_r += self.stored_sample_r;
            self.stored_sample_r = temp_sample_r;
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
