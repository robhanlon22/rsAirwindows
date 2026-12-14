//! Energy2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Energy2",
    "rsenes",
    &[
        Parameter::new("Hiss", 0.5).linear(-1.0, 1.0),
        Parameter::new("Glitter", 0.5).linear(-1.0, 1.0),
        Parameter::new("Rat", 0.5).linear(-1.0, 1.0),
        Parameter::new("Fizz", 0.5).linear(-1.0, 1.0),
        Parameter::new("Scrape", 0.5).linear(-1.0, 1.0),
        Parameter::new("Chug", 0.5).linear(-1.0, 1.0),
        Parameter::new("Yowr", 0.5).linear(-1.0, 1.0),
        Parameter::new("Snarl", 0.5).linear(-1.0, 1.0),
        Parameter::new("I/Dr/Wt", 1.0).linear(-1.0, 1.0),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    last_ref_l: [f64; 10],
    last_ref_r: [f64; 10],
    cycle: i32,
    duo_even_l: f64,
    duo_odd_l: f64,
    duo_factor_l: f64,
    flip: bool,
    triplet_al: f64,
    triplet_bl: f64,
    triplet_cl: f64,
    triplet_factor_l: f64,
    count_a: i32,
    quad_al: f64,
    quad_bl: f64,
    quad_cl: f64,
    quad_dl: f64,
    quad_factor_l: f64,
    count_b: i32,
    quint_al: f64,
    quint_bl: f64,
    quint_cl: f64,
    quint_dl: f64,
    quint_el: f64,
    quint_factor_l: f64,
    count_c: i32,
    sext_al: f64,
    sext_bl: f64,
    sext_cl: f64,
    sext_dl: f64,
    sext_el: f64,
    sext_fl: f64,
    sext_factor_l: f64,
    count_d: i32,
    sept_al: f64,
    sept_bl: f64,
    sept_cl: f64,
    sept_dl: f64,
    sept_el: f64,
    sept_fl: f64,
    sept_gl: f64,
    sept_factor_l: f64,
    count_e: i32,
    oct_al: f64,
    oct_bl: f64,
    oct_cl: f64,
    oct_dl: f64,
    oct_el: f64,
    oct_fl: f64,
    oct_gl: f64,
    oct_hl: f64,
    oct_factor_l: f64,
    count_f: i32,
    nint_al: f64,
    nint_bl: f64,
    nint_cl: f64,
    nint_dl: f64,
    nint_el: f64,
    nint_fl: f64,
    nint_gl: f64,
    nint_hl: f64,
    nint_il: f64,
    nint_factor_l: f64,
    count_g: i32,
    prev_hl: f64,
    prev_gl: f64,
    prev_fl: f64,
    prev_el: f64,
    prev_dl: f64,
    prev_cl: f64,
    prev_bl: f64,
    prev_al: f64,
    duo_even_r: f64,
    duo_odd_r: f64,
    duo_factor_r: f64,
    triplet_ar: f64,
    triplet_br: f64,
    triplet_cr: f64,
    triplet_factor_r: f64,
    quad_ar: f64,
    quad_br: f64,
    quad_cr: f64,
    quad_dr: f64,
    quad_factor_r: f64,
    quint_ar: f64,
    quint_br: f64,
    quint_cr: f64,
    quint_dr: f64,
    quint_er: f64,
    quint_factor_r: f64,
    sext_ar: f64,
    sext_br: f64,
    sext_cr: f64,
    sext_dr: f64,
    sext_er: f64,
    sext_fr: f64,
    sext_factor_r: f64,
    sept_ar: f64,
    sept_br: f64,
    sept_cr: f64,
    sept_dr: f64,
    sept_er: f64,
    sept_fr: f64,
    sept_gr: f64,
    sept_factor_r: f64,
    oct_ar: f64,
    oct_br: f64,
    oct_cr: f64,
    oct_dr: f64,
    oct_er: f64,
    oct_fr: f64,
    oct_gr: f64,
    oct_hr: f64,
    oct_factor_r: f64,
    nint_ar: f64,
    nint_br: f64,
    nint_cr: f64,
    nint_dr: f64,
    nint_er: f64,
    nint_fr: f64,
    nint_gr: f64,
    nint_hr: f64,
    nint_ir: f64,
    nint_factor_r: f64,
    prev_hr: f64,
    prev_gr: f64,
    prev_fr: f64,
    prev_er: f64,
    prev_dr: f64,
    prev_cr: f64,
    prev_br: f64,
    prev_ar: f64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            last_ref_l: [0.0; 10],
            last_ref_r: [0.0; 10],
            cycle: 0,
            duo_even_l: 0.0,
            duo_odd_l: 0.0,
            duo_factor_l: 0.0,
            flip: false,
            triplet_al: 0.0,
            triplet_bl: 0.0,
            triplet_cl: 0.0,
            triplet_factor_l: 0.0,
            count_a: 1,
            quad_al: 0.0,
            quad_bl: 0.0,
            quad_cl: 0.0,
            quad_dl: 0.0,
            quad_factor_l: 0.0,
            count_b: 1,
            quint_al: 0.0,
            quint_bl: 0.0,
            quint_cl: 0.0,
            quint_dl: 0.0,
            quint_el: 0.0,
            quint_factor_l: 0.0,
            count_c: 1,
            sext_al: 0.0,
            sext_bl: 0.0,
            sext_cl: 0.0,
            sext_dl: 0.0,
            sext_el: 0.0,
            sext_fl: 0.0,
            sext_factor_l: 0.0,
            count_d: 1,
            sept_al: 0.0,
            sept_bl: 0.0,
            sept_cl: 0.0,
            sept_dl: 0.0,
            sept_el: 0.0,
            sept_fl: 0.0,
            sept_gl: 0.0,
            sept_factor_l: 0.0,
            count_e: 1,
            oct_al: 0.0,
            oct_bl: 0.0,
            oct_cl: 0.0,
            oct_dl: 0.0,
            oct_el: 0.0,
            oct_fl: 0.0,
            oct_gl: 0.0,
            oct_hl: 0.0,
            oct_factor_l: 0.0,
            count_f: 1,
            nint_al: 0.0,
            nint_bl: 0.0,
            nint_cl: 0.0,
            nint_dl: 0.0,
            nint_el: 0.0,
            nint_fl: 0.0,
            nint_gl: 0.0,
            nint_hl: 0.0,
            nint_il: 0.0,
            nint_factor_l: 0.0,
            count_g: 1,
            prev_hl: 0.0,
            prev_gl: 0.0,
            prev_fl: 0.0,
            prev_el: 0.0,
            prev_dl: 0.0,
            prev_cl: 0.0,
            prev_bl: 0.0,
            prev_al: 0.0,
            duo_even_r: 0.0,
            duo_odd_r: 0.0,
            duo_factor_r: 0.0,
            triplet_ar: 0.0,
            triplet_br: 0.0,
            triplet_cr: 0.0,
            triplet_factor_r: 0.0,
            quad_ar: 0.0,
            quad_br: 0.0,
            quad_cr: 0.0,
            quad_dr: 0.0,
            quad_factor_r: 0.0,
            quint_ar: 0.0,
            quint_br: 0.0,
            quint_cr: 0.0,
            quint_dr: 0.0,
            quint_er: 0.0,
            quint_factor_r: 0.0,
            sext_ar: 0.0,
            sext_br: 0.0,
            sext_cr: 0.0,
            sext_dr: 0.0,
            sext_er: 0.0,
            sext_fr: 0.0,
            sext_factor_r: 0.0,
            sept_ar: 0.0,
            sept_br: 0.0,
            sept_cr: 0.0,
            sept_dr: 0.0,
            sept_er: 0.0,
            sept_fr: 0.0,
            sept_gr: 0.0,
            sept_factor_r: 0.0,
            oct_ar: 0.0,
            oct_br: 0.0,
            oct_cr: 0.0,
            oct_dr: 0.0,
            oct_er: 0.0,
            oct_fr: 0.0,
            oct_gr: 0.0,
            oct_hr: 0.0,
            oct_factor_r: 0.0,
            nint_ar: 0.0,
            nint_br: 0.0,
            nint_cr: 0.0,
            nint_dr: 0.0,
            nint_er: 0.0,
            nint_fr: 0.0,
            nint_gr: 0.0,
            nint_hr: 0.0,
            nint_ir: 0.0,
            nint_factor_r: 0.0,
            prev_hr: 0.0,
            prev_gr: 0.0,
            prev_fr: 0.0,
            prev_er: 0.0,
            prev_dr: 0.0,
            prev_cr: 0.0,
            prev_br: 0.0,
            prev_ar: 0.0,
        }
    }
}

impl Kernel<9> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 9],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_hiss, control_glitter, control_rat, control_fizz, control_scrape, control_chug, control_yowr, control_snarl, control_i_dr_wt] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let mut cycle_end: i32 = f64::floor(overallscale) as i32;
        cycle_end = cycle_end.clamp(1, 4);
        if self.cycle > cycle_end - 1 {
            self.cycle = cycle_end - 1;
        }
        let duo_intensity: f64 = -f64::powf(f64::from(control_hiss) * 2.0 - 1.0, 3.0);
        let triplet_intensity: f64 = -f64::powf(f64::from(control_glitter) * 2.0 - 1.0, 3.0);
        let quad_intensity: f64 = -f64::powf(f64::from(control_rat) * 2.0 - 1.0, 3.0);
        let quint_intensity: f64 = -f64::powf(f64::from(control_fizz) * 2.0 - 1.0, 3.0);
        let sext_intensity: f64 = -f64::powf(f64::from(control_scrape) * 2.0 - 1.0, 3.0);
        let sept_intensity: f64 = -f64::powf(f64::from(control_chug) * 2.0 - 1.0, 3.0);
        let oct_intensity: f64 = -f64::powf(f64::from(control_yowr) * 2.0 - 1.0, 3.0);
        let nint_intensity: f64 = -f64::powf(f64::from(control_snarl) * 2.0 - 1.0, 3.0);
        let mix = f64::from(control_i_dr_wt) * 2.0 - 1.0;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.cycle += 1;
            if self.cycle == cycle_end {
                let mut correction_l: f64 = 0.0;
                let mut correction_r: f64 = 0.0;
                if f64::abs(duo_intensity) > 0.0001 {
                    self.duo_factor_l = self.prev_al - input_sample_l;
                    self.duo_factor_r = self.prev_ar - input_sample_r;
                    if self.flip {
                        self.duo_even_l += self.duo_factor_l;
                        self.duo_odd_l -= self.duo_factor_l;
                        self.duo_factor_l = self.duo_even_l * duo_intensity;
                        self.duo_even_r += self.duo_factor_r;
                        self.duo_odd_r -= self.duo_factor_r;
                        self.duo_factor_r = self.duo_even_r * duo_intensity;
                    } else {
                        self.duo_odd_l += self.duo_factor_l;
                        self.duo_even_l -= self.duo_factor_l;
                        self.duo_factor_l = self.duo_odd_l * duo_intensity;
                        self.duo_odd_r += self.duo_factor_r;
                        self.duo_even_r -= self.duo_factor_r;
                        self.duo_factor_r = self.duo_odd_r * duo_intensity;
                    }
                    self.duo_odd_l =
                        (self.duo_odd_l - (self.duo_odd_l - self.duo_even_l) / 256.0) / 2.0;
                    self.duo_even_l =
                        (self.duo_even_l - (self.duo_even_l - self.duo_odd_l) / 256.0) / 2.0;
                    correction_l += self.duo_factor_l;
                    self.duo_odd_r =
                        (self.duo_odd_r - (self.duo_odd_r - self.duo_even_r) / 256.0) / 2.0;
                    self.duo_even_r =
                        (self.duo_even_r - (self.duo_even_r - self.duo_odd_r) / 256.0) / 2.0;
                    correction_r += self.duo_factor_r;
                    self.flip = !self.flip;
                }
                if f64::abs(triplet_intensity) > 0.0001 {
                    if self.count_a < 1 || self.count_a > 3 {
                        self.count_a = 1;
                    }
                    match self.count_a {
                        1 => {
                            self.triplet_factor_l = self.prev_bl - input_sample_l;
                            self.triplet_al += self.triplet_factor_l;
                            self.triplet_cl -= self.triplet_factor_l;
                            self.triplet_factor_l = self.triplet_al * triplet_intensity;
                            self.triplet_factor_r = self.prev_br - input_sample_r;
                            self.triplet_ar += self.triplet_factor_r;
                            self.triplet_cr -= self.triplet_factor_r;
                            self.triplet_factor_r = self.triplet_ar * triplet_intensity;
                        }
                        2 => {
                            self.triplet_factor_l = self.prev_bl - input_sample_l;
                            self.triplet_bl += self.triplet_factor_l;
                            self.triplet_al -= self.triplet_factor_l;
                            self.triplet_factor_l = self.triplet_bl * triplet_intensity;
                            self.triplet_factor_r = self.prev_br - input_sample_r;
                            self.triplet_br += self.triplet_factor_r;
                            self.triplet_ar -= self.triplet_factor_r;
                            self.triplet_factor_r = self.triplet_br * triplet_intensity;
                        }
                        3 => {
                            self.triplet_factor_l = self.prev_bl - input_sample_l;
                            self.triplet_cl += self.triplet_factor_l;
                            self.triplet_bl -= self.triplet_factor_l;
                            self.triplet_factor_l = self.triplet_cl * triplet_intensity;
                            self.triplet_factor_r = self.prev_br - input_sample_r;
                            self.triplet_cr += self.triplet_factor_r;
                            self.triplet_br -= self.triplet_factor_r;
                            self.triplet_factor_r = self.triplet_cr * triplet_intensity;
                        }
                        _ => {}
                    }
                    self.triplet_al /= 2.0;
                    self.triplet_bl /= 2.0;
                    self.triplet_cl /= 2.0;
                    correction_l += self.triplet_factor_l;
                    self.triplet_ar /= 2.0;
                    self.triplet_br /= 2.0;
                    self.triplet_cr /= 2.0;
                    correction_r += self.triplet_factor_r;
                    self.count_a += 1;
                }
                if f64::abs(quad_intensity) > 0.0001 {
                    if self.count_b < 1 || self.count_b > 4 {
                        self.count_b = 1;
                    }
                    match self.count_b {
                        1 => {
                            self.quad_factor_l = self.prev_cl - input_sample_l;
                            self.quad_al += self.quad_factor_l;
                            self.quad_dl -= self.quad_factor_l;
                            self.quad_factor_l = self.quad_al * quad_intensity;
                            self.quad_factor_r = self.prev_cr - input_sample_r;
                            self.quad_ar += self.quad_factor_r;
                            self.quad_dr -= self.quad_factor_r;
                            self.quad_factor_r = self.quad_ar * quad_intensity;
                        }
                        2 => {
                            self.quad_factor_l = self.prev_cl - input_sample_l;
                            self.quad_bl += self.quad_factor_l;
                            self.quad_al -= self.quad_factor_l;
                            self.quad_factor_l = self.quad_bl * quad_intensity;
                            self.quad_factor_r = self.prev_cr - input_sample_r;
                            self.quad_br += self.quad_factor_r;
                            self.quad_ar -= self.quad_factor_r;
                            self.quad_factor_r = self.quad_br * quad_intensity;
                        }
                        3 => {
                            self.quad_factor_l = self.prev_cl - input_sample_l;
                            self.quad_cl += self.quad_factor_l;
                            self.quad_bl -= self.quad_factor_l;
                            self.quad_factor_l = self.quad_cl * quad_intensity;
                            self.quad_factor_r = self.prev_cr - input_sample_r;
                            self.quad_cr += self.quad_factor_r;
                            self.quad_br -= self.quad_factor_r;
                            self.quad_factor_r = self.quad_cr * quad_intensity;
                        }
                        4 => {
                            self.quad_factor_l = self.prev_cl - input_sample_l;
                            self.quad_dl += self.quad_factor_l;
                            self.quad_cl -= self.quad_factor_l;
                            self.quad_factor_l = self.quad_dl * quad_intensity;
                            self.quad_factor_r = self.prev_cr - input_sample_r;
                            self.quad_dr += self.quad_factor_r;
                            self.quad_cr -= self.quad_factor_r;
                            self.quad_factor_r = self.quad_dr * quad_intensity;
                        }
                        _ => {}
                    }
                    self.quad_al /= 2.0;
                    self.quad_bl /= 2.0;
                    self.quad_cl /= 2.0;
                    self.quad_dl /= 2.0;
                    correction_l += self.quad_factor_l;
                    self.quad_ar /= 2.0;
                    self.quad_br /= 2.0;
                    self.quad_cr /= 2.0;
                    self.quad_dr /= 2.0;
                    correction_r += self.quad_factor_r;
                    self.count_b += 1;
                }
                if f64::abs(quint_intensity) > 0.0001 {
                    if self.count_c < 1 || self.count_c > 5 {
                        self.count_c = 1;
                    }
                    match self.count_c {
                        1 => {
                            self.quint_factor_l = self.prev_dl - input_sample_l;
                            self.quint_al += self.quint_factor_l;
                            self.quint_el -= self.quint_factor_l;
                            self.quint_factor_l = self.quint_al * quint_intensity;
                            self.quint_factor_r = self.prev_dr - input_sample_r;
                            self.quint_ar += self.quint_factor_r;
                            self.quint_er -= self.quint_factor_r;
                            self.quint_factor_r = self.quint_ar * quint_intensity;
                        }
                        2 => {
                            self.quint_factor_l = self.prev_dl - input_sample_l;
                            self.quint_bl += self.quint_factor_l;
                            self.quint_al -= self.quint_factor_l;
                            self.quint_factor_l = self.quint_bl * quint_intensity;
                            self.quint_factor_r = self.prev_dr - input_sample_r;
                            self.quint_br += self.quint_factor_r;
                            self.quint_ar -= self.quint_factor_r;
                            self.quint_factor_r = self.quint_br * quint_intensity;
                        }
                        3 => {
                            self.quint_factor_l = self.prev_dl - input_sample_l;
                            self.quint_cl += self.quint_factor_l;
                            self.quint_bl -= self.quint_factor_l;
                            self.quint_factor_l = self.quint_cl * quint_intensity;
                            self.quint_factor_r = self.prev_dr - input_sample_r;
                            self.quint_cr += self.quint_factor_r;
                            self.quint_br -= self.quint_factor_r;
                            self.quint_factor_r = self.quint_cr * quint_intensity;
                        }
                        4 => {
                            self.quint_factor_l = self.prev_dl - input_sample_l;
                            self.quint_dl += self.quint_factor_l;
                            self.quint_cl -= self.quint_factor_l;
                            self.quint_factor_l = self.quint_dl * quint_intensity;
                            self.quint_factor_r = self.prev_dr - input_sample_r;
                            self.quint_dr += self.quint_factor_r;
                            self.quint_cr -= self.quint_factor_r;
                            self.quint_factor_r = self.quint_dr * quint_intensity;
                        }
                        5 => {
                            self.quint_factor_l = self.prev_dl - input_sample_l;
                            self.quint_el += self.quint_factor_l;
                            self.quint_dl -= self.quint_factor_l;
                            self.quint_factor_l = self.quint_el * quint_intensity;
                            self.quint_factor_r = self.prev_dr - input_sample_r;
                            self.quint_er += self.quint_factor_r;
                            self.quint_dr -= self.quint_factor_r;
                            self.quint_factor_r = self.quint_er * quint_intensity;
                        }
                        _ => {}
                    }
                    self.quint_al /= 2.0;
                    self.quint_bl /= 2.0;
                    self.quint_cl /= 2.0;
                    self.quint_dl /= 2.0;
                    self.quint_el /= 2.0;
                    correction_l += self.quint_factor_l;
                    self.quint_ar /= 2.0;
                    self.quint_br /= 2.0;
                    self.quint_cr /= 2.0;
                    self.quint_dr /= 2.0;
                    self.quint_er /= 2.0;
                    correction_r += self.quint_factor_r;
                    self.count_c += 1;
                }
                if f64::abs(sext_intensity) > 0.0001 {
                    if self.count_d < 1 || self.count_d > 6 {
                        self.count_d = 1;
                    }
                    match self.count_d {
                        1 => {
                            self.sext_factor_l = self.prev_el - input_sample_l;
                            self.sext_al += self.sext_factor_l;
                            self.sext_fl -= self.sext_factor_l;
                            self.sext_factor_l = self.sext_al * sext_intensity;
                            self.sext_factor_r = self.prev_er - input_sample_r;
                            self.sext_ar += self.sext_factor_r;
                            self.sext_fr -= self.sext_factor_r;
                            self.sext_factor_r = self.sext_ar * sext_intensity;
                        }
                        2 => {
                            self.sext_factor_l = self.prev_el - input_sample_l;
                            self.sext_bl += self.sext_factor_l;
                            self.sext_al -= self.sext_factor_l;
                            self.sext_factor_l = self.sext_bl * sext_intensity;
                            self.sext_factor_r = self.prev_er - input_sample_r;
                            self.sext_br += self.sext_factor_r;
                            self.sext_ar -= self.sext_factor_r;
                            self.sext_factor_r = self.sext_br * sext_intensity;
                        }
                        3 => {
                            self.sext_factor_l = self.prev_el - input_sample_l;
                            self.sext_cl += self.sext_factor_l;
                            self.sext_bl -= self.sext_factor_l;
                            self.sext_factor_l = self.sext_cl * sext_intensity;
                            self.sext_factor_r = self.prev_er - input_sample_r;
                            self.sext_cr += self.sext_factor_r;
                            self.sext_br -= self.sext_factor_r;
                            self.sext_factor_r = self.sext_cr * sext_intensity;
                        }
                        4 => {
                            self.sext_factor_l = self.prev_el - input_sample_l;
                            self.sext_dl += self.sext_factor_l;
                            self.sext_cl -= self.sext_factor_l;
                            self.sext_factor_l = self.sext_dl * sext_intensity;
                            self.sext_factor_r = self.prev_er - input_sample_r;
                            self.sext_dr += self.sext_factor_r;
                            self.sext_cr -= self.sext_factor_r;
                            self.sext_factor_r = self.sext_dr * sext_intensity;
                        }
                        5 => {
                            self.sext_factor_l = self.prev_el - input_sample_l;
                            self.sext_el += self.sext_factor_l;
                            self.sext_dl -= self.sext_factor_l;
                            self.sext_factor_l = self.sext_el * sext_intensity;
                            self.sext_factor_r = self.prev_er - input_sample_r;
                            self.sext_er += self.sext_factor_r;
                            self.sext_dr -= self.sext_factor_r;
                            self.sext_factor_r = self.sext_er * sext_intensity;
                        }
                        6 => {
                            self.sext_factor_l = self.prev_el - input_sample_l;
                            self.sext_fl += self.sext_factor_l;
                            self.sext_el -= self.sext_factor_l;
                            self.sext_factor_l = self.sext_fl * sext_intensity;
                            self.sext_factor_r = self.prev_er - input_sample_r;
                            self.sext_fr += self.sext_factor_r;
                            self.sext_er -= self.sext_factor_r;
                            self.sext_factor_r = self.sext_fr * sext_intensity;
                        }
                        _ => {}
                    }
                    self.sext_al /= 2.0;
                    self.sext_bl /= 2.0;
                    self.sext_cl /= 2.0;
                    self.sext_dl /= 2.0;
                    self.sext_el /= 2.0;
                    self.sext_fl /= 2.0;
                    correction_l += self.sext_factor_l;
                    self.sext_ar /= 2.0;
                    self.sext_br /= 2.0;
                    self.sext_cr /= 2.0;
                    self.sext_dr /= 2.0;
                    self.sext_er /= 2.0;
                    self.sext_fr /= 2.0;
                    correction_r += self.sext_factor_r;
                    self.count_d += 1;
                }
                if f64::abs(sept_intensity) > 0.0001 {
                    if self.count_e < 1 || self.count_e > 7 {
                        self.count_e = 1;
                    }
                    match self.count_e {
                        1 => {
                            self.sept_factor_l = self.prev_fl - input_sample_l;
                            self.sept_al += self.sept_factor_l;
                            self.sept_gl -= self.sept_factor_l;
                            self.sept_factor_l = self.sept_al * sept_intensity;
                            self.sept_factor_r = self.prev_fr - input_sample_r;
                            self.sept_ar += self.sept_factor_r;
                            self.sept_gr -= self.sept_factor_r;
                            self.sept_factor_r = self.sept_ar * sept_intensity;
                        }
                        2 => {
                            self.sept_factor_l = self.prev_fl - input_sample_l;
                            self.sept_bl += self.sept_factor_l;
                            self.sept_al -= self.sept_factor_l;
                            self.sept_factor_l = self.sept_bl * sept_intensity;
                            self.sept_factor_r = self.prev_fr - input_sample_r;
                            self.sept_br += self.sept_factor_r;
                            self.sept_ar -= self.sept_factor_r;
                            self.sept_factor_r = self.sept_br * sept_intensity;
                        }
                        3 => {
                            self.sept_factor_l = self.prev_fl - input_sample_l;
                            self.sept_cl += self.sept_factor_l;
                            self.sept_bl -= self.sept_factor_l;
                            self.sept_factor_l = self.sept_cl * sept_intensity;
                            self.sept_factor_r = self.prev_fr - input_sample_r;
                            self.sept_cr += self.sept_factor_r;
                            self.sept_br -= self.sept_factor_r;
                            self.sept_factor_r = self.sept_cr * sept_intensity;
                        }
                        4 => {
                            self.sept_factor_l = self.prev_fl - input_sample_l;
                            self.sept_dl += self.sept_factor_l;
                            self.sept_cl -= self.sept_factor_l;
                            self.sept_factor_l = self.sept_dl * sept_intensity;
                            self.sept_factor_r = self.prev_fr - input_sample_r;
                            self.sept_dr += self.sept_factor_r;
                            self.sept_cr -= self.sept_factor_r;
                            self.sept_factor_r = self.sept_dr * sept_intensity;
                        }
                        5 => {
                            self.sept_factor_l = self.prev_fl - input_sample_l;
                            self.sept_el += self.sept_factor_l;
                            self.sept_dl -= self.sept_factor_l;
                            self.sept_factor_l = self.sept_el * sept_intensity;
                            self.sept_factor_r = self.prev_fr - input_sample_r;
                            self.sept_er += self.sept_factor_r;
                            self.sept_dr -= self.sept_factor_r;
                            self.sept_factor_r = self.sept_er * sept_intensity;
                        }
                        6 => {
                            self.sept_factor_l = self.prev_fl - input_sample_l;
                            self.sept_fl += self.sept_factor_l;
                            self.sept_el -= self.sept_factor_l;
                            self.sept_factor_l = self.sept_fl * sept_intensity;
                            self.sept_factor_r = self.prev_fr - input_sample_r;
                            self.sept_fr += self.sept_factor_r;
                            self.sept_er -= self.sept_factor_r;
                            self.sept_factor_r = self.sept_fr * sept_intensity;
                        }
                        7 => {
                            self.sept_factor_l = self.prev_fl - input_sample_l;
                            self.sept_gl += self.sept_factor_l;
                            self.sept_fl -= self.sept_factor_l;
                            self.sept_factor_l = self.sept_gl * sept_intensity;
                            self.sept_factor_r = self.prev_fr - input_sample_r;
                            self.sept_gr += self.sept_factor_r;
                            self.sept_fr -= self.sept_factor_r;
                            self.sept_factor_r = self.sept_gr * sept_intensity;
                        }
                        _ => {}
                    }
                    self.sept_al /= 2.0;
                    self.sept_bl /= 2.0;
                    self.sept_cl /= 2.0;
                    self.sept_dl /= 2.0;
                    self.sept_el /= 2.0;
                    self.sept_fl /= 2.0;
                    self.sept_gl /= 2.0;
                    correction_l += self.sept_factor_l;
                    self.sept_ar /= 2.0;
                    self.sept_br /= 2.0;
                    self.sept_cr /= 2.0;
                    self.sept_dr /= 2.0;
                    self.sept_er /= 2.0;
                    self.sept_fr /= 2.0;
                    self.sept_gr /= 2.0;
                    correction_r += self.sept_factor_r;
                    self.count_e += 1;
                }
                if f64::abs(oct_intensity) > 0.0001 {
                    if self.count_f < 1 || self.count_f > 8 {
                        self.count_f = 1;
                    }
                    match self.count_f {
                        1 => {
                            self.oct_factor_l = self.prev_gl - input_sample_l;
                            self.oct_al += self.oct_factor_l;
                            self.oct_hl -= self.oct_factor_l;
                            self.oct_factor_l = self.oct_al * oct_intensity;
                            self.oct_factor_r = self.prev_gr - input_sample_r;
                            self.oct_ar += self.oct_factor_r;
                            self.oct_hr -= self.oct_factor_r;
                            self.oct_factor_r = self.oct_ar * oct_intensity;
                        }
                        2 => {
                            self.oct_factor_l = self.prev_gl - input_sample_l;
                            self.oct_bl += self.oct_factor_l;
                            self.oct_al -= self.oct_factor_l;
                            self.oct_factor_l = self.oct_bl * oct_intensity;
                            self.oct_factor_r = self.prev_gr - input_sample_r;
                            self.oct_br += self.oct_factor_r;
                            self.oct_ar -= self.oct_factor_r;
                            self.oct_factor_r = self.oct_br * oct_intensity;
                        }
                        3 => {
                            self.oct_factor_l = self.prev_gl - input_sample_l;
                            self.oct_cl += self.oct_factor_l;
                            self.oct_bl -= self.oct_factor_l;
                            self.oct_factor_l = self.oct_cl * oct_intensity;
                            self.oct_factor_r = self.prev_gr - input_sample_r;
                            self.oct_cr += self.oct_factor_r;
                            self.oct_br -= self.oct_factor_r;
                            self.oct_factor_r = self.oct_cr * oct_intensity;
                        }
                        4 => {
                            self.oct_factor_l = self.prev_gl - input_sample_l;
                            self.oct_dl += self.oct_factor_l;
                            self.oct_cl -= self.oct_factor_l;
                            self.oct_factor_l = self.oct_dl * oct_intensity;
                            self.oct_factor_r = self.prev_gr - input_sample_r;
                            self.oct_dr += self.oct_factor_r;
                            self.oct_cr -= self.oct_factor_r;
                            self.oct_factor_r = self.oct_dr * oct_intensity;
                        }
                        5 => {
                            self.oct_factor_l = self.prev_gl - input_sample_l;
                            self.oct_el += self.oct_factor_l;
                            self.oct_dl -= self.oct_factor_l;
                            self.oct_factor_l = self.oct_el * oct_intensity;
                            self.oct_factor_r = self.prev_gr - input_sample_r;
                            self.oct_er += self.oct_factor_r;
                            self.oct_dr -= self.oct_factor_r;
                            self.oct_factor_r = self.oct_er * oct_intensity;
                        }
                        6 => {
                            self.oct_factor_l = self.prev_gl - input_sample_l;
                            self.oct_fl += self.oct_factor_l;
                            self.oct_el -= self.oct_factor_l;
                            self.oct_factor_l = self.oct_fl * oct_intensity;
                            self.oct_factor_r = self.prev_gr - input_sample_r;
                            self.oct_fr += self.oct_factor_r;
                            self.oct_er -= self.oct_factor_r;
                            self.oct_factor_r = self.oct_fr * oct_intensity;
                        }
                        7 => {
                            self.oct_factor_l = self.prev_gl - input_sample_l;
                            self.oct_gl += self.oct_factor_l;
                            self.oct_fl -= self.oct_factor_l;
                            self.oct_factor_l = self.oct_gl * oct_intensity;
                            self.oct_factor_r = self.prev_gr - input_sample_r;
                            self.oct_gr += self.oct_factor_r;
                            self.oct_fr -= self.oct_factor_r;
                            self.oct_factor_r = self.oct_gr * oct_intensity;
                        }
                        8 => {
                            self.oct_factor_l = self.prev_gl - input_sample_l;
                            self.oct_hl += self.oct_factor_l;
                            self.oct_gl -= self.oct_factor_l;
                            self.oct_factor_l = self.oct_hl * oct_intensity;
                            self.oct_factor_r = self.prev_gr - input_sample_r;
                            self.oct_hr += self.oct_factor_r;
                            self.oct_gr -= self.oct_factor_r;
                            self.oct_factor_r = self.oct_hr * oct_intensity;
                        }
                        _ => {}
                    }
                    self.oct_al /= 2.0;
                    self.oct_bl /= 2.0;
                    self.oct_cl /= 2.0;
                    self.oct_dl /= 2.0;
                    self.oct_el /= 2.0;
                    self.oct_fl /= 2.0;
                    self.oct_gl /= 2.0;
                    self.oct_hl /= 2.0;
                    correction_l += self.oct_factor_l;
                    self.oct_ar /= 2.0;
                    self.oct_br /= 2.0;
                    self.oct_cr /= 2.0;
                    self.oct_dr /= 2.0;
                    self.oct_er /= 2.0;
                    self.oct_fr /= 2.0;
                    self.oct_gr /= 2.0;
                    self.oct_hr /= 2.0;
                    correction_r += self.oct_factor_r;
                    self.count_f += 1;
                }
                if f64::abs(nint_intensity) > 0.0001 {
                    if self.count_g < 1 || self.count_g > 9 {
                        self.count_g = 1;
                    }
                    match self.count_g {
                        1 => {
                            self.nint_factor_l = self.prev_hl - input_sample_l;
                            self.nint_al += self.nint_factor_l;
                            self.nint_il -= self.nint_factor_l;
                            self.nint_factor_l = self.nint_al * nint_intensity;
                            self.nint_factor_r = self.prev_hr - input_sample_r;
                            self.nint_ar += self.nint_factor_r;
                            self.nint_ir -= self.nint_factor_r;
                            self.nint_factor_r = self.nint_ar * nint_intensity;
                        }
                        2 => {
                            self.nint_factor_l = self.prev_hl - input_sample_l;
                            self.nint_bl += self.nint_factor_l;
                            self.nint_al -= self.nint_factor_l;
                            self.nint_factor_l = self.nint_bl * nint_intensity;
                            self.nint_factor_r = self.prev_hr - input_sample_r;
                            self.nint_br += self.nint_factor_r;
                            self.nint_ar -= self.nint_factor_r;
                            self.nint_factor_r = self.nint_br * nint_intensity;
                        }
                        3 => {
                            self.nint_factor_l = self.prev_hl - input_sample_l;
                            self.nint_cl += self.nint_factor_l;
                            self.nint_bl -= self.nint_factor_l;
                            self.nint_factor_l = self.nint_cl * nint_intensity;
                            self.nint_factor_r = self.prev_hr - input_sample_r;
                            self.nint_cr += self.nint_factor_r;
                            self.nint_br -= self.nint_factor_r;
                            self.nint_factor_r = self.nint_cr * nint_intensity;
                        }
                        4 => {
                            self.nint_factor_l = self.prev_hl - input_sample_l;
                            self.nint_dl += self.nint_factor_l;
                            self.nint_cl -= self.nint_factor_l;
                            self.nint_factor_l = self.nint_dl * nint_intensity;
                            self.nint_factor_r = self.prev_hr - input_sample_r;
                            self.nint_dr += self.nint_factor_r;
                            self.nint_cr -= self.nint_factor_r;
                            self.nint_factor_r = self.nint_dr * nint_intensity;
                        }
                        5 => {
                            self.nint_factor_l = self.prev_hl - input_sample_l;
                            self.nint_el += self.nint_factor_l;
                            self.nint_dl -= self.nint_factor_l;
                            self.nint_factor_l = self.nint_el * nint_intensity;
                            self.nint_factor_r = self.prev_hr - input_sample_r;
                            self.nint_er += self.nint_factor_r;
                            self.nint_dr -= self.nint_factor_r;
                            self.nint_factor_r = self.nint_er * nint_intensity;
                        }
                        6 => {
                            self.nint_factor_l = self.prev_hl - input_sample_l;
                            self.nint_fl += self.nint_factor_l;
                            self.nint_el -= self.nint_factor_l;
                            self.nint_factor_l = self.nint_fl * nint_intensity;
                            self.nint_factor_r = self.prev_hr - input_sample_r;
                            self.nint_fr += self.nint_factor_r;
                            self.nint_er -= self.nint_factor_r;
                            self.nint_factor_r = self.nint_fr * nint_intensity;
                        }
                        7 => {
                            self.nint_factor_l = self.prev_hl - input_sample_l;
                            self.nint_gl += self.nint_factor_l;
                            self.nint_fl -= self.nint_factor_l;
                            self.nint_factor_l = self.nint_gl * nint_intensity;
                            self.nint_factor_r = self.prev_hr - input_sample_r;
                            self.nint_gr += self.nint_factor_r;
                            self.nint_fr -= self.nint_factor_r;
                            self.nint_factor_r = self.nint_gr * nint_intensity;
                        }
                        8 => {
                            self.nint_factor_l = self.prev_hl - input_sample_l;
                            self.nint_hl += self.nint_factor_l;
                            self.nint_gl -= self.nint_factor_l;
                            self.nint_factor_l = self.nint_hl * nint_intensity;
                            self.nint_factor_r = self.prev_hr - input_sample_r;
                            self.nint_hr += self.nint_factor_r;
                            self.nint_gr -= self.nint_factor_r;
                            self.nint_factor_r = self.nint_hr * nint_intensity;
                        }
                        9 => {
                            self.nint_factor_l = self.prev_hl - input_sample_l;
                            self.nint_il += self.nint_factor_l;
                            self.nint_hl -= self.nint_factor_l;
                            self.nint_factor_l = self.nint_il * nint_intensity;
                            self.nint_factor_r = self.prev_hr - input_sample_r;
                            self.nint_ir += self.nint_factor_r;
                            self.nint_hr -= self.nint_factor_r;
                            self.nint_factor_r = self.nint_ir * nint_intensity;
                        }
                        _ => {}
                    }
                    self.nint_al /= 2.0;
                    self.nint_bl /= 2.0;
                    self.nint_cl /= 2.0;
                    self.nint_dl /= 2.0;
                    self.nint_el /= 2.0;
                    self.nint_fl /= 2.0;
                    self.nint_gl /= 2.0;
                    self.nint_hl /= 2.0;
                    self.nint_il /= 2.0;
                    correction_l += self.nint_factor_l;
                    self.nint_ar /= 2.0;
                    self.nint_br /= 2.0;
                    self.nint_cr /= 2.0;
                    self.nint_dr /= 2.0;
                    self.nint_er /= 2.0;
                    self.nint_fr /= 2.0;
                    self.nint_gr /= 2.0;
                    self.nint_hr /= 2.0;
                    self.nint_ir /= 2.0;
                    correction_r += self.nint_factor_r;
                    self.count_g += 1;
                }
                self.prev_hl = self.prev_gl;
                self.prev_gl = self.prev_fl;
                self.prev_fl = self.prev_el;
                self.prev_el = self.prev_dl;
                self.prev_dl = self.prev_cl;
                self.prev_cl = self.prev_bl;
                self.prev_bl = self.prev_al;
                self.prev_al = input_sample_l;
                self.prev_hr = self.prev_gr;
                self.prev_gr = self.prev_fr;
                self.prev_fr = self.prev_er;
                self.prev_er = self.prev_dr;
                self.prev_dr = self.prev_cr;
                self.prev_cr = self.prev_br;
                self.prev_br = self.prev_ar;
                self.prev_ar = input_sample_r;
                input_sample_l = correction_l * mix;
                input_sample_r = correction_r * mix;
                if cycle_end == 4 {
                    self.last_ref_l[0] = self.last_ref_l[4];
                    self.last_ref_l[2] = (self.last_ref_l[0] + input_sample_l) / 2.0;
                    self.last_ref_l[1] = (self.last_ref_l[0] + self.last_ref_l[2]) / 2.0;
                    self.last_ref_l[3] = (self.last_ref_l[2] + input_sample_l) / 2.0;
                    self.last_ref_l[4] = input_sample_l;
                    self.last_ref_r[0] = self.last_ref_r[4];
                    self.last_ref_r[2] = (self.last_ref_r[0] + input_sample_r) / 2.0;
                    self.last_ref_r[1] = (self.last_ref_r[0] + self.last_ref_r[2]) / 2.0;
                    self.last_ref_r[3] = (self.last_ref_r[2] + input_sample_r) / 2.0;
                    self.last_ref_r[4] = input_sample_r;
                }
                if cycle_end == 3 {
                    self.last_ref_l[0] = self.last_ref_l[3];
                    self.last_ref_l[2] =
                        (self.last_ref_l[0] + self.last_ref_l[0] + input_sample_l) / 3.0;
                    self.last_ref_l[1] =
                        (self.last_ref_l[0] + input_sample_l + input_sample_l) / 3.0;
                    self.last_ref_l[3] = input_sample_l;
                    self.last_ref_r[0] = self.last_ref_r[3];
                    self.last_ref_r[2] =
                        (self.last_ref_r[0] + self.last_ref_r[0] + input_sample_r) / 3.0;
                    self.last_ref_r[1] =
                        (self.last_ref_r[0] + input_sample_r + input_sample_r) / 3.0;
                    self.last_ref_r[3] = input_sample_r;
                }
                if cycle_end == 2 {
                    self.last_ref_l[0] = self.last_ref_l[2];
                    self.last_ref_l[1] = (self.last_ref_l[0] + input_sample_l) / 2.0;
                    self.last_ref_l[2] = input_sample_l;
                    self.last_ref_r[0] = self.last_ref_r[2];
                    self.last_ref_r[1] = (self.last_ref_r[0] + input_sample_r) / 2.0;
                    self.last_ref_r[2] = input_sample_r;
                }
                if cycle_end == 1 {
                    self.last_ref_l[0] = input_sample_l;
                    self.last_ref_r[0] = input_sample_r;
                }
                self.cycle = 0;
                input_sample_l = self.last_ref_l[self.cycle as usize];
                input_sample_r = self.last_ref_r[self.cycle as usize];
            } else {
                input_sample_l = self.last_ref_l[self.cycle as usize];
                input_sample_r = self.last_ref_r[self.cycle as usize];
            }
            {
                let selector = cycle_end;
                let mut active = false;
                active |= selector == 4;
                if active {
                    self.last_ref_l[8] = input_sample_l;
                    input_sample_l = (input_sample_l + self.last_ref_l[7]) * 0.5;
                    self.last_ref_l[7] = self.last_ref_l[8];
                    self.last_ref_r[8] = input_sample_r;
                    input_sample_r = (input_sample_r + self.last_ref_r[7]) * 0.5;
                    self.last_ref_r[7] = self.last_ref_r[8];
                }
                active |= selector == 3;
                if active {
                    self.last_ref_l[8] = input_sample_l;
                    input_sample_l = (input_sample_l + self.last_ref_l[6]) * 0.5;
                    self.last_ref_l[6] = self.last_ref_l[8];
                    self.last_ref_r[8] = input_sample_r;
                    input_sample_r = (input_sample_r + self.last_ref_r[6]) * 0.5;
                    self.last_ref_r[6] = self.last_ref_r[8];
                }
                active |= selector == 2;
                if active {
                    self.last_ref_l[8] = input_sample_l;
                    input_sample_l = (input_sample_l + self.last_ref_l[5]) * 0.5;
                    self.last_ref_l[5] = self.last_ref_l[8];
                    self.last_ref_r[8] = input_sample_r;
                    input_sample_r = (input_sample_r + self.last_ref_r[5]) * 0.5;
                    self.last_ref_r[5] = self.last_ref_r[8];
                }
            }
            input_sample_l += dry_sample_l;
            input_sample_r += dry_sample_r;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
