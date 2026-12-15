//! Focus · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::{Descriptor, Kernel, Menu, Parameter, Precision, math, noise};

const MODES: Menu = Menu::new(&["Density", "Drive", "Spiral", "Mojo", "Dyno"]);

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Focus",
    "rsfocs",
    &[
        Parameter::new("Boost", 0.0).linear(0.0, 12.0).unit("dB"),
        Parameter::new("Focus", 0.5),
        Parameter::new("Mode", 0.5).menu(MODES),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    figure_l: [f64; 9],
    figure_r: [f64; 9],
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[
            control_boost,
            control_focus,
            control_mode,
            control_output,
            control_dry_wet,
        ] = params;
        let boost = f64::powf(10.0, f64::from(control_boost) * 12.0 / 20.0);
        self.figure_l[0] = {
            self.figure_r[0] = 3515.775 / sample_rate;
            self.figure_r[0]
        };
        self.figure_l[1] = {
            self.figure_r[1] =
                f64::powf(f64::powf(f64::from(control_focus), 3.0) * 2.0, 2.0) + 0.0001;
            self.figure_r[1]
        };
        let mode = MODES.index(control_mode);
        let output = f64::from(control_output);
        let wet = f64::from(control_dry_wet);
        let k = f64::tan(std::f64::consts::PI * self.figure_r[0]);
        let norm: f64 = 1.0 / (1.0 + k / self.figure_r[1] + k * k);
        self.figure_l[2] = {
            self.figure_r[2] = k / self.figure_r[1] * norm;
            self.figure_r[2]
        };
        self.figure_l[4] = {
            self.figure_r[4] = -self.figure_r[2];
            self.figure_r[4]
        };
        self.figure_l[5] = {
            self.figure_r[5] = 2.0 * (k * k - 1.0) * norm;
            self.figure_r[5]
        };
        self.figure_l[6] = {
            self.figure_r[6] = (1.0 - k / self.figure_r[1] + k * k) * norm;
            self.figure_r[6]
        };
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l = f64::sin(input_sample_l);
            input_sample_r = f64::sin(input_sample_r);
            let mut temp_sample: f64 = input_sample_l * self.figure_l[2] + self.figure_l[7];
            self.figure_l[7] = -(temp_sample * self.figure_l[5]) + self.figure_l[8];
            self.figure_l[8] = input_sample_l * self.figure_l[4] - temp_sample * self.figure_l[6];
            input_sample_l = temp_sample;
            temp_sample = input_sample_r * self.figure_r[2] + self.figure_r[7];
            self.figure_r[7] = -(temp_sample * self.figure_r[5]) + self.figure_r[8];
            self.figure_r[8] = input_sample_r * self.figure_r[4] - temp_sample * self.figure_r[6];
            input_sample_r = temp_sample;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_l = f64::asin(input_sample_l);
            input_sample_r = f64::asin(input_sample_r);
            let ground_sample_l: f64 = dry_sample_l - input_sample_l;
            let ground_sample_r: f64 = dry_sample_r - input_sample_r;
            input_sample_l *= boost;
            input_sample_r *= boost;
            match mode {
                0 => {
                    input_sample_l = input_sample_l.clamp(-1.570796326794897, 1.570796326794897);
                    input_sample_r = input_sample_r.clamp(-1.570796326794897, 1.570796326794897);
                    input_sample_l = f64::sin(input_sample_l);
                    input_sample_r = f64::sin(input_sample_r);
                }
                1 => {
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    input_sample_l -= input_sample_l
                        * (f64::abs(input_sample_l) * 0.6)
                        * (f64::abs(input_sample_l) * 0.6);
                    input_sample_r -= input_sample_r
                        * (f64::abs(input_sample_r) * 0.6)
                        * (f64::abs(input_sample_r) * 0.6);
                    input_sample_l *= 1.6;
                    input_sample_r *= 1.6;
                }
                2 => {
                    input_sample_l = input_sample_l.clamp(-1.2533141373155, 1.2533141373155);
                    input_sample_r = input_sample_r.clamp(-1.2533141373155, 1.2533141373155);
                    input_sample_l = f64::sin(input_sample_l * f64::abs(input_sample_l))
                        / (if f64::abs(input_sample_l) == 0.0 {
                            1.0
                        } else {
                            f64::abs(input_sample_l)
                        });
                    input_sample_r = f64::sin(input_sample_r * f64::abs(input_sample_r))
                        / (if f64::abs(input_sample_r) == 0.0 {
                            1.0
                        } else {
                            f64::abs(input_sample_r)
                        });
                }
                3 => {
                    let mut mojo = f64::powf(f64::abs(input_sample_l), 0.25);
                    if mojo > 0.0 {
                        input_sample_l =
                            f64::sin(input_sample_l * mojo * std::f64::consts::PI * 0.5) / mojo
                                * 0.987654321;
                    }
                    mojo = f64::powf(f64::abs(input_sample_r), 0.25);
                    if mojo > 0.0 {
                        input_sample_r =
                            f64::sin(input_sample_r * mojo * std::f64::consts::PI * 0.5) / mojo
                                * 0.987654321;
                    }
                }
                4 => {
                    let mut dyno = f64::powf(f64::abs(input_sample_l), 4.0);
                    if dyno > 0.0 {
                        input_sample_l = f64::sin(input_sample_l * dyno) / dyno * 1.1654321;
                    }
                    dyno = f64::powf(f64::abs(input_sample_r), 4.0);
                    if dyno > 0.0 {
                        input_sample_r = f64::sin(input_sample_r * dyno) / dyno * 1.1654321;
                    }
                }
                _ => {}
            }
            if output != 1.0 {
                input_sample_l *= output;
                input_sample_r *= output;
            }
            input_sample_l += ground_sample_l;
            input_sample_r += ground_sample_r;
            let mixed = math::mix(
                [dry_sample_l, dry_sample_r],
                [input_sample_l, input_sample_r],
                wet,
            );
            [*left_sample, *right_sample] = self.noise.output(mixed, precision);
        }
    }
}
