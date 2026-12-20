//! TexturizeMS · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise, texture};

type Clocked = airwindows_dsp::resample::Calibrated<State, 6>;
airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<Clocked, 6, 0b100100>, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    mid: texture::Channel,
    side: texture::Channel,
}

impl airwindows_dsp::resample::Direct<6> for State {
    fn direct(input: [f64; 2], p: &[f32; 6]) -> [f64; 2] {
        let m = (input[0] + input[1]) * (1. - f64::from(p[2]).powf(5.));
        let s = (input[0] - input[1]) * (1. - f64::from(p[5]).powf(5.));
        [(m + s) * 0.5, (m - s) * 0.5]
    }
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
