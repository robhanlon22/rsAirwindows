//! Distortion · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&["Density", "Drive", "Spiral", "Mojo", "Dyno"]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Distortion",
    "rsdstr",
    &[
        Parameter::new("Input", 0.5)
            .curve(|x| (x - 0.5) * 24.0)
            .unit("dB"),
        Parameter::new("Mode", 0.5).menu(MODES),
        Parameter::new("Output", 0.5)
            .curve(|x| (x - 0.5) * 24.0)
            .unit("dB"),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    previous_in_l: [f64; 9],
    previous_out_l: [f64; 9],
    previous_in_r: [f64; 9],
    previous_out_r: [f64; 9],
    noise: crate::noise::Stereo,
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
        let &[control_input, control_mode, control_output, control_dry_wet] = params;
        let mut stages: i32 = f64::floor(sample_rate / 25000.0) as i32;
        if stages > 8 {
            stages = 8;
        }
        let input = f64::powf(10.0, (f64::from(control_input) - 0.5) * 24.0 / 20.0);
        let mode = MODES.index(control_mode);
        let output = f64::powf(10.0, (f64::from(control_output) - 0.5) * 24.0 / 20.0);
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l *= input;
            input_sample_r *= input;
            {
                let mut x: i32 = 0;
                while x < stages {
                    let mut temp: f64 = (input_sample_l + self.previous_in_l[x as usize]) * 0.5;
                    self.previous_in_l[x as usize] = input_sample_l;
                    input_sample_l = temp;
                    temp = (input_sample_r + self.previous_in_r[x as usize]) * 0.5;
                    self.previous_in_r[x as usize] = input_sample_r;
                    input_sample_r = temp;
                    x += 1;
                }
            }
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
                    input_sample_l *= 1.5;
                    input_sample_r *= 1.5;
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
            {
                let mut x: i32 = 1;
                while x < stages / 2 {
                    let mut temp: f64 = (input_sample_l + self.previous_out_l[x as usize]) * 0.5;
                    self.previous_out_l[x as usize] = input_sample_l;
                    input_sample_l = temp;
                    temp = (input_sample_r + self.previous_out_r[x as usize]) * 0.5;
                    self.previous_out_r[x as usize] = input_sample_r;
                    input_sample_r = temp;
                    x += 1;
                }
            }
            if output != 1.0 {
                input_sample_l *= output;
                input_sample_r *= output;
            }
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
