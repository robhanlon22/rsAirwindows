//! Three-point rounding on a physical timeline. Only the two neighbors
//! used to compare slopes can be fractional. The selected code belongs
//! to an exact input sample, at the latency advertised to the host.
use crate::{
    Kernel, noise,
    quantize::{Scale, upper_step},
};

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
    channels: [Neighborhood; 2],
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
        let scale = Scale::new(params[0], params[1]);
        let space = Spacing::new(rate);
        let scaled = |x: f64| x * scale.input + 0.381966011250105;
        for (l, r) in left.iter_mut().zip(right) {
            for (ch, sample) in self.channels.iter_mut().zip([l, r]) {
                let frame = ch.push(noise::flush_tiny(*sample), space);
                *sample = match frame {
                    [old, middle, next] if !scale.should_quantize_as_zero(middle) => {
                        let x = scaled(middle);
                        let code = if self.rounding.round_down(x + x, scaled(next) + scaled(old)) {
                            x.floor()
                        } else {
                            upper_step(x)
                        };
                        code / scale.output
                    }
                    _ => 0.,
                };
            }
        }
    }
}

// The source adds the rounded middle and subtracts the following
// sample. Split that accumulator into its difference and code-error
// terms. Map the 7/8 pole in seconds and keep the high shelf gain.
#[derive(Clone, Copy)]
struct Feedback {
    retention: f64,
    difference: f64,
    error: f64,
    overload: f64,
}
impl Feedback {
    fn new(rate: f64) -> Self {
        let step = 44100. / rate;
        let retention = 0.875_f64.powf(step);
        Self {
            retention,
            difference: (1. + retention) / 1.875,
            error: (1. - retention) / 0.125,
            overload: 0.5_f64.powf(step),
        }
    }
}

#[derive(Debug, Default)]
struct ShapedChannel {
    history: Neighborhood,
    error: f64,
}
impl ShapedChannel {
    fn quantize(&mut self, input: f64, scale: f64, space: Spacing, f: Feedback) -> f64 {
        let [older, raw, next] = self.history.push(input * scale, space);
        let middle = raw - self.error * 0.125;
        let rounded = if Timbers.round_down(middle + middle, next + older) {
            middle.floor()
        } else {
            upper_step(middle)
        };
        self.history.shape(middle);
        let following = self.history.input[(self.history.head + 9 - space.delay) & 7];
        if space.delay == 1 {
            self.error += rounded;
            self.error -= following;
        } else {
            self.error = f.retention * self.error
                + f.difference * (raw - following)
                + f.error * (rounded - middle);
        }
        let limit = scale - 8.0;
        if rounded.abs() > limit {
            self.error *= f.overload;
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
        rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = f64::from(1 << (BITS - 1));
        let space = Spacing::new(rate);
        let f = Feedback::new(rate);
        for (l, r) in left.iter_mut().zip(right) {
            *l = self.0[0].quantize(*l, scale, space, f);
            *r = self.0[1].quantize(*r, scale, space, f);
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
