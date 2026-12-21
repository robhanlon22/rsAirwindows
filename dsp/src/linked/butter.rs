//! ButterComp separates positive and negative half-cycles. The second
//! edition alternates gain banks, sharing both targets across those banks.
#[derive(Debug)]
pub struct Settings {
    drive: f64,
    trim: f64,
    rate: f64,
    scale: f64,
    pub hold: crate::stages::Hold,
}

impl Settings {
    pub fn new(compress: f32, scale: f64) -> Self {
        Self::at_scale(scale)(compress)
    }

    /// A control edit changes the level and release, not the hold clock.
    pub fn at_scale(scale: f64) -> impl Fn(f32) -> Self {
        let hold = crate::stages::Hold::new(scale, 1.);
        move |compress| {
            let drive = 10.0_f64.powf(f64::from(compress) * 14.0 / 20.0);
            Self {
                drive,
                trim: (drive - 1.0) / 1.5 + 1.0,
                rate: 0.012 * (f64::from(compress) / 135.0),
                scale,
                hold,
            }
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

/// During sustained silence both gains follow the detector, even
/// without a sign change. Preserve gain reduction after a peak
/// without boosting the opposite polarity.
#[inline]
pub fn release_target_gain(target: f64) -> f64 {
    (1.0 / target.max(1.0)).powi(2)
}

impl<const N: usize> Channel<N> {
    /// At zero compression both detectors and every alternating
    /// gain bank must settle before the channel can pass through.
    #[inline]
    pub fn neutral(&self) -> bool {
        self.targets == [1.; 2] && self.gains == [[1.; 2]; N]
    }

    #[inline]
    fn compress(
        &mut self,
        past_hold: bool,
        input: f64,
        settings: &Settings,
        bank: usize,
        rate: f64,
    ) -> f64 {
        let sample = input * settings.drive;
        let weights = [sample, -sample].map(|x| (x + 1.0).max(0.0));
        if settings.rate == 0. {
            // At zero the normal detector stops entirely. Let a previous
            // reduction ease back to unity, even while the source plays.
            for x in self.targets.iter_mut().chain(&mut self.gains[bank]) {
                *x = settings.hold.release_to_unity(*x);
            }
        } else {
            let retain = 1.0 - rate;
            for (target, level) in self.targets.iter_mut().zip(weights) {
                *target = detector_target(*target, level, rate);
            }
            if past_hold {
                for (gain, target) in self.gains[bank].iter_mut().zip(self.targets) {
                    *gain = *gain * retain + release_target_gain(target) * rate;
                }
            } else {
                // Only the active polarity updates its gain. The output blends both.
                let polarity = usize::from(sample <= 0.0);
                let gain = &mut self.gains[bank][polarity];
                *gain = *gain * retain + (1.0 / self.targets[polarity]).powf(2.0) * rate;
            }
        }
        let [positive, negative] = weights.map(|x| (x / 2.0).min(1.0));
        let [a, b] = self.gains[bank];
        sample * (a * positive + b * negative) / settings.trim
    }
}

impl Channel<1> {
    /// Release begins after a continuous quiet interval on this channel,
    /// counted before adding denormal noise.
    #[inline]
    pub fn fixed(&mut self, past_hold: bool, input: f64, settings: &Settings) -> f64 {
        self.compress(
            past_hold,
            input,
            settings,
            0,
            settings.rate / settings.scale,
        )
    }
}

impl Channel<2> {
    /// Use the same quiet interval as the fixed detector. The previous
    /// mixed sample sets the response speed of the selected bank.
    #[inline]
    pub fn adaptive(
        &mut self,
        past_hold: bool,
        input: f64,
        settings: &Settings,
        bank: usize,
        previous: f64,
    ) -> f64 {
        let rate = settings.rate / (1.0 + previous.abs()) / settings.scale;
        self.compress(past_hold, input, settings, bank, rate)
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
        channel.compress(false, -0.5, &full, 0, 1.0);
        let off = Settings::new(0.0, 1.0);
        let sample = channel.fixed(false, 0.5, &off);
        assert!(sample.is_finite() && sample > 0.0);
        assert!(channel.gains[0].iter().all(|x| x.is_finite()));
    }

    #[test]
    fn both_targets_follow_the_signal_but_only_one_gain_updates() {
        let mut channel = Channel::<2>::default();
        let settings = Settings::new(1.0, 1.0);
        channel.adaptive(false, -0.5, &settings, 0, 0.0);
        assert!(channel.targets[0] < 1.0 && channel.targets[1] > 1.0);
        assert_eq!(channel.gains[0][0], 1.0);
        assert!(channel.gains[0][1] < 1.0);
        assert_eq!(channel.gains[1], [1.0; 2]);
    }

    #[test]
    fn gain_follows_the_detector_without_boost_during_silence() {
        let mut fixed = Channel::<1>::default();
        let mut alternating = Channel::<2>::default();
        let on = Settings::new(1., 1.);
        for i in 0..65_536 {
            fixed.fixed(false, -4., &on);
            alternating.adaptive(false, -4., &on, i % 2, 0.);
        }
        let driven = fixed.gains.into_iter().chain(alternating.gains);
        for i in 0..32_768 {
            fixed.fixed(true, 0., &on);
            alternating.adaptive(true, 0., &on, i % 2, 0.);
        }
        // The positive side was never driven. The negative side is
        // still well above threshold, even after a pause this long.
        for ([positive, negative], [_, before]) in
            fixed.gains.into_iter().chain(alternating.gains).zip(driven)
        {
            assert_eq!(positive, 1.);
            assert!(
                negative < before,
                "released while charged: {before} to {negative}"
            );
        }
        for i in 0..524_288 {
            fixed.fixed(true, 0., &on);
            alternating.adaptive(true, 0., &on, i % 2, 0.);
        }
        for gain in fixed.gains.into_iter().chain(alternating.gains).flatten() {
            assert!((gain - 1.).abs() < 1e-7, "unreleased gain: {gain}");
        }
    }

    #[test]
    fn switching_off_recovers_all_banks_while_audio_continues() {
        let mut channel = Channel::<2>::default();
        let on = Settings::new(1., 1.);
        let off = Settings::new(0., 1.);
        for bank in 0..2 {
            channel.compress(false, -0.5, &on, bank, 1.);
        }
        let initial = channel.gains[0][1];
        channel.adaptive(false, 0.25, &off, 0, 0.);
        assert!(channel.gains[0][1] > initial && channel.gains[0][1] < 0.1);
        assert!(!channel.neutral());
        for i in 0..8_192 {
            channel.adaptive(false, 0.25, &off, i % 2, 0.);
        }
        assert!(channel.neutral());
        assert_eq!(channel.adaptive(false, -0.25, &off, 1, 0.), -0.25);
    }
}
