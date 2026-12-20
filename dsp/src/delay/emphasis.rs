//! The corrected alternating air filter is 16 D / (9 + 7 D), where
//! D delays by one design frame. A bilinear substitution moves the
//! upper treble boost as the host rate rises. Instead preserve the
//! loop gain with an all-pass approximation to the actual delay.
use crate::noise::flush_tiny;

#[derive(Debug)]
pub struct Tuning {
    whole: usize,
    fraction: f64,
    allpass: Option<(f64, f64)>,
}

impl Tuning {
    pub fn new(rate: f64) -> Self {
        let rate = rate.clamp(44100., 192000.);
        let scale = crate::math::scale(rate);
        let whole = scale as usize;
        // A nearly cancelled pole at -1 can retain energy for many
        // seconds after a rate change. Interpolate the final thousandth
        // of a tick directly instead of carrying that recursive state.
        let fraction = scale.fract();
        let allpass = (fraction >= 1. / 1024.).then(|| {
            // Keep unison phase through the midrange and lock
            // the high shelf just below the design Nyquist edge.
            super::phase::second_order(rate, 1. + fraction, 11520., 19200.)
        });
        Self {
            whole,
            fraction,
            allpass,
        }
    }
}

#[derive(Debug, Default)]
pub struct Filter {
    send: [[f64; 2]; 5],
    last: [[f64; 2]; 2],
}

impl Filter {
    pub fn process(&mut self, dry: [f64; 2], tuning: &Tuning) -> [f64; 2] {
        let k = tuning.whole - 1;
        let output = if let Some((a, b)) = tuning.allpass {
            std::array::from_fn(|ch| {
                let history = b * (self.send[k][ch] - self.last[0][ch]) + self.send[k + 1][ch]
                    - a * self.last[1][ch];
                // With no preceding whole sample, D has a direct term.
                // Solve it here, before writing the feedback history.
                flush_tiny(if k == 0 {
                    (9. * history + 16. * a * dry[ch]) / (9. + 7. * a)
                } else {
                    history + a * self.send[k - 1][ch]
                })
            })
        } else if tuning.fraction == 0. {
            self.send[k]
        } else {
            crate::math::mix(self.send[k], self.send[k + 1], tuning.fraction)
        };
        self.send.rotate_right(1);
        self.send[0] = std::array::from_fn(|ch| flush_tiny((16. * dry[ch] - 7. * output[ch]) / 9.));
        self.last = [output, self.last[0]];
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_nearly_integral_delay_cannot_keep_the_old_nyquist_state_alive() {
        for rate in [44100.001, 88200.001, 132300.001, 176400.001] {
            let mut filter = Filter::default();
            let previous = Tuning::new(48000.);
            for i in 0..512 {
                filter.process([if i % 2 == 0 { 1. } else { -1. }, 0.], &previous);
            }
            let next = Tuning::new(rate);
            for _ in 0..2048 {
                let [x, y] = filter.process([0.; 2], &next);
                assert!(x.abs() <= 8.1);
                assert_eq!(y, 0.);
            }
            assert_eq!(filter.process([0.; 2], &next), [0.; 2]);
        }
    }
}
