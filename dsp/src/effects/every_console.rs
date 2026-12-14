//! EveryConsole · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const CONSOLE_TYPES: Menu = Menu::new(&[
    "Retro Ch",
    "Retro Bs",
    "Sin() Ch",
    "aSin() Bs",
    "C6 Ch",
    "C6 Bs",
    "C7 Ch",
    "C7 Bs",
    "BShift Ch",
    "BShift Bs",
    "CZero Ch",
    "CZero Bs",
]);

const IN_TRIM: Parameter = Parameter::new("InTrim", 0.5).linear(0.0, 2.0);
const OUT_TRIM: Parameter = Parameter::new("OutTrim", 0.5).linear(0.0, 2.0);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "EveryConsole",
    "rsevcs",
    &[
        Parameter::new("ConType", 0.0).menu(CONSOLE_TYPES),
        IN_TRIM,
        OUT_TRIM,
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_con_type, control_in_trim, control_out_trim] = params;
        let mut half: f64;
        let mut falf: f64;
        let console = CONSOLE_TYPES.index(control_con_type);
        let in_trim = IN_TRIM.plain(f64::from(control_in_trim));
        let out_trim = OUT_TRIM.plain(f64::from(control_out_trim));
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if in_trim != 1.0 {
                input_sample_l *= in_trim;
                input_sample_r *= in_trim;
            }
            match console {
                0 => {
                    half = input_sample_l * 0.83;
                    falf = f64::abs(half);
                    half *= falf;
                    half *= falf;
                    input_sample_l -= half;
                    half = input_sample_r * 0.83;
                    falf = f64::abs(half);
                    half *= falf;
                    half *= falf;
                    input_sample_r -= half;
                }
                1 => {
                    half = input_sample_l * 0.885;
                    falf = f64::abs(half);
                    half *= falf;
                    half *= falf;
                    input_sample_l += half;
                    half = input_sample_r * 0.885;
                    falf = f64::abs(half);
                    half *= falf;
                    half *= falf;
                    input_sample_r += half;
                }
                2 => {
                    input_sample_l = input_sample_l
                        .clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
                    input_sample_l = f64::sin(input_sample_l);
                    input_sample_r = input_sample_r
                        .clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
                    input_sample_r = f64::sin(input_sample_r);
                }
                3 => {
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_l = f64::asin(input_sample_l);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    input_sample_r = f64::asin(input_sample_r);
                }
                4 => {
                    if input_sample_l > 1.0 {
                        input_sample_l = 1.0;
                    } else if input_sample_l > 0.0 {
                        input_sample_l = 1.0 - f64::powf(1.0 - input_sample_l, 2.0);
                    }
                    if input_sample_l < -1.0 {
                        input_sample_l = -1.0;
                    } else if input_sample_l < 0.0 {
                        input_sample_l = -1.0 + f64::powf(1.0 + input_sample_l, 2.0);
                    }
                    if input_sample_r > 1.0 {
                        input_sample_r = 1.0;
                    } else if input_sample_r > 0.0 {
                        input_sample_r = 1.0 - f64::powf(1.0 - input_sample_r, 2.0);
                    }
                    if input_sample_r < -1.0 {
                        input_sample_r = -1.0;
                    } else if input_sample_r < 0.0 {
                        input_sample_r = -1.0 + f64::powf(1.0 + input_sample_r, 2.0);
                    }
                }
                5 => {
                    if input_sample_l > 1.0 {
                        input_sample_l = 1.0;
                    } else if input_sample_l > 0.0 {
                        input_sample_l = 1.0 - f64::powf(1.0 - input_sample_l, 0.5);
                    }
                    if input_sample_l < -1.0 {
                        input_sample_l = -1.0;
                    } else if input_sample_l < 0.0 {
                        input_sample_l = -1.0 + f64::powf(1.0 + input_sample_l, 0.5);
                    }
                    if input_sample_r > 1.0 {
                        input_sample_r = 1.0;
                    } else if input_sample_r > 0.0 {
                        input_sample_r = 1.0 - f64::powf(1.0 - input_sample_r, 0.5);
                    }
                    if input_sample_r < -1.0 {
                        input_sample_r = -1.0;
                    } else if input_sample_r < 0.0 {
                        input_sample_r = -1.0 + f64::powf(1.0 + input_sample_r, 0.5);
                    }
                }
                6 => {
                    input_sample_l = input_sample_l.clamp(-1.097, 1.097);
                    input_sample_l = f64::sin(input_sample_l * f64::abs(input_sample_l))
                        / (if f64::abs(input_sample_l) == 0.0 {
                            1.0
                        } else {
                            f64::abs(input_sample_l)
                        })
                        * 0.8
                        + f64::sin(input_sample_l) * 0.2;
                    input_sample_r = input_sample_r.clamp(-1.097, 1.097);
                    input_sample_r = f64::sin(input_sample_r * f64::abs(input_sample_r))
                        / (if f64::abs(input_sample_r) == 0.0 {
                            1.0
                        } else {
                            f64::abs(input_sample_r)
                        })
                        * 0.8
                        + f64::sin(input_sample_r) * 0.2;
                }
                7 => {
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_l = f64::asin(input_sample_l * f64::abs(input_sample_l))
                        / (if f64::abs(input_sample_l) == 0.0 {
                            1.0
                        } else {
                            f64::abs(input_sample_l)
                        })
                        * 0.6180339887498949
                        + f64::asin(input_sample_l) * 0.381966011250105;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    input_sample_r = f64::asin(input_sample_r * f64::abs(input_sample_r))
                        / (if f64::abs(input_sample_r) == 0.0 {
                            1.0
                        } else {
                            f64::abs(input_sample_r)
                        })
                        * 0.6180339887498949
                        + f64::asin(input_sample_r) * 0.381966011250105;
                }
                8 => {
                    input_sample_l += f64::powf(input_sample_l, 5.0) / 128.0
                        + f64::powf(input_sample_l, 9.0) / 262144.0
                        - (f64::powf(input_sample_l, 3.0) / 8.0
                            + f64::powf(input_sample_l, 7.0) / 4096.0);
                    input_sample_r += f64::powf(input_sample_r, 5.0) / 128.0
                        + f64::powf(input_sample_r, 9.0) / 262144.0
                        - (f64::powf(input_sample_r, 3.0) / 8.0
                            + f64::powf(input_sample_r, 7.0) / 4096.0);
                }
                9 => {
                    input_sample_l += f64::powf(input_sample_l, 3.0) / 4.0
                        + f64::powf(input_sample_l, 5.0) / 8.0
                        + f64::powf(input_sample_l, 7.0) / 16.0
                        + f64::powf(input_sample_l, 9.0) / 32.0;
                    input_sample_r += f64::powf(input_sample_r, 3.0) / 4.0
                        + f64::powf(input_sample_r, 5.0) / 8.0
                        + f64::powf(input_sample_r, 7.0) / 16.0
                        + f64::powf(input_sample_r, 9.0) / 32.0;
                }
                10 => {
                    input_sample_l = input_sample_l.clamp(-1.4137166941154, 1.4137166941154);
                    if input_sample_l > 0.0 {
                        input_sample_l = input_sample_l / 2.0 * (2.8274333882308 - input_sample_l);
                    } else {
                        input_sample_l =
                            -(input_sample_l / -2.0) * (2.8274333882308 + input_sample_l);
                    }
                    input_sample_r = input_sample_r.clamp(-1.4137166941154, 1.4137166941154);
                    if input_sample_r > 0.0 {
                        input_sample_r = input_sample_r / 2.0 * (2.8274333882308 - input_sample_r);
                    } else {
                        input_sample_r =
                            -(input_sample_r / -2.0) * (2.8274333882308 + input_sample_r);
                    }
                }
                11 => {
                    input_sample_l = input_sample_l.clamp(-2.8, 2.8);
                    if input_sample_l > 0.0 {
                        input_sample_l = input_sample_l * 2.0 / (3.0 - input_sample_l);
                    } else {
                        input_sample_l = -(input_sample_l * -2.0) / (3.0 + input_sample_l);
                    }
                    input_sample_r = input_sample_r.clamp(-2.8, 2.8);
                    if input_sample_r > 0.0 {
                        input_sample_r = input_sample_r * 2.0 / (3.0 - input_sample_r);
                    } else {
                        input_sample_r = -(input_sample_r * -2.0) / (3.0 + input_sample_r);
                    }
                }
                _ => {}
            }
            if out_trim != 1.0 {
                input_sample_l *= out_trim;
                input_sample_r *= out_trim;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_console_menu_entry_selects_its_own_transfer_curve() {
        for precision in [crate::Precision::Double, crate::Precision::Single] {
            let mut results = Vec::new();
            for choice in 0..12 {
                let normalized = choice as f64 / 11.0;
                assert_eq!(DESCRIPTOR.menu_index(0, normalized), Some(choice));
                let mut left = [0.42, 0.81];
                let mut right = [-0.42, -0.81];
                State::default().render(
                    precision,
                    48_000.0,
                    &[normalized as f32, 0.5, 0.5],
                    &mut left,
                    &mut right,
                );
                assert!(!results.contains(&left), "duplicate console {choice}");
                for i in 0..2 {
                    assert!((left[i] + right[i]).abs() < 1e-6);
                }
                results.push(left);
            }
            assert!((results[2][0] - 0.42_f64.sin()).abs() < 1e-6);
            assert!((results[3][0] - 0.42_f64.asin()).abs() < 1e-6);
        }
    }
}
