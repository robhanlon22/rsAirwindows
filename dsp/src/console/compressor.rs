//! The detector in Dynamics3 and Dynamics4 and their console versions.
//! The input peak is measured before the drive stage in Dynamics4 and
//! ConsoleR and after input scaling in Dynamics3 and ConsoleX3.
use super::Timing;

const GOLDEN: f64 = 0.6180339887498949;
const PHI: f64 = std::f64::consts::GOLDEN_RATIO;

pub(crate) fn threshold(control: f64) -> f64 {
    (control + GOLDEN).powf(2.0) * PHI
}

pub(crate) fn dry_mix(control: f64) -> f64 {
    (1.0 - (control - 0.5).abs() * 2.0).powf(PHI)
}

pub(crate) fn ratio(control: f64) -> f64 {
    (1.0 - control).powf(PHI)
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Response {
    pub(super) rate: f64,
    attack: Timing,
    release: f64,
}

impl Response {
    #[cfg(feature = "meters")]
    pub(super) fn periods_ms(&self) -> [f64; 2] {
        let frames = (1. / self.attack.step).round();
        [frames, 1. / self.release].map(|n| 1000. * n / self.rate)
    }

    /// The standalone dynamics processors have an integer attack window
    /// and a linear release. Compute both, including the slowest settings,
    /// at the ratio origin before changing units. The console strips have
    /// their own reference clocks and continue to use their original law.
    pub(crate) fn host(rate: f64, attack: f64, release: f64) -> Self {
        let scale = crate::math::scale(rate);
        let speed = |control: f64, floor: f64| (((1. - control) * 0.4).powf(4.)).max(floor) * 0.5;
        let base = (1. / speed(attack, 0.0001)).trunc();
        let frames = (base * scale).round();
        let step = 0.99999999 / frames;
        Self {
            rate,
            attack: Timing {
                step,
                end: 1. - step * (frames / (frames + 1.)),
            },
            release: speed(release, 1e-5) / scale,
        }
    }

    // A strip's ratio may be relative to 48 kHz. Even at a 44.1 kHz
    // ratio origin, the round trip can move the final active pole by
    // one frame at 96 kHz. Keep the clock used for fades exact.
    pub(crate) fn new(rate: f64, scale: f64, attack: f64, release: f64) -> Self {
        let divisor = 2.0 / scale.powf(0.5 - (scale - 1.0) * 0.0375);
        let speed = |x: f64, floor: f64| (((1.0 - x) * 0.4).powf(4.0) / scale).max(floor) / divisor;
        Self {
            rate,
            attack: Timing::new(speed(attack, 0.0001)),
            release: speed(release, 1e-5),
        }
    }
}

#[derive(Debug)]
pub(crate) struct Detector {
    mix: crate::ramp::Switch,
    phase: f64,
    points: [f64; 3],
    envelope: f64,
    sum: f64,
    gain: f64,
}

// The first frame uses the preceding gain before it updates the detector.
impl Default for Detector {
    fn default() -> Self {
        Self {
            mix: Default::default(),
            phase: 0.0,
            points: [0.0; 3],
            envelope: 0.0,
            sum: 0.0,
            gain: 1.0,
        }
    }
}

impl Detector {
    #[inline]
    fn advance(&mut self, target: f64, response: &Response) {
        self.envelope = (self.envelope - response.release).max(target);
        self.sum += self.envelope * response.attack.step;
        if response.attack.tick(&mut self.phase) {
            self.points.rotate_left(1);
            self.points[2] = std::mem::take(&mut self.sum);
        }
        let [old, mid, new] = self.points;
        let t = self.phase;
        let reduction = mid + old * (1.0 - t) * (1.0 - t) + mid * 2.0 * (1.0 - t) * t + new * t * t;
        #[cfg(feature = "meters")]
        super::meter::reduction(reduction);
        self.gain = 1.0 - reduction.min(0.9999);
    }

    /// A unity gain can hide a pending attack. Wait for a cycle
    /// boundary and three empty points before stopping the clock.
    #[inline]
    pub(crate) fn release(&mut self, response: &Response) {
        if self.phase != 0.0 || self.points != [0.0; 3] {
            self.advance(0.0, response);
        }
    }

    #[inline]
    fn detect(&mut self, level: f64, threshold: f64, response: &Response) {
        let limit = threshold.sqrt() * self.gain * GOLDEN;
        self.advance(level.min(limit), response);
    }

    #[inline]
    pub(crate) fn process_frame_peak<const N: usize>(
        &mut self,
        input: [f64; N],
        response: &Response,
        threshold: f64,
        dry: f64,
        compress: bool,
        bypass: bool,
    ) -> [f64; N] {
        let amount = self.mix.advance(!bypass, response.rate);
        if amount == 0. {
            self.release(response);
            return input;
        }
        let scaled = input.map(|x| {
            if compress {
                x * (self.gain / threshold)
            } else {
                x / threshold
            }
        });
        // A signed negative peak would turn gain reduction into runaway gain.
        // Release on the first bypass frame, while the output fades.
        // A short reversal should hear the detector's actual envelope.
        if bypass {
            self.release(response);
        } else {
            self.detect(crate::math::peak(scaled), threshold, response);
        }
        let wet = 1.0 - dry;
        std::array::from_fn(|i| {
            let signal = if compress {
                scaled[i] * wet * self.gain * threshold
            } else {
                scaled[i] / (0.1 + threshold) * wet / self.gain
            };
            let processed =
                crate::clip::soft_saturate(signal) + input[i] * dry * (1.0 - self.gain * wet);
            if amount == 1. {
                processed
            } else {
                input[i] + (processed - input[i]) * amount
            }
        })
    }

    #[inline]
    pub(crate) fn process_block_peak<const N: usize>(
        &mut self,
        frame: [f64; N],
        response: &Response,
        peak: f64,
        drive: f64,
        threshold: f64,
        ratio: f64,
    ) -> [f64; N] {
        let input_gain = self.gain / threshold;
        self.detect(peak * drive, threshold, response);
        frame.map(|x| {
            let dry = x * drive;
            let wet = dry * input_gain * (1.0 - ratio) * self.gain * threshold;
            wet + dry * ratio * (1.0 - self.gain * (1.0 - ratio))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Detector, Response, Timing};

    #[test]
    fn bypass_drains_a_pending_attack_before_stopping_the_clock() {
        let response = Response {
            rate: 44100.,
            attack: Timing::new(0.5),
            release: 0.5,
        };
        let mut detector = Detector::default();
        detector.advance(0.4, &response);
        detector.advance(0.4, &response);
        assert_eq!(detector.phase, 0.0);
        assert_eq!(detector.gain, 1.0);

        // A new control point can be waiting to affect the gain.
        detector.release(&response);
        assert!(detector.gain < 1.0);
        for _ in 0..5 {
            detector.release(&response);
        }
        assert_eq!(detector.gain, 1.0);
        assert_eq!(detector.points, [0.0; 3]);
        detector.release(&response);
        assert_eq!(detector.phase, 0.0);
    }
}
