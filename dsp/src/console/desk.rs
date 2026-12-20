//! Desk-family slew saturation.
use crate::clip::SINE_LIMIT;

#[derive(Debug)]
pub struct Response {
    gain: f64,
    slew: f64,
    comb: f64,
    balance: f64,
    rail: f64,
    release: f64,
    index: usize,
    fraction: f64,
}

impl Response {
    pub fn new(scale: f64, gain: f64, slew: f64, comb: f64) -> Self {
        let periods = scale.clamp(1., 5.);
        Self {
            gain,
            slew,
            comb,
            balance: 0.0001,
            // Keep the full nominal range even at high drive. Beyond
            // that, the first sine peak is the last useful target.
            rail: (SINE_LIMIT / gain).max(1.),
            release: 1. / 128.,
            index: periods as usize - 1,
            fraction: periods.fract(),
        }
    }

    // Opposite edges can have different sizes after the sine curve.
    // Keep the original signed sum while it fits the input range.
    #[inline]
    fn advance(&self, previous: f64, target: f64, slew: f64) -> f64 {
        let base = previous * (1. - self.balance) + target * self.balance;
        let level = target.abs();
        // At a full polarity reversal the direct path can contribute
        // twice its weight. Preserve that contribution.
        let span = level * (1. + 2. * self.balance);
        let sum = base + slew;
        if sum.abs() <= span {
            return sum;
        }
        // When the input falls, shrink the allowed range with the
        // shaped step. Even with no further change, excess charge
        // has a time constant of about 2.9 ms. Retain at most one extra sine knee.
        let excess = base.abs() - level;
        let step = slew
            .abs()
            .max(excess * self.release)
            .max(excess - SINE_LIMIT);
        let limit = span.max(base.abs() - step);
        sum.max(-limit).min(limit)
    }
}

#[derive(Debug, Default)]
pub struct Desk {
    last: f64,
    output: f64,
    slew: f64,
    delay: [[f64; 3]; 5],
}

#[inline]
fn saturate(x: f64) -> f64 {
    if x.abs() > SINE_LIMIT {
        1.0_f64.copysign(x)
    } else {
        x.sin()
    }
}

impl Desk {
    /// With Hi Choke near zero, Desk4 can pass much larger slopes than
    /// the fixed circuits. Taper the delayed comb slope above a full
    /// -1 to +1 transition before weighting it by the next input level.
    #[inline]
    pub fn process_variable(&mut self, dry: f64, sample: f64, response: &Response) -> f64 {
        let output = self.process(dry, sample, response);
        self.slew = crate::clip::soft_limit(self.slew, 2.);
        output
    }

    #[inline]
    pub fn process(&mut self, dry: f64, sample: f64, response: &Response) -> f64 {
        let sample = sample.max(-response.rail).min(response.rail);
        self.delay.copy_within(..4, 1);
        self.delay[0] = [self.last, self.output, self.slew];
        // Blend the two saturated steps, preserving the sign and level
        // of abrupt transitions. Interpolating input before saturation
        // introduces a second large step at a fractional sample age.
        let i = response.index;
        let frac = response.fraction;
        let process = |[last, previous, slope]: [f64; 3]| {
            let slew = saturate((sample - last) * response.slew) / response.slew;
            [response.advance(previous, sample, slew), slew, slope]
        };
        let [old, slew, previous] = if frac == 0. {
            process(self.delay[i])
        } else {
            let first = process(self.delay[i]);
            let second = process(self.delay[i + 1]);
            std::array::from_fn(|j| first[j] * (1. - frac) + second[j] * frac)
        };
        self.last = sample;
        self.output = old;
        let comb = (dry * sample).abs().min(1.0);
        // The comb uses the shaped slope from one design period ago.
        let mixed = self.output - previous * comb * response.comb;
        self.slew = slew;
        saturate(mixed * response.gain) / response.gain
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_asymmetric_steps_keep_the_accumulator_within_the_drive_range() {
        for rate in [44_100., 192_000.] {
            let response = Response::new(crate::math::scale(rate), 0.0001, 1.0801, 0.105);
            let mut desk = Desk::default();
            for _ in 0..4096 {
                for sample in [-0.5, 0., 0.5] {
                    let out = desk.process(sample, sample, &response);
                    assert!(out.is_finite());
                    assert!(desk.output.abs() <= 0.5001, "{sample} gave {}", desk.output);
                }
            }
        }
    }

    #[test]
    fn the_slew_limit_still_applies_to_a_reversing_square_wave() {
        let response = Response::new(1., 0.0001, 40.0001, 0.105);
        let mut desk = Desk::default();
        let mut expected = 0.;
        let mut previous = 0.;
        for n in 0..8192 {
            let x = if n % 323 < 157 { 0.5 } else { -0.5 };
            let step = saturate((x - previous) * response.slew) / response.slew;
            expected = expected * (1. - response.balance) + x * response.balance + step;
            desk.process(x, x, &response);
            assert_eq!(desk.output, expected, "frame {n}");
            previous = x;
        }
    }

    #[test]
    fn large_edges_cannot_reverse_the_next_two_samples_at_low_drive() {
        for rate in [44_100., 192_000.] {
            let scale = crate::math::scale(rate);
            let hot = Response::new(scale, 10.0001, 0.0001, 0.105);
            let quiet = Response::new(scale, 0.0001, 0.0001, 0.105);
            for polarity in [-1., 1.] {
                for (level, before) in [(4096., &hot), (14., &quiet)] {
                    let mut desk = Desk::default();
                    let input = level * polarity;
                    desk.process_variable(input, input, before);
                    for _ in 0..2 {
                        let y = desk.process_variable(0.5 * polarity, 0.5 * polarity, &quiet)
                            * polarity;
                        assert!((0.01..1.).contains(&y), "{rate} from {input}: {y}");
                    }
                }
            }
        }
    }

    #[test]
    fn legitimate_peaks_above_full_scale_survive() {
        let response = Response::new(1., 0.135, 0.208, 0.333);
        let mut desk = Desk::default();
        let output = desk.process(2., 2., &response);
        assert!(output > 1.9 && output <= 2.);
        assert!(desk.process(0., 0., &response).abs() < 0.001);
    }
}
