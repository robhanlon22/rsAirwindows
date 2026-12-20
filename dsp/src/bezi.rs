//! The linked peak detector used by BeziComp and its mono counterpart.

#[derive(Debug)]
pub struct Compression {
    threshold: f64,
    makeup: f64,
    step: f64,
    wet: f64,
    rate: f64,
}

impl Compression {
    pub fn new([amount, speed, wet]: [f32; 3], sample_rate: f64) -> Self {
        let threshold = f64::from(amount).powf(2.0) * 64.0;
        let step = (f64::from(speed).powf(6.0) + 0.0001).min(1.);
        Self {
            threshold,
            makeup: (threshold + 1.0).sqrt(),
            step,
            wet: f64::from(wet),
            rate: sample_rate,
        }
    }

    #[inline]
    pub fn apply(&self, dry: f64, gain: f64) -> f64 {
        let compressed = dry * gain * self.makeup;
        if self.wet < 1.0 {
            compressed * self.wet + dry * (1.0 - self.wet)
        } else {
            compressed
        }
    }
}

/// Advance at the original 44.1 kHz peak cadence. Reducing the phase
/// increment alone changes how many peaks each control point collects,
/// particularly on short cycles that span two or three design samples.
#[derive(Debug, Default)]
pub struct TimedEnvelope {
    envelope: Envelope,
    until_tick: f64,
    previous_peak: f64,
    gain: f64,
}

impl TimedEnvelope {
    #[inline]
    pub fn gain(&mut self, peak: f64, settings: &Compression) -> f64 {
        const HZ: f64 = 44_100.;
        if settings.rate == HZ {
            return self.envelope.gain(peak, settings);
        }
        // Keep phase in integer units for integral host rates.
        if self.until_tick <= 0. {
            let sampled = peak + (self.previous_peak - peak) * (-self.until_tick / HZ);
            self.gain = self.envelope.gain(sampled, settings);
            self.until_tick += settings.rate;
        }
        self.previous_peak = peak;
        let fraction = (1. - self.until_tick / settings.rate).max(0.);
        self.until_tick -= HZ;

        // Interpolate toward the next point using the current peak.
        // Only the measured design tick commits to detector history.
        // No extra program delay ahead of the clipper.
        let mut preview = self.envelope;
        let next = preview.gain(peak, settings);
        self.gain + (next - self.gain) * fraction
    }
}

#[derive(Debug, Copy, Clone)]
pub struct Envelope {
    oldest: f64,
    middle: f64,
    newest: f64,
    sum: f64,
    phase: f64,
}

impl Default for Envelope {
    fn default() -> Self {
        // Prime the first control point on the very first input sample.
        Self {
            oldest: 0.0,
            middle: 0.0,
            newest: 0.0,
            sum: 0.0,
            phase: 1.0,
        }
    }
}

impl Envelope {
    #[inline]
    pub fn gain(&mut self, peak: f64, settings: &Compression) -> f64 {
        1.0 - (self.track(peak, settings.step) * settings.threshold).min(1.0)
    }

    /// Follow the peak before applying the effect's gain curve.
    #[inline]
    pub fn track(&mut self, peak: f64, step: f64) -> f64 {
        self.phase += step;
        self.sum += peak * step;
        if self.phase > 1.0 {
            self.phase -= 1.0;
            self.oldest = self.middle;
            self.middle = self.newest;
            self.newest = std::mem::take(&mut self.sum);
        }
        self.level()
    }

    // Blend the quadratic Bézier curve with its middle control point.
    fn level(&self) -> f64 {
        let t = self.phase;
        let early = self.oldest * (1.0 - t) + self.middle * t;
        let late = self.middle * (1.0 - t) + self.newest * t;
        (self.middle + early * (1.0 - t) + late * t) * 0.5
    }
}

/// Integrate a peak into neighbouring Bézier points when the control
/// interval is not a whole number of audio frames. Whole-frame intervals
/// retain Envelope's original strict wrap and first sample.
#[derive(Debug, Default)]
pub struct FractionalEnvelope {
    curve: Envelope,
    pending: f64,
}

impl FractionalEnvelope {
    #[inline]
    pub fn track(&mut self, peak: f64, step: f64) -> f64 {
        // The original includes the first frame *past* each boundary.
        // On a partial crossing the next frame completes that point.
        let mut rest = peak;
        if self.pending > 0. {
            let portion = self.pending * peak;
            self.curve.newest += portion * step;
            rest -= portion;
            self.pending = 0.;
        }
        let level = self.curve.track(rest, step);
        if self.curve.phase < step {
            self.pending = 1. - self.curve.phase / step;
        }
        level
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fractional_detector_keeps_whole_intervals_and_their_neighbours() {
        for frames in [1, 2, 4, 16, 64, 512] {
            let step = 1.0_f64 / f64::from(frames);
            let mut exact = Envelope::default();
            let mut candidates = [step.next_down(), step, step.next_up().min(1.)]
                .map(|s| (s, FractionalEnvelope::default()));
            for i in 0..4096 {
                let x = (f64::from(i) * 0.583).sin().abs();
                let expected = exact.track(x, step);
                for (speed, envelope) in &mut candidates {
                    let actual = envelope.track(x, *speed);
                    if *speed == step {
                        assert_eq!(actual, expected);
                    } else {
                        assert!(
                            (actual - expected).abs() < 1e-9,
                            "{frames} {i}: {actual} vs {expected}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn intervening_frames_do_not_advance_the_design_envelope() {
        for multiple in 1..=4 {
            let settings = Compression::new([0.21, 0.87, 1.], 44_100. * f64::from(multiple));
            let mut timed = TimedEnvelope::default();
            let mut reference = Envelope::default();
            for i in 0..1024 {
                let peak = (f64::from(i) * 0.041).sin().abs();
                assert_eq!(timed.gain(peak, &settings), reference.gain(peak, &settings));
                for _ in 1..multiple {
                    let gain = timed.gain(1. - peak, &settings);
                    assert!((0. ..=1.).contains(&gain));
                }
            }
        }
    }

    #[test]
    fn envelope_rolls_over_only_after_the_end_of_the_cycle() {
        let mut envelope = Envelope::default();
        let settings = Compression {
            threshold: 1.0,
            step: 0.5,
            makeup: 1.0,
            wet: 1.0,
            rate: 44_100.,
        };
        assert_eq!(envelope.gain(1.0, &settings), 0.9375);
        assert_eq!(envelope.gain(0.0, &settings), 0.75);
        assert_eq!(envelope.gain(0.0, &settings), 0.625);
    }
}
