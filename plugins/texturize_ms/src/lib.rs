//! TexturizeMS · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::texture;
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "TexturizeMS",
    "rstexu",
    &[
        Parameter::new("BrightM", 0.5),
        Parameter::new("PunchyM", 0.5),
        Parameter::new("DryWetM", 0.5),
        Parameter::new("BrightS", 0.5),
        Parameter::new("PunchyS", 0.5),
        Parameter::new("DryWetS", 0.5),
    ],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    mid: texture::Channel,
    side: texture::Channel,
}

impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[a, b, c, d, e, f] = params;
        let mid = texture::Settings::new([a, b, c], rate);
        let side = texture::Settings::new([d, e, f], rate);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let center = self
                .mid
                .process(*l + *r, input[0] + input[1], self.noise.left, &mid);
            let width = self
                .side
                .process(*l - *r, input[0] - input[1], self.noise.right, &side);
            let output = [(center + width) / 2.0, (center - width) / 2.0];
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cancelled_mid_or_side_releases_without_muting_the_other() {
        for precision in [Precision::Double, Precision::Single] {
            for polarity in [1.0, -1.0] {
                let mut state = State::default();
                let signal = std::array::from_fn::<_, 256, _>(|i| (i as f64 * 0.024).sin() * 0.5);
                let mut left = signal;
                let mut right = signal;
                for block in 0..18 {
                    left = signal;
                    let balance = if block < 2 { -0.75 } else { polarity };
                    right = left.map(|x| balance * x);
                    state.render(precision, 44_100.0, &[1.0; 6], &mut left, &mut right);
                }
                assert!(left.iter().any(|x| x.abs() > 1e-3));
                let residual = left
                    .into_iter()
                    .zip(right)
                    .map(|(l, r)| (l - polarity * r).abs())
                    .fold(0.0, f64::max);
                assert!(
                    residual < 1e-6,
                    "{precision:?} balance {polarity}, residual {residual}"
                );
            }
        }
    }
}
