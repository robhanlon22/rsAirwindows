//! Three-sample rounding for RawGlitters and RawTimbers.
use crate::{
    Kernel, noise,
    quantize::{Scale, upper_step},
};

#[derive(Debug, Default)]
pub struct Quantizer<R> {
    // Keep the two preceding inputs unscaled across automation boundaries.
    previous: [f64; 2],
    older: [f64; 2],
    rounding: R,
}

pub trait Rounding: Default + Send {
    fn round_down(&self, middle: f64, neighbors: f64) -> bool;
}

#[derive(Debug, Default)]
pub struct Glitters;
impl Rounding for Glitters {
    fn round_down(&self, middle: f64, neighbors: f64) -> bool {
        middle <= neighbors
    }
}

#[derive(Debug, Default)]
pub struct Timbers;
impl Rounding for Timbers {
    fn round_down(&self, middle: f64, neighbors: f64) -> bool {
        middle >= neighbors
    }
}

impl<R: Rounding> Kernel<2> for Quantizer<R> {
    fn render(
        &mut self,
        _precision: crate::Precision,
        _rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = Scale::new(params[0], params[1]);
        let scaled = |frame: [f64; 2]| frame.map(|x| x * scale.input + 0.381966011250105);
        let mut previous = scaled(self.previous);
        let mut older = scaled(self.older);

        for (l, r) in left.iter_mut().zip(right) {
            let input = [*l, *r].map(noise::flush_tiny);
            let current = scaled(input);
            let quantize = |i: usize| {
                // The delayed tap owns the output. Before it arrives, or
                // when it was silent, there is no slope to round up.
                if scale.should_quantize_as_zero(self.previous[i]) {
                    return 0.;
                }
                let middle = previous[i] + previous[i];
                let neighbors = current[i] + older[i];
                let down = self.rounding.round_down(middle, neighbors);
                let rounded = if down {
                    previous[i].floor()
                } else {
                    upper_step(previous[i])
                };
                rounded / scale.output
            };
            [*l, *r] = [quantize(0), quantize(1)];
            self.older = std::mem::replace(&mut self.previous, input);
            older = previous;
            previous = current;
        }
    }
}

// DitherMeDiskers and DitherMeTimbers keep the middle tap in quantizer units.
// Offset it by one eighth of the accumulated error before the Timbers decision.
#[derive(Debug, Default)]
struct ShapedChannel {
    previous: f64,
    older: f64,
    error: f64,
}
impl ShapedChannel {
    fn quantize(&mut self, input: f64, scale: f64) -> f64 {
        let current = input * scale;
        let middle = self.previous - self.error * 0.125;
        let rounded = if Timbers.round_down(middle + middle, current + self.older) {
            middle.floor()
        } else {
            upper_step(middle)
        };
        self.older = middle;
        self.previous = current;
        self.error += rounded;
        self.error -= current;
        let limit = scale - 8.0;
        if rounded.abs() > limit {
            self.error *= 0.5;
        }
        rounded.clamp(-limit, limit) / scale
    }
}

#[derive(Debug, Default)]
pub struct Shaped<const BITS: u32>([ShapedChannel; 2]);
impl<const BITS: u32> Kernel<0> for Shaped<BITS> {
    fn render(
        &mut self,
        _precision: crate::Precision,
        _rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = f64::from(1 << (BITS - 1));
        for (l, r) in left.iter_mut().zip(right) {
            *l = self.0[0].quantize(*l, scale);
            *r = self.0[1].quantize(*r, scale);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automation_requantizes_both_taps_without_a_spike() {
        check_transitions::<Glitters>();
        check_transitions::<Timbers>();
    }

    #[test]
    fn coarse_rounding_of_silence_keeps_both_empty_taps_quiet() {
        fn check<R: Rounding>() {
            let mut state = Quantizer::<R>::default();
            let mut l = [0.; 128];
            let mut r = std::array::from_fn::<_, 128, _>(|i| {
                if i % 2 == 0 {
                    noise::denormal(0., u32::MAX)
                } else {
                    -1e-20
                }
            });
            l[64] = 0.125;
            state.render(
                crate::Precision::Double,
                44100.,
                &[0., 0.75],
                &mut l,
                &mut r,
            );
            assert_eq!(r, [0.; 128]);
            assert!(l[65] > 0.);
            l[65] = 0.;
            assert_eq!(l, [0.; 128]);
        }
        check::<Timbers>();
        check::<Glitters>();
    }

    fn check_transitions<R: Rounding>() {
        let settings = [[1.0, 0.0], [0.0, 0.0], [0.0, 0.37], [0.0, 1.0]];
        for from in settings {
            for to in settings {
                let mut left = [0.25, 1.0, 0.5, -0.3];
                let mut right = [-0.125, -1.0, -0.25, 0.6];
                let (mut expected_l, mut expected_r) = (left, right);
                Quantizer::<R>::default().render(
                    crate::Precision::Double,
                    44100.0,
                    &to,
                    &mut expected_l,
                    &mut expected_r,
                );

                let mut state = Quantizer::<R>::default();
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
