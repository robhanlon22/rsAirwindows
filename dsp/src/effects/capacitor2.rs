//! Capacitor2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Capacitor2",
    "rscapb",
    &[
        Parameter::new("Lowpass", 1.0),
        Parameter::new("Highpass", 0.0),
        Parameter::new("NonLin", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    iir_highpass_al: f64,
    iir_highpass_bl: f64,
    iir_highpass_cl: f64,
    iir_highpass_dl: f64,
    iir_highpass_el: f64,
    iir_highpass_fl: f64,
    iir_lowpass_al: f64,
    iir_lowpass_bl: f64,
    iir_lowpass_cl: f64,
    iir_lowpass_dl: f64,
    iir_lowpass_el: f64,
    iir_lowpass_fl: f64,
    iir_highpass_ar: f64,
    iir_highpass_br: f64,
    iir_highpass_cr: f64,
    iir_highpass_dr: f64,
    iir_highpass_er: f64,
    iir_highpass_fr: f64,
    iir_lowpass_ar: f64,
    iir_lowpass_br: f64,
    iir_lowpass_cr: f64,
    iir_lowpass_dr: f64,
    iir_lowpass_er: f64,
    iir_lowpass_fr: f64,
    count: i32,
    lowpass_chase: f64,
    highpass_chase: f64,
    wet_chase: f64,
    lowpass_base_amount: f64,
    highpass_base_amount: f64,
    wet: f64,
    last_lowpass: f64,
    last_highpass: f64,
    last_wet: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            iir_highpass_al: 0.0,
            iir_highpass_bl: 0.0,
            iir_highpass_cl: 0.0,
            iir_highpass_dl: 0.0,
            iir_highpass_el: 0.0,
            iir_highpass_fl: 0.0,
            iir_lowpass_al: 0.0,
            iir_lowpass_bl: 0.0,
            iir_lowpass_cl: 0.0,
            iir_lowpass_dl: 0.0,
            iir_lowpass_el: 0.0,
            iir_lowpass_fl: 0.0,
            iir_highpass_ar: 0.0,
            iir_highpass_br: 0.0,
            iir_highpass_cr: 0.0,
            iir_highpass_dr: 0.0,
            iir_highpass_er: 0.0,
            iir_highpass_fr: 0.0,
            iir_lowpass_ar: 0.0,
            iir_lowpass_br: 0.0,
            iir_lowpass_cr: 0.0,
            iir_lowpass_dr: 0.0,
            iir_lowpass_er: 0.0,
            iir_lowpass_fr: 0.0,
            count: 0,
            lowpass_chase: 0.0,
            highpass_chase: 0.0,
            wet_chase: 0.0,
            lowpass_base_amount: 1.0,
            highpass_base_amount: 0.0,
            wet: 1.0,
            last_lowpass: 1000.0,
            last_highpass: 1000.0,
            last_wet: 1000.0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_lowpass, control_highpass, control_non_lin, control_dry_wet] = params;
        self.lowpass_chase = f64::powf(f64::from(control_lowpass), 2.0);
        self.highpass_chase = f64::powf(f64::from(control_highpass), 2.0);
        let non_lin: f64 = 1.0 + (1.0 - f64::from(control_non_lin)) * 6.0;
        let non_lin_trim: f64 = 1.5 / f64::cbrt(non_lin);
        self.wet_chase = f64::from(control_dry_wet);
        let lowpass_speed: f64 = 300.0 / (f64::abs(self.last_lowpass - self.lowpass_chase) + 1.0);
        let highpass_speed: f64 =
            300.0 / (f64::abs(self.last_highpass - self.highpass_chase) + 1.0);
        let wet_speed: f64 = 300.0 / (f64::abs(self.last_wet - self.wet_chase) + 1.0);
        self.last_lowpass = self.lowpass_chase;
        self.last_highpass = self.highpass_chase;
        self.last_wet = self.wet_chase;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let dielectric_scale_l = f64::abs(2.0 - (input_sample_l + non_lin) / non_lin);
            let dielectric_scale_r = f64::abs(2.0 - (input_sample_r + non_lin) / non_lin);
            self.lowpass_base_amount = (self.lowpass_base_amount * lowpass_speed
                + self.lowpass_chase)
                / (lowpass_speed + 1.0);
            // A negative input at maximum nonlinearity can give an IIR
            // coefficient of two or more. Keep some overshoot but ensure
            // every stage's previous sample decays by at least half there.
            let lowpass_amount_l: f64 = (self.lowpass_base_amount * dielectric_scale_l).min(1.5);
            let inv_lowpass_l: f64 = 1.0 - lowpass_amount_l;
            let lowpass_amount_r: f64 = (self.lowpass_base_amount * dielectric_scale_r).min(1.5);
            let inv_lowpass_r: f64 = 1.0 - lowpass_amount_r;
            self.highpass_base_amount = (self.highpass_base_amount * highpass_speed
                + self.highpass_chase)
                / (highpass_speed + 1.0);
            let highpass_amount_l: f64 = (self.highpass_base_amount * dielectric_scale_l).min(1.5);
            let inv_highpass_l: f64 = 1.0 - highpass_amount_l;
            let highpass_amount_r: f64 = (self.highpass_base_amount * dielectric_scale_r).min(1.5);
            let inv_highpass_r: f64 = 1.0 - highpass_amount_r;
            self.wet = (self.wet * wet_speed + self.wet_chase) / (wet_speed + 1.0);
            self.count += 1;
            if self.count > 5 {
                self.count = 0;
            }
            match self.count {
                0 => {
                    self.iir_highpass_al =
                        self.iir_highpass_al * inv_highpass_l + input_sample_l * highpass_amount_l;
                    input_sample_l -= self.iir_highpass_al;
                    self.iir_lowpass_al =
                        self.iir_lowpass_al * inv_lowpass_l + input_sample_l * lowpass_amount_l;
                    input_sample_l = self.iir_lowpass_al;
                    self.iir_highpass_bl =
                        self.iir_highpass_bl * inv_highpass_l + input_sample_l * highpass_amount_l;
                    input_sample_l -= self.iir_highpass_bl;
                    self.iir_lowpass_bl =
                        self.iir_lowpass_bl * inv_lowpass_l + input_sample_l * lowpass_amount_l;
                    input_sample_l = self.iir_lowpass_bl;
                    self.iir_highpass_dl =
                        self.iir_highpass_dl * inv_highpass_l + input_sample_l * highpass_amount_l;
                    input_sample_l -= self.iir_highpass_dl;
                    self.iir_lowpass_dl =
                        self.iir_lowpass_dl * inv_lowpass_l + input_sample_l * lowpass_amount_l;
                    input_sample_l = self.iir_lowpass_dl;
                    self.iir_highpass_ar =
                        self.iir_highpass_ar * inv_highpass_r + input_sample_r * highpass_amount_r;
                    input_sample_r -= self.iir_highpass_ar;
                    self.iir_lowpass_ar =
                        self.iir_lowpass_ar * inv_lowpass_r + input_sample_r * lowpass_amount_r;
                    input_sample_r = self.iir_lowpass_ar;
                    self.iir_highpass_br =
                        self.iir_highpass_br * inv_highpass_r + input_sample_r * highpass_amount_r;
                    input_sample_r -= self.iir_highpass_br;
                    self.iir_lowpass_br =
                        self.iir_lowpass_br * inv_lowpass_r + input_sample_r * lowpass_amount_r;
                    input_sample_r = self.iir_lowpass_br;
                    self.iir_highpass_dr =
                        self.iir_highpass_dr * inv_highpass_r + input_sample_r * highpass_amount_r;
                    input_sample_r -= self.iir_highpass_dr;
                    self.iir_lowpass_dr =
                        self.iir_lowpass_dr * inv_lowpass_r + input_sample_r * lowpass_amount_r;
                    input_sample_r = self.iir_lowpass_dr;
                }
                1 => {
                    self.iir_highpass_al =
                        self.iir_highpass_al * inv_highpass_l + input_sample_l * highpass_amount_l;
                    input_sample_l -= self.iir_highpass_al;
                    self.iir_lowpass_al =
                        self.iir_lowpass_al * inv_lowpass_l + input_sample_l * lowpass_amount_l;
                    input_sample_l = self.iir_lowpass_al;
                    self.iir_highpass_cl =
                        self.iir_highpass_cl * inv_highpass_l + input_sample_l * highpass_amount_l;
                    input_sample_l -= self.iir_highpass_cl;
                    self.iir_lowpass_cl =
                        self.iir_lowpass_cl * inv_lowpass_l + input_sample_l * lowpass_amount_l;
                    input_sample_l = self.iir_lowpass_cl;
                    self.iir_highpass_el =
                        self.iir_highpass_el * inv_highpass_l + input_sample_l * highpass_amount_l;
                    input_sample_l -= self.iir_highpass_el;
                    self.iir_lowpass_el =
                        self.iir_lowpass_el * inv_lowpass_l + input_sample_l * lowpass_amount_l;
                    input_sample_l = self.iir_lowpass_el;
                    self.iir_highpass_ar =
                        self.iir_highpass_ar * inv_highpass_r + input_sample_r * highpass_amount_r;
                    input_sample_r -= self.iir_highpass_ar;
                    self.iir_lowpass_ar =
                        self.iir_lowpass_ar * inv_lowpass_r + input_sample_r * lowpass_amount_r;
                    input_sample_r = self.iir_lowpass_ar;
                    self.iir_highpass_cr =
                        self.iir_highpass_cr * inv_highpass_r + input_sample_r * highpass_amount_r;
                    input_sample_r -= self.iir_highpass_cr;
                    self.iir_lowpass_cr =
                        self.iir_lowpass_cr * inv_lowpass_r + input_sample_r * lowpass_amount_r;
                    input_sample_r = self.iir_lowpass_cr;
                    self.iir_highpass_er =
                        self.iir_highpass_er * inv_highpass_r + input_sample_r * highpass_amount_r;
                    input_sample_r -= self.iir_highpass_er;
                    self.iir_lowpass_er =
                        self.iir_lowpass_er * inv_lowpass_r + input_sample_r * lowpass_amount_r;
                    input_sample_r = self.iir_lowpass_er;
                }
                2 => {
                    self.iir_highpass_al =
                        self.iir_highpass_al * inv_highpass_l + input_sample_l * highpass_amount_l;
                    input_sample_l -= self.iir_highpass_al;
                    self.iir_lowpass_al =
                        self.iir_lowpass_al * inv_lowpass_l + input_sample_l * lowpass_amount_l;
                    input_sample_l = self.iir_lowpass_al;
                    self.iir_highpass_bl =
                        self.iir_highpass_bl * inv_highpass_l + input_sample_l * highpass_amount_l;
                    input_sample_l -= self.iir_highpass_bl;
                    self.iir_lowpass_bl =
                        self.iir_lowpass_bl * inv_lowpass_l + input_sample_l * lowpass_amount_l;
                    input_sample_l = self.iir_lowpass_bl;
                    self.iir_highpass_fl =
                        self.iir_highpass_fl * inv_highpass_l + input_sample_l * highpass_amount_l;
                    input_sample_l -= self.iir_highpass_fl;
                    self.iir_lowpass_fl =
                        self.iir_lowpass_fl * inv_lowpass_l + input_sample_l * lowpass_amount_l;
                    input_sample_l = self.iir_lowpass_fl;
                    self.iir_highpass_ar =
                        self.iir_highpass_ar * inv_highpass_r + input_sample_r * highpass_amount_r;
                    input_sample_r -= self.iir_highpass_ar;
                    self.iir_lowpass_ar =
                        self.iir_lowpass_ar * inv_lowpass_r + input_sample_r * lowpass_amount_r;
                    input_sample_r = self.iir_lowpass_ar;
                    self.iir_highpass_br =
                        self.iir_highpass_br * inv_highpass_r + input_sample_r * highpass_amount_r;
                    input_sample_r -= self.iir_highpass_br;
                    self.iir_lowpass_br =
                        self.iir_lowpass_br * inv_lowpass_r + input_sample_r * lowpass_amount_r;
                    input_sample_r = self.iir_lowpass_br;
                    self.iir_highpass_fr =
                        self.iir_highpass_fr * inv_highpass_r + input_sample_r * highpass_amount_r;
                    input_sample_r -= self.iir_highpass_fr;
                    self.iir_lowpass_fr =
                        self.iir_lowpass_fr * inv_lowpass_r + input_sample_r * lowpass_amount_r;
                    input_sample_r = self.iir_lowpass_fr;
                }
                3 => {
                    self.iir_highpass_al =
                        self.iir_highpass_al * inv_highpass_l + input_sample_l * highpass_amount_l;
                    input_sample_l -= self.iir_highpass_al;
                    self.iir_lowpass_al =
                        self.iir_lowpass_al * inv_lowpass_l + input_sample_l * lowpass_amount_l;
                    input_sample_l = self.iir_lowpass_al;
                    self.iir_highpass_cl =
                        self.iir_highpass_cl * inv_highpass_l + input_sample_l * highpass_amount_l;
                    input_sample_l -= self.iir_highpass_cl;
                    self.iir_lowpass_cl =
                        self.iir_lowpass_cl * inv_lowpass_l + input_sample_l * lowpass_amount_l;
                    input_sample_l = self.iir_lowpass_cl;
                    self.iir_highpass_dl =
                        self.iir_highpass_dl * inv_highpass_l + input_sample_l * highpass_amount_l;
                    input_sample_l -= self.iir_highpass_dl;
                    self.iir_lowpass_dl =
                        self.iir_lowpass_dl * inv_lowpass_l + input_sample_l * lowpass_amount_l;
                    input_sample_l = self.iir_lowpass_dl;
                    self.iir_highpass_ar =
                        self.iir_highpass_ar * inv_highpass_r + input_sample_r * highpass_amount_r;
                    input_sample_r -= self.iir_highpass_ar;
                    self.iir_lowpass_ar =
                        self.iir_lowpass_ar * inv_lowpass_r + input_sample_r * lowpass_amount_r;
                    input_sample_r = self.iir_lowpass_ar;
                    self.iir_highpass_cr =
                        self.iir_highpass_cr * inv_highpass_r + input_sample_r * highpass_amount_r;
                    input_sample_r -= self.iir_highpass_cr;
                    self.iir_lowpass_cr =
                        self.iir_lowpass_cr * inv_lowpass_r + input_sample_r * lowpass_amount_r;
                    input_sample_r = self.iir_lowpass_cr;
                    self.iir_highpass_dr =
                        self.iir_highpass_dr * inv_highpass_r + input_sample_r * highpass_amount_r;
                    input_sample_r -= self.iir_highpass_dr;
                    self.iir_lowpass_dr =
                        self.iir_lowpass_dr * inv_lowpass_r + input_sample_r * lowpass_amount_r;
                    input_sample_r = self.iir_lowpass_dr;
                }
                4 => {
                    self.iir_highpass_al =
                        self.iir_highpass_al * inv_highpass_l + input_sample_l * highpass_amount_l;
                    input_sample_l -= self.iir_highpass_al;
                    self.iir_lowpass_al =
                        self.iir_lowpass_al * inv_lowpass_l + input_sample_l * lowpass_amount_l;
                    input_sample_l = self.iir_lowpass_al;
                    self.iir_highpass_bl =
                        self.iir_highpass_bl * inv_highpass_l + input_sample_l * highpass_amount_l;
                    input_sample_l -= self.iir_highpass_bl;
                    self.iir_lowpass_bl =
                        self.iir_lowpass_bl * inv_lowpass_l + input_sample_l * lowpass_amount_l;
                    input_sample_l = self.iir_lowpass_bl;
                    self.iir_highpass_el =
                        self.iir_highpass_el * inv_highpass_l + input_sample_l * highpass_amount_l;
                    input_sample_l -= self.iir_highpass_el;
                    self.iir_lowpass_el =
                        self.iir_lowpass_el * inv_lowpass_l + input_sample_l * lowpass_amount_l;
                    input_sample_l = self.iir_lowpass_el;
                    self.iir_highpass_ar =
                        self.iir_highpass_ar * inv_highpass_r + input_sample_r * highpass_amount_r;
                    input_sample_r -= self.iir_highpass_ar;
                    self.iir_lowpass_ar =
                        self.iir_lowpass_ar * inv_lowpass_r + input_sample_r * lowpass_amount_r;
                    input_sample_r = self.iir_lowpass_ar;
                    self.iir_highpass_br =
                        self.iir_highpass_br * inv_highpass_r + input_sample_r * highpass_amount_r;
                    input_sample_r -= self.iir_highpass_br;
                    self.iir_lowpass_br =
                        self.iir_lowpass_br * inv_lowpass_r + input_sample_r * lowpass_amount_r;
                    input_sample_r = self.iir_lowpass_br;
                    self.iir_highpass_er =
                        self.iir_highpass_er * inv_highpass_r + input_sample_r * highpass_amount_r;
                    input_sample_r -= self.iir_highpass_er;
                    self.iir_lowpass_er =
                        self.iir_lowpass_er * inv_lowpass_r + input_sample_r * lowpass_amount_r;
                    input_sample_r = self.iir_lowpass_er;
                }
                5 => {
                    self.iir_highpass_al =
                        self.iir_highpass_al * inv_highpass_l + input_sample_l * highpass_amount_l;
                    input_sample_l -= self.iir_highpass_al;
                    self.iir_lowpass_al =
                        self.iir_lowpass_al * inv_lowpass_l + input_sample_l * lowpass_amount_l;
                    input_sample_l = self.iir_lowpass_al;
                    self.iir_highpass_cl =
                        self.iir_highpass_cl * inv_highpass_l + input_sample_l * highpass_amount_l;
                    input_sample_l -= self.iir_highpass_cl;
                    self.iir_lowpass_cl =
                        self.iir_lowpass_cl * inv_lowpass_l + input_sample_l * lowpass_amount_l;
                    input_sample_l = self.iir_lowpass_cl;
                    self.iir_highpass_fl =
                        self.iir_highpass_fl * inv_highpass_l + input_sample_l * highpass_amount_l;
                    input_sample_l -= self.iir_highpass_fl;
                    self.iir_lowpass_fl =
                        self.iir_lowpass_fl * inv_lowpass_l + input_sample_l * lowpass_amount_l;
                    input_sample_l = self.iir_lowpass_fl;
                    self.iir_highpass_ar =
                        self.iir_highpass_ar * inv_highpass_r + input_sample_r * highpass_amount_r;
                    input_sample_r -= self.iir_highpass_ar;
                    self.iir_lowpass_ar =
                        self.iir_lowpass_ar * inv_lowpass_r + input_sample_r * lowpass_amount_r;
                    input_sample_r = self.iir_lowpass_ar;
                    self.iir_highpass_cr =
                        self.iir_highpass_cr * inv_highpass_r + input_sample_r * highpass_amount_r;
                    input_sample_r -= self.iir_highpass_cr;
                    self.iir_lowpass_cr =
                        self.iir_lowpass_cr * inv_lowpass_r + input_sample_r * lowpass_amount_r;
                    input_sample_r = self.iir_lowpass_cr;
                    self.iir_highpass_fr =
                        self.iir_highpass_fr * inv_highpass_r + input_sample_r * highpass_amount_r;
                    input_sample_r -= self.iir_highpass_fr;
                    self.iir_lowpass_fr =
                        self.iir_lowpass_fr * inv_lowpass_r + input_sample_r * lowpass_amount_r;
                    input_sample_r = self.iir_lowpass_fr;
                }
                _ => {}
            }
            input_sample_l =
                dry_sample_l * (1.0 - self.wet) + input_sample_l * non_lin_trim * self.wet;
            input_sample_r =
                dry_sample_r * (1.0 - self.wet) + input_sample_r * non_lin_trim * self.wet;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
