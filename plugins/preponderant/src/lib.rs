//! Preponderant · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, filters::Resonator, math, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<airwindows_dsp::resample::Wet<State, 5, 4, 44100>, 5, 0b10000>,
    metadata::METADATA
);

#[derive(Debug)]
struct Band {
    balance: f64,
    peak: f64,
}

impl Default for Band {
    fn default() -> Self {
        Self {
            balance: 1.0,
            peak: 0.0,
        }
    }
}

impl Band {
    fn track(&mut self, filtered: f64, release: f64) -> f64 {
        self.balance = self.balance.clamp(0.00125, 1.0);
        let sample = filtered * self.balance;
        self.peak = self.peak.max(sample.abs());
        if self.peak > release {
            self.peak -= release;
        }
        sample
    }
}

#[derive(Debug)]
struct Channel {
    bands: [Band; 3],
    quickness: f64,
}

impl Default for Channel {
    fn default() -> Self {
        Self {
            bands: Default::default(),
            quickness: 0.0001,
        }
    }
}

impl Channel {
    fn rebalance(&mut self, chase: f64, silent: bool) {
        let [bass, mid, high] = self.bands.each_ref().map(|band| band.peak);
        let disparity = (bass - mid)
            .abs()
            .max((bass - high).abs())
            .max((mid - high).abs());
        // Once all three detectors are below a release step, their
        // order on silent input comes from the channel's noise guard.
        let bands_quiet = silent && bass.max(mid).max(high) <= self.quickness;
        self.quickness *= 1.0 - chase;
        self.quickness += (1.0 + disparity) * 0.0001 * chase;
        if !bands_quiet {
            // Each band competes with both neighbors. Ties follow the original
            // cyclic order, so swapping a pair would change the next sample.
            for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                let transfer = if self.bands[a].peak > self.bands[b].peak {
                    self.quickness
                } else {
                    -self.quickness
                };
                self.bands[a].balance -= transfer;
                self.bands[b].balance += transfer;
            }
        }
        let pull = self.quickness * 0.001;
        for band in &mut self.bands {
            band.balance += if band.balance > 0.6180339887498949 {
                -pull
            } else {
                pull
            };
        }
    }

    fn process(&mut self, input: [f64; 3], chase: f64, silent: bool) -> f64 {
        let [bass, mid, high] =
            std::array::from_fn(|i| self.bands[i].track(input[i], self.quickness));
        self.rebalance(chase, silent);
        bass + mid + high
    }
}

#[derive(Debug, Default)]
struct State {
    filters: [Resonator; 3],
    channels: [Channel; 2],
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [narrow, medium, wide, resonance, wet] = params.map(f64::from);
        let scale = math::scale(sample_rate);
        let chase = 0.00005 / scale;
        let exponent = 3.0 * scale.cbrt();
        let q = resonance.powf(3.0) * 8.0 + 0.33;
        let bands = [(narrow, q), (medium, q / 2.0), (wide, q / 4.0)];
        for (filter, (control, resonance)) in self.filters.iter_mut().zip(bands) {
            let frequency = (control.powf(exponent) * 0.42).max(0.0001);
            filter.tune(frequency, resonance);
        }
        let volume_compensation = q.sqrt();

        for (l, r) in left.iter_mut().zip(right) {
            // The dry blend uses the original samples before denormal protection.
            let dry = [*l, *r];
            let input = self.noise.input(*l, *r);
            let filtered = self.filters.each_mut().map(|filter| filter.filter(input));
            let output = std::array::from_fn(|ch| {
                let bands = filtered.map(|frame| frame[ch]);
                self.channels[ch].process(bands, chase, dry[ch].abs() < noise::DENORMAL_THRESHOLD)
                    * volume_compensation
            });
            [*l, *r] = self.noise.output(math::mix(dry, output, wet), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dominant_band_gives_gain_to_both_neighbors() {
        let mut channel = Channel::default();
        channel.bands[0].peak = 1.0;
        channel.bands[1].peak = 0.5;
        channel.rebalance(0.0, false);
        let [bass, mid, high] = channel.bands.each_ref().map(|band| band.balance);
        assert!(bass < mid && mid < high);
    }

    #[test]
    fn silent_band_order_cannot_steer_the_balances() {
        let mut channel = Channel::default();
        for (band, level) in channel.bands.iter_mut().zip([1e-7, 2e-7, 0.]) {
            band.peak = level;
        }
        channel.rebalance(0.00005, true);
        let [low, mid, high] = channel.bands.each_ref().map(|b| b.balance);
        assert_eq!(low, mid);
        assert_eq!(low, high);
        assert!(high < 1.);
        // Real ringing in a band still competes during silence.
        channel.bands[2].peak = 0.5;
        channel.rebalance(0.00005, true);
        assert!(channel.bands[2].balance < channel.bands[0].balance);
    }
}
