//! Texturize · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise, texture};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 3, 0b100>, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    left: texture::Channel,
    right: texture::Channel,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = texture::Settings::new(*params, rate);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = [
                self.left.process(*l, input[0], self.noise.left, &settings),
                self.right
                    .process(*r, input[1], self.noise.right, &settings),
            ];
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_silent_channel_releases_even_while_the_other_stays_active() {
        for precision in [Precision::Double, Precision::Single] {
            let mut state = State::default();
            let signal = std::array::from_fn::<_, 256, _>(|i| (i as f64 * 0.024).sin() * 0.5);
            let mut left = signal;
            let mut right = signal;
            for block in 0..18 {
                left = if block < 2 { signal } else { [0.0; 256] };
                right = signal;
                state.render(precision, 44_100.0, &[0.5; 3], &mut left, &mut right);
            }
            assert!(right.iter().any(|x| x.abs() > 0.4));
            let tail = left.into_iter().map(f64::abs).fold(0.0, f64::max);
            assert!(tail < 1e-7, "{precision:?} tail {tail}");
        }
    }
}
