//! ButterComp separates positive and negative half-cycles. The second
//! edition alternates gain banks, sharing both targets across those banks.
#[derive(Debug)]
pub struct Settings {
    drive: f64,
    trim: f64,
    rate: f64,
    scale: f64,
}

impl Settings {
    pub fn new(compress: f32, scale: f64) -> Self {
        let drive = 10.0_f64.powf(f64::from(compress) * 14.0 / 20.0);
        Self {
            drive,
            trim: (drive - 1.0) / 1.5 + 1.0,
            rate: 0.012 * (f64::from(compress) / 135.0),
            scale,
        }
    }
}

#[derive(Debug)]
pub struct Channel<const N: usize> {
    targets: [f64; 2],
    gains: [[f64; 2]; N],
}

impl<const N: usize> Default for Channel<N> {
    fn default() -> Self {
        Self {
            targets: [1.0; 2],
            gains: [[1.0; 2]; N],
        }
    }
}

/// ButterComp and the channel strips track each polarity separately.
/// A sustained signal on one side can push the other target to zero.
/// Keep its reciprocal square at or below four before updating the gain.
#[inline]
pub(crate) fn detector_target(previous: f64, level: f64, rate: f64) -> f64 {
    (previous * (1.0 - rate) + level * level * rate).max(0.5)
}

impl<const N: usize> Channel<N> {
    fn compress(&mut self, input: f64, settings: &Settings, bank: usize, rate: f64) -> f64 {
        let sample = input * settings.drive;
        let weights = [sample, -sample].map(|x| (x + 1.0).max(0.0));
        let retain = 1.0 - rate;
        for (target, level) in self.targets.iter_mut().zip(weights) {
            *target = detector_target(*target, level, rate);
        }
        // Only the active polarity updates its gain. The output blends both.
        let polarity = usize::from(sample <= 0.0);
        let gain = &mut self.gains[bank][polarity];
        *gain = *gain * retain + (1.0 / self.targets[polarity]).powf(2.0) * rate;
        let [positive, negative] = weights.map(|x| (x / 2.0).min(1.0));
        let [a, b] = self.gains[bank];
        sample * (a * positive + b * negative) / settings.trim
    }
}

impl Channel<1> {
    pub fn fixed(&mut self, input: f64, settings: &Settings) -> f64 {
        self.compress(input, settings, 0, settings.rate / settings.scale)
    }
}

impl Channel<2> {
    pub fn adaptive(&mut self, input: f64, settings: &Settings, bank: usize, previous: f64) -> f64 {
        let rate = settings.rate / (1.0 + previous.abs()) / settings.scale;
        self.compress(input, settings, bank, rate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_inactive_polarity_keeps_a_finite_reciprocal_at_zero_compression() {
        let mut channel = Channel::<1>::default();
        let full = Settings::new(1.0, 1.0);
        // A high rate simulates a long sequence of identical samples.
        channel.compress(-0.5, &full, 0, 1.0);
        let off = Settings::new(0.0, 1.0);
        let sample = channel.fixed(0.5, &off);
        assert!(sample.is_finite() && sample > 0.0);
        assert!(channel.gains[0].iter().all(|x| x.is_finite()));
    }

    #[test]
    fn both_targets_follow_the_signal_but_only_one_gain_updates() {
        let mut channel = Channel::<2>::default();
        let settings = Settings::new(1.0, 1.0);
        channel.adaptive(-0.5, &settings, 0, 0.0);
        assert!(channel.targets[0] < 1.0 && channel.targets[1] > 1.0);
        assert_eq!(channel.gains[0][0], 1.0);
        assert!(channel.gains[0][1] < 1.0);
        assert_eq!(channel.gains[1], [1.0; 2]);
    }
}
