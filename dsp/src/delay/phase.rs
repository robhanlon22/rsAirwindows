//! Fixed physical delays for short feedback loops in the drive processors.
//! A cubic read loses magnitude at high frequencies. That loss moves the
//! crossover when the preceding state is fed back every second sample.
//! Use a unity-magnitude allpass with the required phase instead.

use crate::{math, noise};

/// Fit a two-sample allpass to a delay between one and two frames.
/// For (a + b*z + z²)/(1 + b*z + a*z²), z=exp(-iw), solve
/// sin(w)/tan(w*d/2) = ((1+a)cos(w)+b)/(1-a) at both anchors.
pub(crate) fn second_order(rate: f64, d: f64, low: f64, high: f64) -> (f64, f64) {
    let fit = |hz: f64| {
        if hz == 0. {
            return (1., 2. / d);
        }
        let w = std::f64::consts::TAU * hz / rate;
        (w.cos(), w.sin() / (w * d * 0.5).tan())
    };
    let (x, p) = fit(low);
    let (y, q) = fit(high);
    let slope = (p - q) / (x - y);
    (
        (slope - 1.) / (slope + 1.),
        2. * (p - slope * x) / (slope + 1.),
    )
}

#[derive(Debug, Default)]
pub struct PhaseDelay<const TICKS: usize> {
    rate: f64,
    whole: usize,
    a: [f64; 3],
    b: [f64; 4],
    state: [f64; 3],
    history: [f64; 8],
    cursor: usize,
}

impl<const TICKS: usize> PhaseDelay<TICKS> {
    #[cold]
    fn prepare(&mut self, rate: f64) {
        *self = Self::default();
        self.rate = rate;
        let age = TICKS as f64 * rate / 44100.;
        let whole = age as usize;
        // The near-integer allpass has a pole very close to -1. A
        // short interpolation here keeps tiny changes from ringing.
        let fraction = age - whole as f64;
        if fraction < 1. / 1024. {
            self.whole = whole;
            self.b[0] = 1. - fraction;
            self.b[1] = fraction;
            return;
        }
        // Use the least integer latency leaving two to three samples
        // of group delay for the fractional section, or one to two
        // for the shorter interval at lower host rates.
        self.whole = whole.saturating_sub(2);
        let d = age - self.whole as f64;
        // H(s)=P(-s)/P(s), s=(1-z^-1)/(1+z^-1). P=1+d*s+B*s²+C*s³
        // gives group delay d at DC. At w = pi*f/rate the allpass phase
        // matches -2*d*w when tan(d*w) = (d*t-C*t³)/(1-B*t²),
        // t=tan(w). Solve the remaining linear constraints in the top
        // octave, where the phase error of a low-frequency fit is largest.
        let equation = |hz: f64| {
            let w = std::f64::consts::PI * hz / rate;
            let t = w.tan();
            let (sin, cos) = (d * w).sin_cos();
            (sin / t, -cos, (sin / t - d * cos) / (t * t))
        };
        if d < 2. {
            let (y, x) = second_order(rate, d, 0., 19000.);
            self.a = [x, y, 0.];
            self.b = [y, x, 1., 0.];
        } else {
            let (u, v, w) = equation(14800.);
            let (x, y, z) = equation(19700.);
            let det = u * y - v * x;
            let b = (w * y - v * z) / det;
            let c = (u * z - w * x) / det;
            let den = 1. + d + b + c;
            let p = (3. + d - b - 3. * c) / den;
            let q = (3. - d - b + 3. * c) / den;
            let r = (1. - d + b - c) / den;
            self.a = [p, q, r];
            self.b = [r, q, p, 1.];
        }
    }

    #[inline]
    fn earlier(&self) -> f64 {
        self.history[self.cursor.wrapping_sub(self.whole) & 7]
    }

    #[inline]
    fn advance(&mut self, x: f64) -> f64 {
        let delayed = if self.whole == 0 { x } else { self.earlier() };
        self.history[self.cursor] = x;
        self.cursor = (self.cursor + 1) & 7;
        let [a, b, c] = self.a;
        let [p, q, r, s] = self.b;
        let [u, v, w] = self.state;
        let y = p * delayed + u;
        self.state = [
            v + q * delayed - a * y,
            w + r * delayed - b * y,
            s * delayed - c * y,
        ]
        .map(noise::flush_tiny);
        y
    }
}

impl PhaseDelay<1> {
    #[inline]
    pub fn delay(&mut self, input: f64, rate: f64) -> f64 {
        if self.rate != rate {
            self.prepare(rate);
        }
        self.advance(input)
    }
}

impl PhaseDelay<2> {
    /// y = (1-amount)*delay(y) + amount*input. Solve for y before
    /// writing to the delay if the allpass has a direct coefficient.
    #[inline]
    pub fn lowpass(&mut self, input: f64, amount: f64, rate: f64) -> f64 {
        if self.rate != rate {
            self.prepare(rate);
        }
        let [direct, tail] = if self.whole == 0 {
            [self.b[0], self.state[0]]
        } else {
            [0., self.b[0] * self.earlier() + self.state[0]]
        };
        let value = math::one_pole(tail, input, amount);
        let y = if direct == 0. {
            value
        } else {
            value / (1. - direct * math::one_pole(1., 0., amount))
        };
        self.advance(y);
        // Discharge the fractional section too. The nearly cancelled
        // pole just above an integer rate can otherwise outlive the
        // original alternating filter after its cutoff reaches zero.
        if amount < math::NEAR_DC {
            self.state = self.state.map(|v| math::release_near_dc(v, amount));
        }
        y
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stable<const N: usize>(rate: f64) {
        let mut delay = PhaseDelay::<N>::default();
        delay.prepare(rate);
        // Schur recursion reduces the denominator to a quadratic,
        // then to a linear factor. Both reflection coefficients and
        // the original cubic's last coefficient must be inside unity.
        let [a, b, c] = delay.a;
        let scale = 1. - c * c;
        assert!(c.abs() < 1.);
        assert!((b - c * a).abs() < scale);
        assert!((a - c * b).abs() < scale + b - c * a);
    }

    #[test]
    fn every_supported_integer_rate_has_a_stable_fractional_section() {
        for rate in 44100..=192000 {
            stable::<1>(f64::from(rate));
            stable::<2>(f64::from(rate));
        }
    }

    #[test]
    fn a_modulated_loop_releases_after_the_filter_closes() {
        for rate in [
            44100., 44101., 44123., 48000., 66149., 66150., 66172., 88200., 88223., 96000., 192000.,
        ] {
            let mut filter = PhaseDelay::<2>::default();
            for i in 0..16384 {
                let value = filter.lowpass(
                    if i % 4 < 2 { 1. } else { -1. },
                    if i % 23 < 7 { 0.99 } else { 0.001 },
                    rate,
                );
                assert!(value.abs() < 4., "{rate} Hz, {value}");
            }
            for _ in 0..32768 {
                filter.lowpass(0., 0., rate);
            }
            for i in 0..512 {
                let tail = filter.lowpass(0., if i == 0 { 0.9 } else { 0.125 }, rate);
                assert!(tail.abs() < 1e-7, "{rate} Hz, {tail}");
            }
        }
    }
}
