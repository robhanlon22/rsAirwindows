/// Keep the small-signal response of two low-passes with a common
/// physical corner. Bilinear prewarping aligns that corner, but close to
/// Nyquist the relative width of the shelf below it can change by dBs.
///
/// Write r = (tan(pi*f/Fs)/tan(pi*fc/Fs))^2, k = 1/Q^2 - 2. A section's
/// inverse power is 1 + k*r + r². For the pair, match
/// 1 + A*(r+r³) + B*r² + r⁴ at half and four fifths of the corner. Solve
/// for the two k's, retaining their original order around the nonlinearity.
/// The fit is for the shallow 18–20 kHz console filters. Keep the source
/// Qs if the equations do not yield two stable, well-damped sections.
pub fn lowpass_pair(rate: f64, design: f64, hz: f64, q: [f64; 2]) -> [f64; 2] {
    if rate == design || hz * 2. >= rate || hz <= 0. {
        return q;
    }
    let ordered = |lo: f64, hi: f64| if q[0] < q[1] { [lo, hi] } else { [hi, lo] };
    if hz >= design * 0.5 {
        // A bypassed ultrasonic section has no passband ripple to match.
        // Use a fourth-order Butterworth when a higher host exposes it.
        return ordered(0.541196100146197, 1.306562964876377);
    }
    let [k1, k2] = q.map(|value| 1. / (value * value) - 2.);
    let [d, h] = [design, rate].map(|fs| std::f64::consts::PI * hz / fs);
    let (dc, hc) = (d.tan(), h.tan());
    let [(u, a), (v, b)] = [0.5, 0.8].map(|ratio| {
        let x = ((d * ratio).tan() / dc).powi(2);
        let y = ((h * ratio).tan() / hc).powi(2);
        let value = (1. + x * (k1 + x)) * (1. + x * (k2 + x));
        (y + 1. / y, (value - 1. - y.powi(4)) / (y * y))
    });
    let sum = (a - b) / (u - v);
    let product = a - sum * u - 2.;
    let discriminant = sum * sum - 4. * product;
    if discriminant < 0. {
        return q;
    }
    let spread = discriminant.sqrt();
    let low = 2. + 0.5 * (sum + spread);
    let high = 2. + 0.5 * (sum - spread);
    if high < 0.125 || low > 16. {
        return q;
    }
    ordered(1. / low.sqrt(), 1. / high.sqrt())
}

/// A matched pair of reciprocal shelves. Retuning only the combined
/// response changes the level *entering* the nonlinearity. Match that
/// level at the upper passband anchor and undo the shelf on the return.
#[derive(Debug, Default)]
pub struct DriveMatch {
    input: [f64; 2],
    output: [f64; 2],
    times: [[f64; 2]; 2],
}

impl DriveMatch {
    pub fn tune(&mut self, rate: f64, design: f64, hz: f64, q: [f64; 2]) -> [f64; 2] {
        let pair = lowpass_pair(rate, design, hz, q);
        if rate == design || hz * 2. >= rate || hz <= 0. {
            *self = Self::default();
            return pair;
        }
        let angle = std::f64::consts::PI * hz;
        let power = |fs: f64, value: f64| {
            let r = ((0.8 * angle / fs).tan() / (angle / fs).tan()).powi(2);
            1. + r * (1. / (value * value) - 2. + r)
        };
        let reference = if hz >= 0.5 * design {
            1.
        } else {
            power(design, q[0])
        };
        let ratio = power(rate, pair[0]) / reference;
        let scale = (0.8 * angle / rate).tan();
        let [a, b] = [ratio.max(1.), (1. / ratio).max(1.)].map(|r| (1.125 * r - 1.).sqrt() / scale);
        self.times = [[a, b], [b, a]].map(|[a, b]| [(a - b) / (1. + b), 2. / (1. + b)]);
        pair
    }

    /// Release the correction histories together with bypassed low-passes.
    pub fn release(&mut self, missed: [usize; 2]) {
        for (ch, n) in missed.into_iter().enumerate() {
            for (state, [_, step]) in [&mut self.input, &mut self.output]
                .into_iter()
                .zip(self.times)
            {
                if n > 0 {
                    state[ch] *= (1. - step).powi(n.min(i32::MAX as usize) as i32);
                }
            }
        }
    }

    #[inline]
    pub fn before(&mut self, input: [f64; 2]) -> [f64; 2] {
        Self::shelf(&mut self.input, input, self.times[0])
    }
    #[inline]
    pub fn after(&mut self, input: [f64; 2]) -> [f64; 2] {
        Self::shelf(&mut self.output, input, self.times[1])
    }
    #[inline]
    fn shelf(state: &mut [f64; 2], input: [f64; 2], [level, step]: [f64; 2]) -> [f64; 2] {
        if level == 0. {
            return input;
        }
        std::array::from_fn(|i| {
            let delta = input[i] - state[i];
            state[i] = crate::noise::flush_tiny(state[i] + step * delta);
            input[i] + level * delta
        })
    }
}

#[cfg(test)]
mod tests {
    use super::DriveMatch;
    use std::f64::consts::PI;

    #[test]
    fn paired_filters_match_their_design_passband() {
        let response = |q: [f64; 2], corner: f64, rate: f64, tone: f64| {
            let x = ((PI * tone / rate).tan() / (PI * corner / rate).tan()).powi(2);
            q.into_iter()
                .map(|q| 1. + x * (1. / (q * q) - 2. + x))
                .product::<f64>()
        };
        for (corner, q) in [
            (19160., [0.431684981684982, 1.1582298]),
            (18544., [std::f64::consts::GOLDEN_RATIO, 0.6180339887498949]),
            (19748., [std::f64::consts::GOLDEN_RATIO, 0.6180339887498949]),
        ] {
            for rate in [44100., 45000., 48000., 88200., 96000., 176400., 192000.] {
                let mut pair = DriveMatch::default();
                let actual = pair.tune(rate, 44100., corner, q);
                for tone in [5000., 10000., 12500., 15000.] {
                    let ratio =
                        response(actual, corner, rate, tone) / response(q, corner, 44100., tone);
                    assert!(
                        (10. * ratio.log10()).abs() < 0.25,
                        "{corner} Hz at {rate} for {tone}"
                    );
                }
                for i in 0..256 {
                    let x = if i == 1 { 1. } else { 0. };
                    let frame = pair.before([x, -x]);
                    let [l, r] = pair.after(frame);
                    assert!((l - x).abs() + (r + x).abs() < 2e-14);
                }
            }
        }
    }
}
