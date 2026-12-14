//! Density2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Density2",
    "rsden2",
    &[
        Parameter::new("Density", 0.2).linear(-1.0, 4.0),
        Parameter::new("Highpass", 0.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    last3_sample_l: f64,
    last2_sample_l: f64,
    last1_sample_l: f64,
    ata_al: f64,
    ata_bl: f64,
    ata_cl: f64,
    last_diff_sample_l: f64,
    iir_sample_al: f64,
    iir_sample_bl: f64,
    last3_sample_r: f64,
    last2_sample_r: f64,
    last1_sample_r: f64,
    ata_ar: f64,
    ata_br: f64,
    ata_cr: f64,
    last_diff_sample_r: f64,
    iir_sample_ar: f64,
    iir_sample_br: f64,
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
        let &[control_density, control_highpass, control_output, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut density = f64::from(control_density) * 5.0 - 1.0;
        let mut out = f64::abs(density);
        while out > 1.0 {
            out -= 1.0;
        }
        density = density * f64::abs(density);
        let iir_amount = f64::powf(f64::from(control_highpass), 3.0) / overallscale;
        let output = f64::from(control_output);
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let mut halfway_sample_l: f64 = (input_sample_l
                + self.last1_sample_l
                + (-self.last2_sample_l + self.last3_sample_l) * 0.041421356237309505)
                / 2.0;
            let half_dry_sample_l: f64 = halfway_sample_l;
            let mut halfway_sample_r: f64 = (input_sample_r
                + self.last1_sample_r
                + (-self.last2_sample_r + self.last3_sample_r) * 0.041421356237309505)
                / 2.0;
            let half_dry_sample_r: f64 = halfway_sample_r;
            self.last3_sample_l = self.last2_sample_l;
            self.last2_sample_l = self.last1_sample_l;
            self.last1_sample_l = input_sample_l;
            self.last3_sample_r = self.last2_sample_r;
            self.last2_sample_r = self.last1_sample_r;
            self.last1_sample_r = input_sample_r;
            self.iir_sample_bl =
                self.iir_sample_bl * (1.0 - iir_amount) + halfway_sample_l * iir_amount;
            halfway_sample_l -= self.iir_sample_bl;
            self.iir_sample_br =
                self.iir_sample_br * (1.0 - iir_amount) + halfway_sample_r * iir_amount;
            halfway_sample_r -= self.iir_sample_br;
            let mut bridgerectifier: f64;
            let mut count: f64 = density;
            while count > 1.0 {
                bridgerectifier = f64::abs(halfway_sample_l) * 1.57079633;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if halfway_sample_l > 0.0 {
                    halfway_sample_l = bridgerectifier;
                } else {
                    halfway_sample_l = -bridgerectifier;
                }
                count -= 1.0;
            }
            bridgerectifier = f64::abs(halfway_sample_l) * 1.57079633;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            if density > 0.0 {
                bridgerectifier = f64::sin(bridgerectifier);
            } else {
                bridgerectifier = 1.0 - f64::cos(bridgerectifier);
            }
            if halfway_sample_l > 0.0 {
                halfway_sample_l = halfway_sample_l * (1.0 - out) + bridgerectifier * out;
            } else {
                halfway_sample_l = halfway_sample_l * (1.0 - out) - bridgerectifier * out;
            }
            count = density;
            while count > 1.0 {
                bridgerectifier = f64::abs(halfway_sample_r) * 1.57079633;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if halfway_sample_r > 0.0 {
                    halfway_sample_r = bridgerectifier;
                } else {
                    halfway_sample_r = -bridgerectifier;
                }
                count -= 1.0;
            }
            bridgerectifier = f64::abs(halfway_sample_r) * 1.57079633;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            if density > 0.0 {
                bridgerectifier = f64::sin(bridgerectifier);
            } else {
                bridgerectifier = 1.0 - f64::cos(bridgerectifier);
            }
            if halfway_sample_r > 0.0 {
                halfway_sample_r = halfway_sample_r * (1.0 - out) + bridgerectifier * out;
            } else {
                halfway_sample_r = halfway_sample_r * (1.0 - out) - bridgerectifier * out;
            }
            self.ata_cl = halfway_sample_l - half_dry_sample_l;
            self.ata_al *= 0.915965594177219;
            self.ata_bl *= 0.915965594177219;
            self.ata_bl += self.ata_cl;
            self.ata_al -= self.ata_cl;
            self.ata_cl = self.ata_bl;
            let half_diff_sample_l: f64 = self.ata_cl * 0.915965594177219;
            self.ata_cr = halfway_sample_r - half_dry_sample_r;
            self.ata_ar *= 0.915965594177219;
            self.ata_br *= 0.915965594177219;
            self.ata_br += self.ata_cr;
            self.ata_ar -= self.ata_cr;
            self.ata_cr = self.ata_br;
            let half_diff_sample_r: f64 = self.ata_cr * 0.915965594177219;
            self.iir_sample_al =
                self.iir_sample_al * (1.0 - iir_amount) + input_sample_l * iir_amount;
            input_sample_l -= self.iir_sample_al;
            self.iir_sample_ar =
                self.iir_sample_ar * (1.0 - iir_amount) + input_sample_r * iir_amount;
            input_sample_r -= self.iir_sample_ar;
            count = density;
            while count > 1.0 {
                bridgerectifier = f64::abs(input_sample_l) * 1.57079633;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if input_sample_l > 0.0 {
                    input_sample_l = bridgerectifier;
                } else {
                    input_sample_l = -bridgerectifier;
                }
                count -= 1.0;
            }
            bridgerectifier = f64::abs(input_sample_l) * 1.57079633;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            if density > 0.0 {
                bridgerectifier = f64::sin(bridgerectifier);
            } else {
                bridgerectifier = 1.0 - f64::cos(bridgerectifier);
            }
            if input_sample_l > 0.0 {
                input_sample_l = input_sample_l * (1.0 - out) + bridgerectifier * out;
            } else {
                input_sample_l = input_sample_l * (1.0 - out) - bridgerectifier * out;
            }
            count = density;
            while count > 1.0 {
                bridgerectifier = f64::abs(input_sample_r) * 1.57079633;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if input_sample_r > 0.0 {
                    input_sample_r = bridgerectifier;
                } else {
                    input_sample_r = -bridgerectifier;
                }
                count -= 1.0;
            }
            bridgerectifier = f64::abs(input_sample_r) * 1.57079633;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            if density > 0.0 {
                bridgerectifier = f64::sin(bridgerectifier);
            } else {
                bridgerectifier = 1.0 - f64::cos(bridgerectifier);
            }
            if input_sample_r > 0.0 {
                input_sample_r = input_sample_r * (1.0 - out) + bridgerectifier * out;
            } else {
                input_sample_r = input_sample_r * (1.0 - out) - bridgerectifier * out;
            }
            self.ata_cl = input_sample_l - dry_sample_l;
            self.ata_al *= 0.915965594177219;
            self.ata_bl *= 0.915965594177219;
            self.ata_al += self.ata_cl;
            self.ata_bl -= self.ata_cl;
            self.ata_cl = self.ata_al;
            let diff_sample_l: f64 = self.ata_cl * 0.915965594177219;
            self.ata_cr = input_sample_r - dry_sample_r;
            self.ata_ar *= 0.915965594177219;
            self.ata_br *= 0.915965594177219;
            self.ata_ar += self.ata_cr;
            self.ata_br -= self.ata_cr;
            self.ata_cr = self.ata_ar;
            let diff_sample_r: f64 = self.ata_cr * 0.915965594177219;
            input_sample_l = dry_sample_l
                + (diff_sample_l + half_diff_sample_l + self.last_diff_sample_l) / 1.187;
            self.last_diff_sample_l = diff_sample_l / 2.0;
            input_sample_l *= output;
            input_sample_l = dry_sample_l * (1.0 - wet) + input_sample_l * wet;
            input_sample_r = dry_sample_r
                + (diff_sample_r + half_diff_sample_r + self.last_diff_sample_r) / 1.187;
            self.last_diff_sample_r = diff_sample_r / 2.0;
            input_sample_r *= output;
            input_sample_r = dry_sample_r * (1.0 - wet) + input_sample_r * wet;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
