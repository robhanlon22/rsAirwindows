//! EveryConsole · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::console::curve;
use airwindows_dsp::{Descriptor, Kernel, Menu, Parameter, Precision, noise};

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

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "EveryConsole",
    "rsevcs",
    &[
        Parameter::new("ConType", 0.0).menu(CONSOLE_TYPES),
        IN_TRIM,
        OUT_TRIM,
    ],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
}

fn power_curve(x: f64, power: f64) -> f64 {
    if x == 0.0 {
        return x;
    }
    let limited = x.clamp(-1.0, 1.0);
    if limited > 0.0 {
        1.0 - (1.0 - limited).powf(power)
    } else {
        -1.0 + (1.0 + limited).powf(power)
    }
}

// Keep this table in menu order. C6 deliberately uses the original
// power form, whose near-zero rounding differs from Console6Buss.
const CURVES: [fn(f64) -> f64; CONSOLE_TYPES.labels.len()] = [
    |x| x - curve::cubic(x * 0.83),
    |x| x + curve::cubic(x * 0.885),
    |x| {
        x.clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2)
            .sin()
    },
    curve::arcsine,
    |x| power_curve(x, 2.0),
    |x| power_curve(x, 0.5),
    curve::seven_channel,
    curve::seven_buss,
    curve::bit_shift_channel,
    curve::bit_shift_buss,
    curve::zero_channel,
    curve::zero_buss,
];

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[model, pre, post] = params;
        let transfer = CURVES[CONSOLE_TYPES.index(model)];
        let pre = IN_TRIM.plain(f64::from(pre));
        let post = OUT_TRIM.plain(f64::from(post));
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = input.map(|x| transfer(x * pre) * post);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_console_menu_entry_selects_its_own_transfer_curve() {
        for precision in [
            airwindows_dsp::Precision::Double,
            airwindows_dsp::Precision::Single,
        ] {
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
