//! Compresaturator · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, buffer, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Compresaturator",
    "rscmsr",
    &[
        Parameter::new("Drive", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Clamp", 0.5).linear(0.0, 100.0).unit("%"),
        Parameter::new("Expand", 0.5)
            .curve(|x| x * x * 5000.0)
            .unit("sa"),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    noise: noise::Stereo,
    d_count: i32,
    d_l: Box<[f32]>,
    last_width_l: i32,
    pad_factor_l: f64,
    d_r: Box<[f32]>,
    last_width_r: i32,
    pad_factor_r: f64,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            noise: noise::Stereo::default(),
            d_count: 0,
            d_l: buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 11000),
            last_width_l: 500,
            pad_factor_l: 0.0,
            d_r: buffer(old.map(|s| &mut s.d_r), 0.0, 11000),
            last_width_r: 500,
            pad_factor_r: 0.0,
        }
    }
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[
            control_drive,
            control_clamp,
            control_expand,
            control_output,
            control_dry_wet,
        ] = params;
        let inputgain = f64::powf(10.0, (f64::from(control_drive) * 24.0 - 12.0) / 20.0);
        let mut sat_comp = f64::from(control_clamp) * 2.0;
        // Keep each precision's expansion curve. The gain detector and
        // its delay line must be updated before advancing the shared cursor.
        let curve = control_expand * control_expand;
        let mut widest_range = ((if precision.is_single() {
            curve * control_expand
        } else {
            curve
        }) * 5000.0f32) as i32;
        if widest_range < 50 {
            widest_range = 50;
        }
        sat_comp += f64::from(widest_range) / 3000.0 * sat_comp;
        let output = f64::from(control_output);
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*left_sample, *right_sample);
            let [mut input_sample_l, mut input_sample_r] = dry;
            if self.d_count < 1 || self.d_count > 5000 {
                self.d_count = 5000;
            }
            let mut temp: f64 = input_sample_l;
            let mut vari_speed: f64 =
                1.0 + self.pad_factor_l / f64::from(self.last_width_l) * sat_comp;
            if vari_speed < 1.0 {
                vari_speed = 1.0;
            }
            let mut totalgain: f64 = inputgain / vari_speed;
            if totalgain != 1.0 {
                input_sample_l *= totalgain;
                if totalgain < 1.0 {
                    temp *= totalgain;
                }
            }
            let mut bridgerectifier = f64::abs(input_sample_l);
            let mut overspill: f64 = 0.0;
            let mut target_width: i32 = widest_range;
            if bridgerectifier < 0.01 {
                self.pad_factor_l *= 0.9999;
            }
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
                target_width = 8;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if input_sample_l > 0.0 {
                input_sample_l = bridgerectifier;
                overspill = temp - bridgerectifier;
            }
            if input_sample_l < 0.0 {
                input_sample_l = -bridgerectifier;
                overspill = -temp - bridgerectifier;
            }
            self.d_l[(self.d_count + 5000) as usize] = {
                self.d_l[self.d_count as usize] = (overspill * sat_comp) as f32;
                self.d_l[self.d_count as usize]
            };
            self.pad_factor_l += f64::from(self.d_l[self.d_count as usize]);
            let mut randy: f64 = f64::from(self.noise.left) / noise::UINT_MAX;
            if f64::from(target_width) * randy > f64::from(self.last_width_l) {
                self.last_width_l = i32::wrapping_add(self.last_width_l, 1);
            } else {
                self.pad_factor_l -=
                    f64::from(self.d_l[(self.d_count + self.last_width_l) as usize]);
                if target_width < self.last_width_l {
                    self.last_width_l = i32::wrapping_sub(self.last_width_l, 1);
                    if self.last_width_l < 2 {
                        self.last_width_l = 2;
                    }
                    self.pad_factor_l -=
                        f64::from(self.d_l[(self.d_count + self.last_width_l) as usize]);
                }
            }
            if self.pad_factor_l < 0.0 {
                self.pad_factor_l = 0.0;
            }
            temp = input_sample_r;
            vari_speed = 1.0 + self.pad_factor_r / f64::from(self.last_width_r) * sat_comp;
            if vari_speed < 1.0 {
                vari_speed = 1.0;
            }
            totalgain = inputgain / vari_speed;
            if totalgain != 1.0 {
                input_sample_r *= totalgain;
                if totalgain < 1.0 {
                    temp *= totalgain;
                }
            }
            bridgerectifier = f64::abs(input_sample_r);
            overspill = 0.0;
            target_width = widest_range;
            if bridgerectifier < 0.01 {
                self.pad_factor_r *= 0.9999;
            }
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
                target_width = 8;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if input_sample_r > 0.0 {
                input_sample_r = bridgerectifier;
                overspill = temp - bridgerectifier;
            }
            if input_sample_r < 0.0 {
                input_sample_r = -bridgerectifier;
                overspill = -temp - bridgerectifier;
            }
            self.d_r[(self.d_count + 5000) as usize] = {
                self.d_r[self.d_count as usize] = (overspill * sat_comp) as f32;
                self.d_r[self.d_count as usize]
            };
            self.pad_factor_r += f64::from(self.d_r[self.d_count as usize]);
            randy = f64::from(self.noise.right) / noise::UINT_MAX;
            if f64::from(target_width) * randy > f64::from(self.last_width_r) {
                self.last_width_r = i32::wrapping_add(self.last_width_r, 1);
            } else {
                self.pad_factor_r -=
                    f64::from(self.d_r[(self.d_count + self.last_width_r) as usize]);
                if target_width < self.last_width_r {
                    self.last_width_r = i32::wrapping_sub(self.last_width_r, 1);
                    if self.last_width_r < 2 {
                        self.last_width_r = 2;
                    }
                    self.pad_factor_r -=
                        f64::from(self.d_r[(self.d_count + self.last_width_r) as usize]);
                }
            }
            if self.pad_factor_r < 0.0 {
                self.pad_factor_r = 0.0;
            }
            self.d_count -= 1;
            if output < 1.0 {
                input_sample_l *= output;
                input_sample_r *= output;
            }
            [input_sample_l, input_sample_r] =
                math::mix(dry, [input_sample_l, input_sample_r], wet);
            if precision.is_single() {
                let mut expon: i32;
                expon = noise::exponent(f64::from(input_sample_l as f32));
                noise::xorshift(&mut self.noise.left);
                input_sample_l += f64::from(self.noise.left as i32)
                    * 5.960464655174751e-36
                    * f64::powf(2.0, f64::from(expon + 62));
                expon = noise::exponent(f64::from(input_sample_r as f32));
                noise::xorshift(&mut self.noise.right);
                input_sample_r += f64::from(self.noise.right as i32)
                    * 5.960464655174751e-36
                    * f64::powf(2.0, f64::from(expon + 62));
            } else {
                noise::xorshift(&mut self.noise.left);
                noise::xorshift(&mut self.noise.right);
            }
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
