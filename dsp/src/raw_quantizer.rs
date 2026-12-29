//! Raw and Dither Me choose the middle of three consecutive host samples.
//! StudioTan uses a separate calibrated neighborhood for its modes.
use crate::{Kernel, noise, quantize::upper_step};

/// StudioTan rounds its calibrated interval up to a whole frame.
pub fn latency(rate: f64) -> u32 {
    (rate / 44_100.).ceil() as u32
}

#[derive(Debug, Clone, Copy)]
pub struct Spacing {
    delay: usize,
    fraction: f64,
}

impl Spacing {
    pub fn new(rate: f64) -> Self {
        let delay = latency(rate);
        Self {
            delay: delay as usize,
            fraction: f64::from(delay) - rate / 44_100.,
        }
    }
}

#[derive(Debug, Default)]
pub struct Neighborhood {
    input: [f64; 8],
    past: [f64; 8],
    head: usize,
    filled: usize,
}

impl Neighborhood {
    // At 192 kHz the center is five frames behind the write head.
    // Store the already processed centers separately so the prior
    // neighbor can carry the original noise feedback.
    #[inline]
    pub fn push(&mut self, input: f64, space: Spacing) -> [f64; 3] {
        let i = (self.head + 1) & 7;
        let center = (i + 8 - space.delay) & 7;
        self.input[i] = input;
        let blend = |a, b| a + (b - a) * space.fraction;
        let next = blend(input, self.input[self.head]);
        let middle = self.input[center];
        let older = blend(self.past[center], self.past[(center + 1) & 7]);
        self.head = i;
        self.past[i] = middle;
        self.filled = (self.filled + 1).min(8);
        [older, middle, next]
    }

    #[inline]
    pub fn ready(&self, space: Spacing) -> bool {
        self.filled > space.delay
    }

    #[inline]
    pub fn shape(&mut self, sample: f64) {
        self.past[self.head] = sample;
    }
}

#[derive(Debug, Default)]
pub struct Quantizer<R> {
    resolution: crate::quantize::Resolution,
    channels: [[f64; 2]; 2],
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
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let mut steps = self.resolution.steps(params[0], params[1], rate);
        for (l, r) in left.iter_mut().zip(right) {
            let scale = steps();
            let scaled = |x: f64| x * scale.input + 0.381966011250105;
            for (ch, sample) in self.channels.iter_mut().zip([l, r]) {
                // Store unscaled samples. A word-length edit must apply the
                // current scale to all three points of the decision.
                let [old, middle] = *ch;
                let next = noise::flush_tiny(*sample);
                *ch = [middle, next];
                if scale.should_quantize_as_zero(middle) {
                    *sample = 0.;
                    continue;
                }
                let x = scaled(middle);
                let code = if self.rounding.round_down(x + x, scaled(next) + scaled(old)) {
                    x.floor()
                } else {
                    upper_step(x)
                };
                *sample = code / scale.output;
            }
        }
    }
}

#[derive(Debug, Default)]
struct ShapedChannel {
    older: f64,
    pending: f64,
    error: f64,
}
impl ShapedChannel {
    fn quantize(&mut self, input: f64, scale: f64) -> f64 {
        let next = input * scale;
        let middle = self.pending - self.error * 0.125;
        let rounded = if Timbers.round_down(middle + middle, next + self.older) {
            middle.floor()
        } else {
            upper_step(middle)
        };
        // Retain the shaped middle for the next comparison. The accumulator
        // subtracts the new input, so it also tracks the change in signal.
        self.older = middle;
        self.pending = next;
        self.error += rounded;
        self.error -= next;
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
    fn shaped_rounding_carries_the_previous_code_across_callbacks() {
        fn check<const BITS: u32>() {
            let scale = f64::from(1 << (BITS - 1));
            for rate in [44_100., 48_000., 88_200., 96_000., 192_000.] {
                for precision in [crate::Precision::Double, crate::Precision::Single] {
                    let mut state = Shaped::<BITS>::default();
                    // In code units the first negative input leaves +8.5
                    // in the accumulator. On the next frame subtract 1/8
                    // of it before choosing the smoother of -10 and -9.
                    let mut l =
                        [-8.5, -7.75, 3.125, 1.25, 0.875, -0.25, -2.125, 0.].map(|x| x / scale);
                    let mut r = l.map(|x| -x);
                    for (a, b) in l.chunks_mut(3).zip(r.chunks_mut(3)) {
                        state.render(precision, rate, &[], a, b);
                    }
                    assert_eq!(l.map(|x| x * scale), [0., -9., -8., 3., 2., 1., -1., -2.]);
                    assert_eq!(r.map(|x| x * scale), [1., 9., 8., -3., -2., -1., 1., 2.]);
                }
            }
        }
        check::<16>();
        check::<24>();
    }

    #[test]
    fn overload_reserves_eight_codes_and_releases_to_silence() {
        fn check<const BITS: u32>() {
            let limit = 1. - 8. / f64::from(1 << (BITS - 1));
            for rate in [44_100., 192_000.] {
                let mut l = [0.; 512];
                l[..8].fill(f64::from(f32::MAX));
                let mut r = l.map(|x| -x);
                Shaped::<BITS>::default().render(
                    crate::Precision::Double,
                    rate,
                    &[],
                    &mut l,
                    &mut r,
                );
                assert!(l.iter().chain(&r).all(|x| x.abs() <= limit));
                assert_eq!([l[1], r[1]], [limit, -limit]);
                assert!(l[256..].iter().chain(&r[256..]).all(|&x| x == 0.));
            }
        }
        check::<16>();
        check::<24>();
    }

    #[test]
    fn automation_requantizes_both_taps_without_a_spike() {
        check_transitions::<Glitters>();
        check_transitions::<Timbers>();
    }

    #[test]
    fn opposite_rounding_decisions_use_both_immediate_neighbors() {
        fn check<R: Rounding>(expected: [f64; 8]) {
            for (word, scale) in [(0., 32_768.), (1., 8_388_608.)] {
                for rate in [44_100., 48_000., 96_000., 192_000.] {
                    let mut l =
                        [-8.5, -7.75, 3.125, 1.25, 0.875, -0.25, -2.125, 0.].map(|x| x / scale);
                    let mut r = [0.; 8];
                    Quantizer::<R>::default().render(
                        crate::Precision::Double,
                        rate,
                        &[word, 0.],
                        &mut l,
                        &mut r,
                    );
                    assert_eq!(l.map(|x| x * scale), expected);
                    assert_eq!(r, [0.; 8]);
                }
            }
        }
        check::<Timbers>([0., -8., -7., 3., 2., 1., 0., -1.]);
        check::<Glitters>([0., -9., -8., 4., 1., 2., 1., -2.]);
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
                if from[0] == to[0] || to[1] == 0. {
                    assert_eq!(left[2..], expected_l[2..]);
                    assert_eq!(right[2..], expected_r[2..]);
                } else {
                    // With loss engaged the word changes over 2 ms.
                    // Both taps must be measured in the current grid,
                    // even when the center came from the previous block.
                    for i in 0..2 {
                        let t = (i + 1) as f64 / 88.2;
                        let mix = t * t * (3. - 2. * t);
                        let high = if from[0] == 1. { 1. - mix } else { mix };
                        let steps = 32768. * (8. * high).exp2() * (1. - f64::from(to[1])).powi(6);
                        let scale = f64::from((steps as f32).max(0.0001));
                        for (input, output) in [
                            ([0.25, 1., 0.5, -0.3], left),
                            ([-0.125, -1., -0.25, 0.6], right),
                        ] {
                            let c = input[i + 1];
                            let neighbors = input[i] + input[i + 2];
                            let up = !R::default().round_down(2. * c, neighbors);
                            let code = (c * scale + 0.381966011250105).floor() + f64::from(up);
                            assert_eq!(output[i + 2], code / scale.max(8.));
                        }
                    }
                }
                assert!(left.into_iter().chain(right).all(|s| s.abs() <= 1.125));
            }
        }
    }
}
