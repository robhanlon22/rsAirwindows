//! The linked peak detector used by BeziComp and its mono counterpart.

#[derive(Debug)]
pub struct Compression {
    threshold: f64,
    makeup: f64,
    step: f64,
    wet: f64,
}

impl Compression {
    pub fn new([amount, speed, wet]: [f32; 3], sample_rate: f64) -> Self {
        let threshold = f64::from(amount).powf(2.0) * 64.0;
        let step = (f64::from(speed).powf(6.0) + 0.0001) / crate::math::scale(sample_rate);
        Self {
            threshold,
            makeup: (threshold + 1.0).sqrt(),
            step: step.min(1.0),
            wet: f64::from(wet),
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

#[derive(Debug)]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn envelope_rolls_over_only_after_the_end_of_the_cycle() {
        let mut envelope = Envelope::default();
        let settings = Compression {
            threshold: 1.0,
            step: 0.5,
            makeup: 1.0,
            wet: 1.0,
        };
        assert_eq!(envelope.gain(1.0, &settings), 0.9375);
        assert_eq!(envelope.gain(0.0, &settings), 0.75);
        assert_eq!(envelope.gain(0.0, &settings), 0.625);
    }
}
