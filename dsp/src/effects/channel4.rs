//! Channel4 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&["Neve", "API", "SSL"]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Channel4",
    "rscha4",
    &[
        Parameter::new("Console Type", 0.0).menu(MODES),
        Parameter::new("Drive", 0.0)
            .curve(|x| (x * 100.0).trunc())
            .unit("%"),
    ],
);

#[derive(Debug)]
struct State {
    fp_n_shape_la: f64,
    fp_n_shape_lb: f64,
    fp_n_shape_ra: f64,
    fp_n_shape_rb: f64,
    fp_flip: bool,
    iir_sample_la: f64,
    iir_sample_ra: f64,
    iir_sample_lb: f64,
    iir_sample_rb: f64,
    last_sample_l: f64,
    last_sample_r: f64,
    iir_amount: f64,
    threshold: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            fp_n_shape_la: 0.0,
            fp_n_shape_lb: 0.0,
            fp_n_shape_ra: 0.0,
            fp_n_shape_rb: 0.0,
            fp_flip: true,
            iir_sample_la: 0.0,
            iir_sample_ra: 0.0,
            iir_sample_lb: 0.0,
            iir_sample_rb: 0.0,
            last_sample_l: 0.0,
            last_sample_r: 0.0,
            iir_amount: 0.005832,
            threshold: 0.33362176,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        if precision.is_single() {
            return self.render_single(sample_rate, params, left, right);
        }
        let control_console_type = params[0];
        let control_drive = params[1];
        match MODES.index(control_console_type) {
            0 => {
                self.iir_amount = 0.005832;
                self.threshold = 0.33362176;
            }
            1 => {
                self.iir_amount = 0.004096;
                self.threshold = 0.59969536;
            }
            2 => {
                self.iir_amount = 0.004913;
                self.threshold = 0.84934656;
            }
            _ => {}
        }
        let overallscale = crate::math::scale(sample_rate);
        let mut fp_temp: f64;
        let fp_old: f64 = 0.6180339887498949;
        let fp_new: f64 = 1.0 - fp_old;
        let localiir_amount: f64 = self.iir_amount / overallscale;
        let localthreshold: f64 = self.threshold / overallscale;
        let density = f64::powf(f64::from(control_drive), 2.0);
        let mut clamp: f64;
        let mut bridgerectifier: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            if self.fp_flip {
                self.iir_sample_la =
                    self.iir_sample_la * (1.0 - localiir_amount) + input_sample_l * localiir_amount;
                input_sample_l -= self.iir_sample_la;
                self.iir_sample_ra =
                    self.iir_sample_ra * (1.0 - localiir_amount) + input_sample_r * localiir_amount;
                input_sample_r -= self.iir_sample_ra;
            } else {
                self.iir_sample_lb =
                    self.iir_sample_lb * (1.0 - localiir_amount) + input_sample_l * localiir_amount;
                input_sample_l -= self.iir_sample_lb;
                self.iir_sample_rb =
                    self.iir_sample_rb * (1.0 - localiir_amount) + input_sample_r * localiir_amount;
                input_sample_r -= self.iir_sample_rb;
            }
            bridgerectifier = f64::abs(input_sample_l) * 1.57079633;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.0;
            } else {
                bridgerectifier = f64::sin(bridgerectifier);
            }
            if input_sample_l > 0.0 {
                input_sample_l = input_sample_l * (1.0 - density) + bridgerectifier * density;
            } else {
                input_sample_l = input_sample_l * (1.0 - density) - bridgerectifier * density;
            }
            bridgerectifier = f64::abs(input_sample_r) * 1.57079633;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.0;
            } else {
                bridgerectifier = f64::sin(bridgerectifier);
            }
            if input_sample_r > 0.0 {
                input_sample_r = input_sample_r * (1.0 - density) + bridgerectifier * density;
            } else {
                input_sample_r = input_sample_r * (1.0 - density) - bridgerectifier * density;
            }
            clamp = input_sample_l - self.last_sample_l;
            if clamp > localthreshold {
                input_sample_l = self.last_sample_l + localthreshold;
            }
            if -clamp > localthreshold {
                input_sample_l = self.last_sample_l - localthreshold;
            }
            self.last_sample_l = input_sample_l;
            clamp = input_sample_r - self.last_sample_r;
            if clamp > localthreshold {
                input_sample_r = self.last_sample_r + localthreshold;
            }
            if -clamp > localthreshold {
                input_sample_r = self.last_sample_r - localthreshold;
            }
            self.last_sample_r = input_sample_r;
            if self.fp_flip {
                fp_temp = input_sample_l;
                self.fp_n_shape_la =
                    self.fp_n_shape_la * fp_old + (input_sample_l - fp_temp) * fp_new;
                input_sample_l += self.fp_n_shape_la;
                fp_temp = input_sample_r;
                self.fp_n_shape_ra =
                    self.fp_n_shape_ra * fp_old + (input_sample_r - fp_temp) * fp_new;
                input_sample_r += self.fp_n_shape_ra;
            } else {
                fp_temp = input_sample_l;
                self.fp_n_shape_lb =
                    self.fp_n_shape_lb * fp_old + (input_sample_l - fp_temp) * fp_new;
                input_sample_l += self.fp_n_shape_lb;
                fp_temp = input_sample_r;
                self.fp_n_shape_rb =
                    self.fp_n_shape_rb * fp_old + (input_sample_r - fp_temp) * fp_new;
                input_sample_r += self.fp_n_shape_rb;
            }
            self.fp_flip = !self.fp_flip;
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
// This processor has distinct arithmetic in the original float path.
impl State {
    fn render_single(
        &mut self,
        sample_rate: f64,
        params: &[f32],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let control_console_type = params[0];
        let control_drive = params[1];
        match MODES.index(control_console_type) {
            0 => {
                self.iir_amount = 0.005832;
                self.threshold = 0.33362176;
            }
            1 => {
                self.iir_amount = 0.004096;
                self.threshold = 0.59969536;
            }
            2 => {
                self.iir_amount = 0.004913;
                self.threshold = 0.84934656;
            }
            _ => {}
        }
        let overallscale = crate::math::scale(sample_rate);
        let mut fp_temp: f32;
        let fp_old: f64 = 0.6180339887498949;
        let fp_new: f64 = 1.0 - fp_old;
        let localiir_amount: f64 = self.iir_amount / overallscale;
        let localthreshold: f64 = self.threshold / overallscale;
        let density = f64::powf(f64::from(control_drive), 2.0);
        let mut clamp: f64;
        let mut bridgerectifier: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            if self.fp_flip {
                self.iir_sample_la =
                    self.iir_sample_la * (1.0 - localiir_amount) + input_sample_l * localiir_amount;
                input_sample_l -= self.iir_sample_la;
                self.iir_sample_ra =
                    self.iir_sample_ra * (1.0 - localiir_amount) + input_sample_r * localiir_amount;
                input_sample_r -= self.iir_sample_ra;
            } else {
                self.iir_sample_lb =
                    self.iir_sample_lb * (1.0 - localiir_amount) + input_sample_l * localiir_amount;
                input_sample_l -= self.iir_sample_lb;
                self.iir_sample_rb =
                    self.iir_sample_rb * (1.0 - localiir_amount) + input_sample_r * localiir_amount;
                input_sample_r -= self.iir_sample_rb;
            }
            bridgerectifier = f64::abs(input_sample_l) * 1.57079633;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.0;
            } else {
                bridgerectifier = f64::sin(bridgerectifier);
            }
            if input_sample_l > 0.0 {
                input_sample_l = input_sample_l * (1.0 - density) + bridgerectifier * density;
            } else {
                input_sample_l = input_sample_l * (1.0 - density) - bridgerectifier * density;
            }
            bridgerectifier = f64::abs(input_sample_r) * 1.57079633;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.0;
            } else {
                bridgerectifier = f64::sin(bridgerectifier);
            }
            if input_sample_r > 0.0 {
                input_sample_r = input_sample_r * (1.0 - density) + bridgerectifier * density;
            } else {
                input_sample_r = input_sample_r * (1.0 - density) - bridgerectifier * density;
            }
            clamp = input_sample_l - self.last_sample_l;
            if clamp > localthreshold {
                input_sample_l = self.last_sample_l + localthreshold;
            }
            if -clamp > localthreshold {
                input_sample_l = self.last_sample_l - localthreshold;
            }
            self.last_sample_l = input_sample_l;
            clamp = input_sample_r - self.last_sample_r;
            if clamp > localthreshold {
                input_sample_r = self.last_sample_r + localthreshold;
            }
            if -clamp > localthreshold {
                input_sample_r = self.last_sample_r - localthreshold;
            }
            self.last_sample_r = input_sample_r;
            if self.fp_flip {
                fp_temp = input_sample_l as f32;
                self.fp_n_shape_la =
                    self.fp_n_shape_la * fp_old + (input_sample_l - f64::from(fp_temp)) * fp_new;
                input_sample_l += self.fp_n_shape_la;
                fp_temp = input_sample_r as f32;
                self.fp_n_shape_ra =
                    self.fp_n_shape_ra * fp_old + (input_sample_r - f64::from(fp_temp)) * fp_new;
                input_sample_r += self.fp_n_shape_ra;
            } else {
                fp_temp = input_sample_l as f32;
                self.fp_n_shape_lb =
                    self.fp_n_shape_lb * fp_old + (input_sample_l - f64::from(fp_temp)) * fp_new;
                input_sample_l += self.fp_n_shape_lb;
                fp_temp = input_sample_r as f32;
                self.fp_n_shape_rb =
                    self.fp_n_shape_rb * fp_old + (input_sample_r - f64::from(fp_temp)) * fp_new;
                input_sample_r += self.fp_n_shape_rb;
            }
            self.fp_flip = !self.fp_flip;
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
