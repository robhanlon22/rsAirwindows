//! Tremolo · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Tremolo",
    "rstrem",
    &[Parameter::new("Speed", 0.5), Parameter::new("Depth", 1.0)],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    sweep: f64,
    speed_chase: f64,
    depth_chase: f64,
    speed_amount: f64,
    depth_amount: f64,
    last_speed: f64,
    last_depth: f64,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            noise: crate::noise::Stereo::default(),
            sweep: 0.0,
            speed_chase: 0.0,
            depth_chase: 0.0,
            speed_amount: 1.0,
            depth_amount: 0.0,
            last_speed: 1000.0,
            last_depth: 1000.0,
        };
        state.sweep = std::f64::consts::PI / 2.0;
        state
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
        let &[control_speed, control_depth] = params;
        let overallscale = crate::math::scale(sample_rate);
        self.speed_chase = f64::powf(f64::from(control_speed), 4.0);
        self.depth_chase = f64::from(control_depth);
        let speed_speed: f64 = 300.0 / (f64::abs(self.last_speed - self.speed_chase) + 1.0);
        let depth_speed: f64 = 300.0 / (f64::abs(self.last_depth - self.depth_chase) + 1.0);
        self.last_speed = self.speed_chase;
        self.last_depth = self.depth_chase;
        let mut speed: f64;
        let mut depth: f64;
        let mut skew: f64;
        let mut density: f64;
        let tupi: f64 = std::f64::consts::PI;
        let mut control: f64;
        let mut tempcontrol: f64;
        let mut thickness: f64;
        let mut out: f64;
        let mut bridgerectifier: f64;
        let mut offset: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            self.speed_amount =
                (self.speed_amount * speed_speed + self.speed_chase) / (speed_speed + 1.0);
            self.depth_amount =
                (self.depth_amount * depth_speed + self.depth_chase) / (depth_speed + 1.0);
            speed = 0.0001 + self.speed_amount / 1000.0;
            speed /= overallscale;
            depth = 1.0 - f64::powf(1.0 - self.depth_amount, 5.0);
            skew = 1.0 + f64::powf(self.depth_amount, 9.0);
            density = (1.0 - self.depth_amount) * 2.0 - 1.0;
            offset = f64::sin(self.sweep);
            self.sweep += speed;
            if self.sweep > tupi {
                self.sweep -= tupi;
            }
            control = f64::abs(offset);
            if density > 0.0 {
                tempcontrol = f64::sin(control);
                control = control * (1.0 - density) + tempcontrol * density;
            } else {
                tempcontrol = 1.0 - f64::cos(control);
                control = control * (1.0 + density) + tempcontrol * -density;
            }
            thickness = (control * 2.0 - 1.0) * skew;
            out = f64::abs(thickness);
            bridgerectifier = f64::abs(input_sample_l);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            if thickness > 0.0 {
                bridgerectifier = f64::sin(bridgerectifier);
            } else {
                bridgerectifier = 1.0 - f64::cos(bridgerectifier);
            }
            if input_sample_l > 0.0 {
                input_sample_l = input_sample_l * (1.0 - out) + bridgerectifier * out;
            } else {
                input_sample_l = input_sample_l * (1.0 - out) - bridgerectifier * out;
            }
            input_sample_l *= 1.0 - control;
            input_sample_l *= 2.0;
            input_sample_l = dry_sample_l * (1.0 - depth) + input_sample_l * depth;
            bridgerectifier = f64::abs(input_sample_r);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            if thickness > 0.0 {
                bridgerectifier = f64::sin(bridgerectifier);
            } else {
                bridgerectifier = 1.0 - f64::cos(bridgerectifier);
            }
            if input_sample_r > 0.0 {
                input_sample_r = input_sample_r * (1.0 - out) + bridgerectifier * out;
            } else {
                input_sample_r = input_sample_r * (1.0 - out) - bridgerectifier * out;
            }
            input_sample_r *= 1.0 - control;
            input_sample_r *= 2.0;
            input_sample_r = dry_sample_r * (1.0 - depth) + input_sample_r * depth;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
