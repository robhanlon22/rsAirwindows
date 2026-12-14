//! Three-sample rounding for RawGlitters and RawTimbers.
use crate::{
    noise::{Stereo, RESOLUTIONS},
    Kernel,
};

#[derive(Default)]
pub(crate) struct Quantizer<const GLITTERS: bool> {
    // Keep the two preceding inputs unscaled across automation boundaries.
    // Empty taps start at zero without the rounding offset.
    previous: Option<[f64; 2]>,
    older: Option<[f64; 2]>,
    noise: Stereo,
}

impl<const GLITTERS: bool> Kernel<2> for Quantizer<GLITTERS> {
    fn render(
        &mut self,
        _precision: crate::Precision,
        _rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let high_res = RESOLUTIONS.index(params[0]) == 1;
        let base = if high_res { 8_388_608.0 } else { 32_768.0 };
        // Both paths use the original single-precision control coefficient.
        let scale = (base * (1.0 - f64::from(params[1])).powf(6.0)) as f32;
        let scale = f64::from(scale.max(0.0001));
        let out_scale = scale.max(8.0);
        let scaled = |frame: [f64; 2]| frame.map(|x| x * scale + 0.381966011250105);
        let mut previous = self.previous.map_or([0.0; 2], scaled);
        let mut older = self.older.map_or([0.0; 2], scaled);

        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let current = scaled(input);
            let quantize = |i: usize| {
                let middle = previous[i] + previous[i];
                let neighbors = current[i] + older[i];
                let down = if GLITTERS {
                    middle <= neighbors
                } else {
                    middle >= neighbors
                };
                let sample = if down { previous[i] } else { previous[i] + 1.0 };
                sample.floor() / out_scale
            };
            [*l, *r] = self
                .noise
                .output([quantize(0), quantize(1)], crate::Precision::Double);
            self.older = self.previous.replace(input);
            older = previous;
            previous = current;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automation_requantizes_both_taps_without_a_spike() {
        check_transitions::<true>();
        check_transitions::<false>();
    }

    fn check_transitions<const GLITTERS: bool>() {
        let settings = [[1.0, 0.0], [0.0, 0.0], [0.0, 0.37], [0.0, 1.0]];
        for from in settings {
            for to in settings {
                let mut left = [0.25, 1.0, 0.5, -0.3];
                let mut right = [-0.125, -1.0, -0.25, 0.6];
                let (mut expected_l, mut expected_r) = (left, right);
                Quantizer::<GLITTERS>::default().render(
                    crate::Precision::Double,
                    44100.0,
                    &to,
                    &mut expected_l,
                    &mut expected_r,
                );

                let mut state = Quantizer::<GLITTERS>::default();
                state.render(
                    crate::Precision::Double,
                    44100.0,
                    &from,
                    &mut left[..2],
                    &mut right[..2],
                );
                state.render(
                    crate::Precision::Double,
                    44100.0,
                    &to,
                    &mut left[2..],
                    &mut right[2..],
                );
                assert_eq!(left[2..], expected_l[2..]);
                assert_eq!(right[2..], expected_r[2..]);
                assert!(left.into_iter().chain(right).all(|s| s.abs() <= 1.125));
            }
        }
    }
}
