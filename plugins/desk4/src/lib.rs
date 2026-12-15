//! Desk4 · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, buffer, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Desk4",
    "rsdkti",
    &[
        Parameter::new("Overdrive", 0.27),
        Parameter::new("Hi Choke", 0.18),
        Parameter::new("Power Sag", 0.26),
        Parameter::new("Frequency", 0.54),
        Parameter::new("Output Trim", 0.84),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    d_l: Box<[f64]>,
    control_l: f64,
    last_sample_l: f64,
    last_out_sample_l: f64,
    last_slew_l: f64,
    d_r: Box<[f64]>,
    control_r: f64,
    last_sample_r: f64,
    last_out_sample_r: f64,
    last_slew_r: f64,
    gcount: i32,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            d_l: buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 10000),
            control_l: 0.0,
            last_sample_l: 0.0,
            last_out_sample_l: 0.0,
            last_slew_l: 0.0,
            d_r: buffer(old.map(|s| &mut s.d_r), 0.0, 10000),
            control_r: 0.0,
            last_sample_r: 0.0,
            last_out_sample_r: 0.0,
            last_slew_r: 0.0,
            gcount: 0,
            noise: noise::Stereo::default(),
        }
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[
            control_overdrive,
            control_hi_choke,
            control_power_sag,
            control_frequency,
            control_output_trim,
            control_dry_wet,
        ] = params;
        let overallscale = math::scale(sample_rate);
        let gain = f64::powf(f64::from(control_overdrive), 2.0) * 10.0 + 0.0001;
        let gaintrim = f64::powf(f64::from(control_overdrive), 2.0) * 2.0 + 1.0;
        let mut slewgain = f64::powf(f64::from(control_hi_choke), 3.0) * 40.0 + 0.0001;
        let mut prevslew: f64 = 0.105;
        let intensity = f64::powf(f64::from(control_power_sag), 6.0) * 15.0 + 0.0001;
        let depth_a = f64::powf(f64::from(control_frequency), 4.0) * 940.0 + 1e-05;
        let mut offset_a: i32 = (depth_a * overallscale) as i32;
        offset_a = offset_a.clamp(1, 4880);
        let mut balance_b: f64 = 0.0001;
        slewgain *= overallscale;
        prevslew *= overallscale;
        balance_b /= overallscale;
        let outputgain = f64::from(control_output_trim);
        let wet = f64::from(control_dry_wet);
        let mut clamp_l: f64;
        let mut clamp_r: f64;
        let mut thickness_l: f64;
        let mut thickness_r: f64;
        let mut out: f64;
        let balance_a: f64 = 1.0 - balance_b;
        let mut bridgerectifier: f64;
        let mut slew_l: f64;
        let mut slew_r: f64;
        let mut comb_sample_l: f64;
        let mut comb_sample_r: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            if self.gcount < 0 || self.gcount > 4900 {
                self.gcount = 4900;
            }
            self.d_l[(self.gcount + 4900) as usize] = {
                self.d_l[self.gcount as usize] = f64::abs(input_sample_l) * intensity;
                self.d_l[self.gcount as usize]
            };
            self.control_l += self.d_l[self.gcount as usize] / f64::from(offset_a);
            self.control_l -= self.d_l[(self.gcount + offset_a) as usize] / f64::from(offset_a);
            self.control_l -= 1e-06;
            clamp_l = 1.0;
            if self.control_l < 0.0 {
                self.control_l = 0.0;
            }
            if self.control_l > 1.0 {
                clamp_l -= self.control_l - 1.0;
                self.control_l = 1.0;
            }
            if clamp_l < 0.5 {
                clamp_l = 0.5;
            }
            self.d_r[(self.gcount + 4900) as usize] = {
                self.d_r[self.gcount as usize] = f64::abs(input_sample_r) * intensity;
                self.d_r[self.gcount as usize]
            };
            self.control_r += self.d_r[self.gcount as usize] / f64::from(offset_a);
            self.control_r -= self.d_r[(self.gcount + offset_a) as usize] / f64::from(offset_a);
            self.control_r -= 1e-06;
            clamp_r = 1.0;
            if self.control_r < 0.0 {
                self.control_r = 0.0;
            }
            if self.control_r > 1.0 {
                clamp_r -= self.control_r - 1.0;
                self.control_r = 1.0;
            }
            if clamp_r < 0.5 {
                clamp_r = 0.5;
            }
            self.gcount -= 1;
            thickness_l = (1.0 - self.control_l) * 2.0 - 1.0;
            thickness_r = (1.0 - self.control_r) * 2.0 - 1.0;
            out = f64::abs(thickness_l);
            bridgerectifier = f64::abs(input_sample_l);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            if thickness_l > 0.0 {
                bridgerectifier = f64::sin(bridgerectifier);
            } else {
                bridgerectifier = 1.0 - f64::cos(bridgerectifier);
            }
            if input_sample_l > 0.0 {
                input_sample_l = input_sample_l * (1.0 - out) + bridgerectifier * out;
            } else {
                input_sample_l = input_sample_l * (1.0 - out) - bridgerectifier * out;
            }
            out = f64::abs(thickness_r);
            bridgerectifier = f64::abs(input_sample_r);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            if thickness_r > 0.0 {
                bridgerectifier = f64::sin(bridgerectifier);
            } else {
                bridgerectifier = 1.0 - f64::cos(bridgerectifier);
            }
            if input_sample_r > 0.0 {
                input_sample_r = input_sample_r * (1.0 - out) + bridgerectifier * out;
            } else {
                input_sample_r = input_sample_r * (1.0 - out) - bridgerectifier * out;
            }
            input_sample_l *= clamp_l;
            input_sample_r *= clamp_r;
            slew_l = input_sample_l - self.last_sample_l;
            self.last_sample_l = input_sample_l;
            slew_r = input_sample_r - self.last_sample_r;
            self.last_sample_r = input_sample_r;
            bridgerectifier = f64::abs(slew_l * slewgain);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.0;
            } else {
                bridgerectifier = f64::sin(bridgerectifier);
            }
            if slew_l > 0.0 {
                slew_l = bridgerectifier / slewgain;
            } else {
                slew_l = -(bridgerectifier / slewgain);
            }
            bridgerectifier = f64::abs(slew_r * slewgain);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.0;
            } else {
                bridgerectifier = f64::sin(bridgerectifier);
            }
            if slew_r > 0.0 {
                slew_r = bridgerectifier / slewgain;
            } else {
                slew_r = -(bridgerectifier / slewgain);
            }
            input_sample_l =
                self.last_out_sample_l * balance_a + self.last_sample_l * balance_b + slew_l;
            self.last_out_sample_l = input_sample_l;
            input_sample_r =
                self.last_out_sample_r * balance_a + self.last_sample_r * balance_b + slew_r;
            self.last_out_sample_r = input_sample_r;
            comb_sample_l = f64::abs(dry_sample_l * self.last_sample_l);
            if comb_sample_l > 1.0 {
                comb_sample_l = 1.0;
            }
            comb_sample_r = f64::abs(dry_sample_r * self.last_sample_r);
            if comb_sample_r > 1.0 {
                comb_sample_r = 1.0;
            }
            input_sample_l -= self.last_slew_l * comb_sample_l * prevslew;
            self.last_slew_l = slew_l;
            input_sample_r -= self.last_slew_r * comb_sample_r * prevslew;
            self.last_slew_r = slew_r;
            input_sample_l *= gain;
            bridgerectifier = f64::abs(input_sample_l);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.0;
            } else {
                bridgerectifier = f64::sin(bridgerectifier);
            }
            if input_sample_l > 0.0 {
                input_sample_l = bridgerectifier;
            } else {
                input_sample_l = -bridgerectifier;
            }
            input_sample_l /= gain;
            input_sample_l *= gaintrim;
            input_sample_r *= gain;
            bridgerectifier = f64::abs(input_sample_r);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.0;
            } else {
                bridgerectifier = f64::sin(bridgerectifier);
            }
            if input_sample_r > 0.0 {
                input_sample_r = bridgerectifier;
            } else {
                input_sample_r = -bridgerectifier;
            }
            input_sample_r /= gain;
            input_sample_r *= gaintrim;
            if outputgain != 1.0 {
                input_sample_l *= outputgain;
                input_sample_r *= outputgain;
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
