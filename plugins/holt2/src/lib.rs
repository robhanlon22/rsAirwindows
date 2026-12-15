//! Holt2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Holt2",
    "rsholu",
    &[
        Parameter::new("Freq", 1.0),
        Parameter::new("Reso", 0.5),
        Parameter::new("Poles", 1.0).linear(0.0, 8.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    previous_sample_al: f64,
    previous_trend_al: f64,
    previous_sample_bl: f64,
    previous_trend_bl: f64,
    previous_sample_cl: f64,
    previous_trend_cl: f64,
    previous_sample_dl: f64,
    previous_trend_dl: f64,
    previous_sample_el: f64,
    previous_trend_el: f64,
    previous_sample_fl: f64,
    previous_trend_fl: f64,
    previous_sample_gl: f64,
    previous_trend_gl: f64,
    previous_sample_hl: f64,
    previous_trend_hl: f64,
    previous_sample_ar: f64,
    previous_trend_ar: f64,
    previous_sample_br: f64,
    previous_trend_br: f64,
    previous_sample_cr: f64,
    previous_trend_cr: f64,
    previous_sample_dr: f64,
    previous_trend_dr: f64,
    previous_sample_er: f64,
    previous_trend_er: f64,
    previous_sample_fr: f64,
    previous_trend_fr: f64,
    previous_sample_gr: f64,
    previous_trend_gr: f64,
    previous_sample_hr: f64,
    previous_trend_hr: f64,
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[
            control_freq,
            control_reso,
            control_poles,
            control_output,
            control_dry_wet,
        ] = params;
        let mut alpha = f64::powf(f64::from(control_freq), 4.0) + 1e-05;
        if alpha > 1.0 {
            alpha = 1.0;
        }
        let res_control = f64::from(control_reso) * 0.15 + 0.12;
        let beta: f64 = alpha * f64::powf(res_control, 2.0);
        alpha += (1.0 - beta) * f64::powf(f64::from(control_freq), 3.0);
        if alpha > 1.0 {
            alpha = 1.0;
        }
        let mut trend: f64;
        let mut forecast: f64;
        let [a_wet, b_wet, c_wet, d_wet, e_wet, f_wet, g_wet, h_wet] =
            math::stage_mix(f64::from(control_poles));
        let gain = f64::from(control_output);
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            if a_wet > 0.0 {
                trend = beta * (input_sample_l - self.previous_sample_al)
                    + (0.999 - beta) * self.previous_trend_al;
                forecast = self.previous_sample_al + self.previous_trend_al;
                input_sample_l = alpha * input_sample_l + (0.999 - alpha) * forecast;
                self.previous_sample_al = input_sample_l;
                self.previous_trend_al = trend;
                input_sample_l = input_sample_l * a_wet + dry_sample_l * (1.0 - a_wet);
                trend = beta * (input_sample_r - self.previous_sample_ar)
                    + (0.999 - beta) * self.previous_trend_ar;
                forecast = self.previous_sample_ar + self.previous_trend_ar;
                input_sample_r = alpha * input_sample_r + (0.999 - alpha) * forecast;
                self.previous_sample_ar = input_sample_r;
                self.previous_trend_ar = trend;
                input_sample_r = input_sample_r * a_wet + dry_sample_r * (1.0 - a_wet);
            }
            if b_wet > 0.0 {
                trend = beta * (input_sample_l - self.previous_sample_bl)
                    + (0.999 - beta) * self.previous_trend_bl;
                forecast = self.previous_sample_bl + self.previous_trend_bl;
                input_sample_l = alpha * input_sample_l + (0.999 - alpha) * forecast;
                self.previous_sample_bl = input_sample_l;
                self.previous_trend_bl = trend;
                input_sample_l = input_sample_l * b_wet + self.previous_sample_al * (1.0 - b_wet);
                trend = beta * (input_sample_r - self.previous_sample_br)
                    + (0.999 - beta) * self.previous_trend_br;
                forecast = self.previous_sample_br + self.previous_trend_br;
                input_sample_r = alpha * input_sample_r + (0.999 - alpha) * forecast;
                self.previous_sample_br = input_sample_r;
                self.previous_trend_br = trend;
                input_sample_r = input_sample_r * b_wet + self.previous_sample_ar * (1.0 - b_wet);
            }
            if c_wet > 0.0 {
                trend = beta * (input_sample_l - self.previous_sample_cl)
                    + (0.999 - beta) * self.previous_trend_cl;
                forecast = self.previous_sample_cl + self.previous_trend_cl;
                input_sample_l = alpha * input_sample_l + (0.999 - alpha) * forecast;
                self.previous_sample_cl = input_sample_l;
                self.previous_trend_cl = trend;
                input_sample_l = input_sample_l * c_wet + self.previous_sample_bl * (1.0 - c_wet);
                trend = beta * (input_sample_r - self.previous_sample_cr)
                    + (0.999 - beta) * self.previous_trend_cr;
                forecast = self.previous_sample_cr + self.previous_trend_cr;
                input_sample_r = alpha * input_sample_r + (0.999 - alpha) * forecast;
                self.previous_sample_cr = input_sample_r;
                self.previous_trend_cr = trend;
                input_sample_r = input_sample_r * c_wet + self.previous_sample_br * (1.0 - c_wet);
            }
            if d_wet > 0.0 {
                trend = beta * (input_sample_l - self.previous_sample_dl)
                    + (0.999 - beta) * self.previous_trend_dl;
                forecast = self.previous_sample_dl + self.previous_trend_dl;
                input_sample_l = alpha * input_sample_l + (0.999 - alpha) * forecast;
                self.previous_sample_dl = input_sample_l;
                self.previous_trend_dl = trend;
                input_sample_l = input_sample_l * d_wet + self.previous_sample_cl * (1.0 - d_wet);
                trend = beta * (input_sample_r - self.previous_sample_dr)
                    + (0.999 - beta) * self.previous_trend_dr;
                forecast = self.previous_sample_dr + self.previous_trend_dr;
                input_sample_r = alpha * input_sample_r + (0.999 - alpha) * forecast;
                self.previous_sample_dr = input_sample_r;
                self.previous_trend_dr = trend;
                input_sample_r = input_sample_r * d_wet + self.previous_sample_cr * (1.0 - d_wet);
            }
            if e_wet > 0.0 {
                trend = beta * (input_sample_l - self.previous_sample_el)
                    + (0.999 - beta) * self.previous_trend_el;
                forecast = self.previous_sample_el + self.previous_trend_el;
                input_sample_l = alpha * input_sample_l + (0.999 - alpha) * forecast;
                self.previous_sample_el = input_sample_l;
                self.previous_trend_el = trend;
                input_sample_l = input_sample_l * e_wet + self.previous_sample_dl * (1.0 - e_wet);
                trend = beta * (input_sample_r - self.previous_sample_er)
                    + (0.999 - beta) * self.previous_trend_er;
                forecast = self.previous_sample_er + self.previous_trend_er;
                input_sample_r = alpha * input_sample_r + (0.999 - alpha) * forecast;
                self.previous_sample_er = input_sample_r;
                self.previous_trend_er = trend;
                input_sample_r = input_sample_r * e_wet + self.previous_sample_dr * (1.0 - e_wet);
            }
            if f_wet > 0.0 {
                trend = beta * (input_sample_l - self.previous_sample_fl)
                    + (0.999 - beta) * self.previous_trend_fl;
                forecast = self.previous_sample_fl + self.previous_trend_fl;
                input_sample_l = alpha * input_sample_l + (0.999 - alpha) * forecast;
                self.previous_sample_fl = input_sample_l;
                self.previous_trend_fl = trend;
                input_sample_l = input_sample_l * f_wet + self.previous_sample_el * (1.0 - f_wet);
                trend = beta * (input_sample_r - self.previous_sample_fr)
                    + (0.999 - beta) * self.previous_trend_fr;
                forecast = self.previous_sample_fr + self.previous_trend_fr;
                input_sample_r = alpha * input_sample_r + (0.999 - alpha) * forecast;
                self.previous_sample_fr = input_sample_r;
                self.previous_trend_fr = trend;
                input_sample_r = input_sample_r * f_wet + self.previous_sample_er * (1.0 - f_wet);
            }
            if g_wet > 0.0 {
                trend = beta * (input_sample_l - self.previous_sample_gl)
                    + (0.999 - beta) * self.previous_trend_gl;
                forecast = self.previous_sample_gl + self.previous_trend_gl;
                input_sample_l = alpha * input_sample_l + (0.999 - alpha) * forecast;
                self.previous_sample_gl = input_sample_l;
                self.previous_trend_gl = trend;
                input_sample_l = input_sample_l * g_wet + self.previous_sample_fl * (1.0 - g_wet);
                trend = beta * (input_sample_r - self.previous_sample_gr)
                    + (0.999 - beta) * self.previous_trend_gr;
                forecast = self.previous_sample_gr + self.previous_trend_gr;
                input_sample_r = alpha * input_sample_r + (0.999 - alpha) * forecast;
                self.previous_sample_gr = input_sample_r;
                self.previous_trend_gr = trend;
                input_sample_r = input_sample_r * g_wet + self.previous_sample_fr * (1.0 - g_wet);
            }
            if h_wet > 0.0 {
                trend = beta * (input_sample_l - self.previous_sample_hl)
                    + (0.999 - beta) * self.previous_trend_hl;
                forecast = self.previous_sample_hl + self.previous_trend_hl;
                input_sample_l = alpha * input_sample_l + (0.999 - alpha) * forecast;
                self.previous_sample_hl = input_sample_l;
                self.previous_trend_hl = trend;
                input_sample_l = input_sample_l * h_wet + self.previous_sample_gl * (1.0 - h_wet);
                trend = beta * (input_sample_r - self.previous_sample_hr)
                    + (0.999 - beta) * self.previous_trend_hr;
                forecast = self.previous_sample_hr + self.previous_trend_hr;
                input_sample_r = alpha * input_sample_r + (0.999 - alpha) * forecast;
                self.previous_sample_hr = input_sample_r;
                self.previous_trend_hr = trend;
                input_sample_r = input_sample_r * h_wet + self.previous_sample_gr * (1.0 - h_wet);
            }
            if gain < 1.0 {
                input_sample_l *= gain;
                input_sample_r *= gain;
            }
            let mixed = math::mix(
                [dry_sample_l, dry_sample_r],
                [input_sample_l, input_sample_r],
                wet,
            );
            [*left_sample, *right_sample] = self.noise.output(mixed, precision);
        }
    }
}
