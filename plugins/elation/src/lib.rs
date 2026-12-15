//! Elation · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::convolution::{History, consoles};
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Elation",
    "rselat",
    &[
        Parameter::new("Dry/Wet", 1.0),
        Parameter::new("Persnlty", 0.3333333).linear(0.0, 3.0),
        Parameter::new("Drive", 0.3333333).linear(0.0, 3.0),
        Parameter::new("Output", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    comp_al: f64,
    comp_bl: f64,
    comp_cl: f64,
    comp_dl: f64,
    previous_l: f64,
    previous_bl: f64,
    comp_ar: f64,
    comp_br: f64,
    comp_cr: f64,
    comp_dr: f64,
    previous_r: f64,
    previous_br: f64,
    flip: bool,
    color_r: History<{ consoles::VIBE.len() }>,
    last_sample_r: f64,
    color_l: History<{ consoles::VIBE.len() }>,
    last_sample_l: f64,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            comp_al: 1.0,
            comp_bl: 1.0,
            comp_cl: 1.0,
            comp_dl: 1.0,
            previous_l: 0.0,
            previous_bl: 0.0,
            comp_ar: 1.0,
            comp_br: 1.0,
            comp_cr: 1.0,
            comp_dr: 1.0,
            previous_r: 0.0,
            previous_br: 0.0,
            flip: false,
            color_r: History::default(),
            last_sample_r: 0.0,
            color_l: History::default(),
            last_sample_l: 0.0,
            noise: noise::Stereo::default(),
        }
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[
            control_dry_wet,
            control_persnlty,
            control_drive,
            control_output,
        ] = params;
        let wet = f64::from(control_dry_wet);
        let mut sqdrive = f64::from(control_persnlty) * 3.0;
        if sqdrive > 1.0 {
            sqdrive *= sqdrive;
        }
        sqdrive = f64::sqrt(sqdrive);
        let mut indrive = f64::from(control_drive) * 3.0;
        let compthreshold: f64 = (6.0 - indrive) / 6.0;
        let recoveryspd: f64 = indrive / 32.0;
        if indrive > 1.0 {
            indrive *= indrive;
        }
        indrive *= 1.0 + 0.226 * sqdrive;
        let mut randy: f64;
        let outlevel = f64::from(control_output);
        let mut thresh_sample: f64;
        let mut ab_sample: f64;
        let mut output_sample: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l *= indrive;
            input_sample_r *= indrive;
            ab_sample = f64::abs(input_sample_l);
            if ab_sample > self.previous_l {
                thresh_sample = self.previous_l;
            } else {
                thresh_sample = ab_sample;
            }
            if thresh_sample > 2.0 {
                self.comp_al = (self.comp_al + 1.0 / thresh_sample) / 2.0;
                self.comp_bl = (self.comp_bl + 1.0 / thresh_sample) / 2.0;
            }
            if self.flip {
                input_sample_l *= self.comp_al;
                thresh_sample *= self.comp_al;
                if thresh_sample > compthreshold {
                    self.comp_al =
                        (self.comp_al + self.comp_al + compthreshold / thresh_sample) / 3.0;
                } else if self.comp_al < 1.0 {
                    self.comp_al += f64::powf((1.0 - self.comp_al) * recoveryspd, 7.0);
                }
            } else {
                input_sample_l *= self.comp_bl;
                thresh_sample *= self.comp_bl;
                if thresh_sample > compthreshold {
                    self.comp_bl =
                        (self.comp_bl + self.comp_bl + compthreshold / thresh_sample) / 3.0;
                } else if self.comp_bl < 1.0 {
                    self.comp_bl += f64::powf((1.0 - self.comp_bl) * recoveryspd, 7.0);
                }
            }
            self.previous_l = ab_sample;
            ab_sample = f64::abs(input_sample_r);
            if ab_sample > self.previous_r {
                thresh_sample = self.previous_r;
            } else {
                thresh_sample = ab_sample;
            }
            if thresh_sample > 2.0 {
                self.comp_ar = (self.comp_ar + 1.0 / thresh_sample) / 2.0;
                self.comp_br = (self.comp_br + 1.0 / thresh_sample) / 2.0;
            }
            if self.flip {
                input_sample_r *= self.comp_ar;
                thresh_sample *= self.comp_ar;
                if thresh_sample > compthreshold {
                    self.comp_ar =
                        (self.comp_ar + self.comp_ar + compthreshold / thresh_sample) / 3.0;
                } else if self.comp_ar < 1.0 {
                    self.comp_ar += f64::powf((1.0 - self.comp_ar) * recoveryspd, 7.0);
                }
            } else {
                input_sample_r *= self.comp_br;
                thresh_sample *= self.comp_br;
                if thresh_sample > compthreshold {
                    self.comp_br =
                        (self.comp_br + self.comp_br + compthreshold / thresh_sample) / 3.0;
                } else if self.comp_br < 1.0 {
                    self.comp_br += f64::powf((1.0 - self.comp_br) * recoveryspd, 7.0);
                }
            }
            self.previous_r = ab_sample;
            if sqdrive > 0.0 {
                input_sample_l = self.color_l.color(input_sample_l, sqdrive, consoles::VIBE);
                input_sample_r = self.color_r.color(input_sample_r, sqdrive, consoles::VIBE);
            }
            ab_sample = f64::abs(input_sample_l);
            if ab_sample > self.previous_bl {
                thresh_sample = self.previous_bl;
            } else {
                thresh_sample = ab_sample;
            }
            if thresh_sample > 2.0 {
                self.comp_cl = (self.comp_cl + 1.0 / thresh_sample) / 2.0;
                self.comp_dl = (self.comp_dl + 1.0 / thresh_sample) / 2.0;
            }
            if self.flip {
                input_sample_l *= self.comp_cl;
                thresh_sample *= self.comp_cl;
                if thresh_sample > compthreshold {
                    self.comp_cl =
                        (self.comp_cl + self.comp_cl + compthreshold / thresh_sample) / 3.0;
                } else if self.comp_cl < 1.0 {
                    self.comp_cl += f64::powf((1.0 - self.comp_cl) * recoveryspd, 7.0);
                }
            } else {
                input_sample_l *= self.comp_dl;
                thresh_sample *= self.comp_dl;
                if thresh_sample > compthreshold {
                    self.comp_dl =
                        (self.comp_dl + self.comp_dl + compthreshold / thresh_sample) / 3.0;
                } else if self.comp_dl < 1.0 {
                    self.comp_dl += f64::powf((1.0 - self.comp_dl) * recoveryspd, 7.0);
                }
            }
            self.previous_bl = ab_sample;
            ab_sample = f64::abs(input_sample_r);
            if ab_sample > self.previous_br {
                thresh_sample = self.previous_br;
            } else {
                thresh_sample = ab_sample;
            }
            if thresh_sample > 2.0 {
                self.comp_cr = (self.comp_cr + 1.0 / thresh_sample) / 2.0;
                self.comp_dr = (self.comp_dr + 1.0 / thresh_sample) / 2.0;
            }
            if self.flip {
                input_sample_r *= self.comp_cr;
                thresh_sample *= self.comp_cr;
                if thresh_sample > compthreshold {
                    self.comp_cr =
                        (self.comp_cr + self.comp_cr + compthreshold / thresh_sample) / 3.0;
                } else if self.comp_cr < 1.0 {
                    self.comp_cr += f64::powf((1.0 - self.comp_cr) * recoveryspd, 7.0);
                }
            } else {
                input_sample_r *= self.comp_dr;
                thresh_sample *= self.comp_dr;
                if thresh_sample > compthreshold {
                    self.comp_dr =
                        (self.comp_dr + self.comp_dr + compthreshold / thresh_sample) / 3.0;
                } else if self.comp_dr < 1.0 {
                    self.comp_dr += f64::powf((1.0 - self.comp_dr) * recoveryspd, 7.0);
                }
            }
            self.previous_br = ab_sample;
            self.flip = !self.flip;
            randy = f64::from(self.noise.left) / noise::UINT_MAX * 0.054;
            output_sample = ((input_sample_l * (1.0 - randy) + self.last_sample_l * randy) * wet
                + dry_sample_l * (1.0 - wet))
                * outlevel;
            self.last_sample_l = input_sample_l;
            input_sample_l = output_sample;
            randy = f64::from(self.noise.right) / noise::UINT_MAX * 0.054;
            output_sample = ((input_sample_r * (1.0 - randy) + self.last_sample_r * randy) * wet
                + dry_sample_r * (1.0 - wet))
                * outlevel;
            self.last_sample_r = input_sample_r;
            input_sample_r = output_sample;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
