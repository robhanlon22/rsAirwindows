//! Channel7 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&["Neve", "API", "SSL"]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Channel7",
    "rscha7",
    &[
        Parameter::new("Console Type", 0.0).menu(MODES),
        Parameter::new("Drive", 0.0)
            .curve(|x| (x * 200.0).trunc())
            .unit("%"),
        Parameter::new("Output", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    iir_sample_la: f64,
    iir_sample_ra: f64,
    iir_sample_lb: f64,
    iir_sample_rb: f64,
    last_sample_l: f64,
    last_sample_r: f64,
    iir_amount: f64,
    threshold: f64,
    flip: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            iir_sample_la: 0.0,
            iir_sample_ra: 0.0,
            iir_sample_lb: 0.0,
            iir_sample_rb: 0.0,
            last_sample_l: 0.0,
            last_sample_r: 0.0,
            iir_amount: 0.005832,
            threshold: 0.33362176,
            flip: false,
        }
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_console_type, control_drive, control_output] = params;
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
        let localiir_amount: f64 = self.iir_amount / overallscale;
        let localthreshold: f64 = self.threshold;
        let mut density = f64::from(control_drive) * 2.0;
        let mut phattity: f64 = density - 1.0;
        if density > 1.0 {
            density = 1.0;
        }
        if phattity < 0.0 {
            phattity = 0.0;
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if self.flip {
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
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            let phat_sample_l = f64::sin(input_sample_l * 1.57079633);
            input_sample_l *= 1.2533141373155;
            let dist_sample_l: f64 = f64::sin(input_sample_l * f64::abs(input_sample_l))
                / (if f64::abs(input_sample_l) == 0.0 {
                    1.0
                } else {
                    f64::abs(input_sample_l)
                });
            input_sample_l = dist_sample_l;
            if density < 1.0 {
                input_sample_l = dry_sample_l * (1.0 - density) + dist_sample_l * density;
            }
            if phattity > 0.0 {
                input_sample_l = input_sample_l * (1.0 - phattity) + phat_sample_l * phattity;
            }
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            let phat_sample_r = f64::sin(input_sample_r * 1.57079633);
            input_sample_r *= 1.2533141373155;
            let dist_sample_r: f64 = f64::sin(input_sample_r * f64::abs(input_sample_r))
                / (if f64::abs(input_sample_r) == 0.0 {
                    1.0
                } else {
                    f64::abs(input_sample_r)
                });
            input_sample_r = dist_sample_r;
            if density < 1.0 {
                input_sample_r = dry_sample_r * (1.0 - density) + dist_sample_r * density;
            }
            if phattity > 0.0 {
                input_sample_r = input_sample_r * (1.0 - phattity) + phat_sample_r * phattity;
            }
            let mut clamp: f64 = input_sample_l - self.last_sample_l;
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
            self.flip = !self.flip;
            if f64::from(control_output) < 1.0 {
                input_sample_l *= f64::from(control_output);
                input_sample_r *= f64::from(control_output);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
