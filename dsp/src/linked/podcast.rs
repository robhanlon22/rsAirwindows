//! Five independent stereo gain stages. PodcastDeluxe interleaves them
//! with allpasses and uses a slower detector.
pub fn speeds(fastest: f64) -> [f64; 5] {
    let second = fastest * 1.4;
    let third = second * 1.5;
    let fourth = third * 1.6;
    [fourth * 1.7, fourth, third, second, fastest]
}

#[derive(Debug)]
pub struct Stage {
    gain: [f64; 2],
}

impl Default for Stage {
    fn default() -> Self {
        Self { gain: [2.0; 2] }
    }
}

impl Stage {
    fn update(gain: f64, sample: f64, speed: f64, maximum: f64) -> f64 {
        let mut trigger = (sample.abs() * 4.7).min(4.7).sin();
        if trigger < 0.0 {
            trigger *= 8.0;
        }
        let next = gain + trigger.max(-4.2) / speed;
        // A negative gain reverses polarity and drives the detector further
        // negative. Zero would mute it permanently. Halve on an overshoot.
        if next <= 0.0 {
            gain * 0.5
        } else {
            next.min(maximum)
        }
    }

    /// Podcast feeds every detector from the preceding stage. Give all five
    /// a path back to unity during input silence, independent of their output.
    /// The Deluxe all-pass network has its own release behavior.
    pub fn release_quiet(&mut self, quiet: [bool; 2], release: f64) {
        for (gain, idle) in self.gain.iter_mut().zip(quiet) {
            if idle && *gain < 1. {
                *gain += (1. - *gain) * release;
            }
        }
    }

    pub fn process(&mut self, frame: [f64; 2], speed: f64, maximum: f64) -> [f64; 2] {
        std::array::from_fn(|i| {
            let output = frame[i] * self.gain[i];
            self.gain[i] = Self::update(self.gain[i], output, speed, maximum);
            output
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_detector_cannot_cross_or_land_on_zero() {
        let change = 4.2 / 16.0;
        assert_eq!(Stage::update(change, 1.0, 16.0, 2.0), change * 0.5);
        assert_eq!(Stage::update(0.25, 1.0, 16.0, 2.0), 0.125);
        assert_eq!(Stage::update(0.5, 1.0, 16.0, 2.0), 0.5 - change);
    }
}
