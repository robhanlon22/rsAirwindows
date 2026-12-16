//! Preponderant · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    biquad::TransposedState,
    filters::{Bandpass, Coefficients},
    math, noise,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

#[derive(Debug)]
struct Band {
    filter: TransposedState,
    balance: f64,
    peak: f64,
}

impl Default for Band {
    fn default() -> Self {
        Self {
            filter: Default::default(),
            balance: 1.0,
            peak: 0.0,
        }
    }
}

impl Band {
    fn track(&mut self, input: f64, coefficients: Coefficients, release: f64) -> f64 {
        let filtered = self.filter.bandpass(input, coefficients);
        self.filter.bound::<64>();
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
    fn rebalance(&mut self, chase: f64) {
        let [bass, mid, high] = self.bands.each_ref().map(|band| band.peak);
        let disparity = (bass - mid)
            .abs()
            .max((bass - high).abs())
            .max((mid - high).abs());
        self.quickness *= 1.0 - chase;
        self.quickness += (1.0 + disparity) * 0.0001 * chase;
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
        let pull = self.quickness * 0.001;
        for band in &mut self.bands {
            band.balance += if band.balance > 0.6180339887498949 {
                -pull
            } else {
                pull
            };
        }
    }

    fn process(&mut self, input: f64, tuning: [Coefficients; 3], chase: f64) -> f64 {
        let [bass, mid, high] =
            std::array::from_fn(|i| self.bands[i].track(input, tuning[i], self.quickness));
        self.rebalance(chase);
        bass + mid + high
    }
}

#[derive(Debug, Default)]
struct State {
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
        let &[
            control_narrow,
            control_medium,
            control_wide,
            control_resonan,
            control_dry_wet,
        ] = params;
        let overallscale = math::scale(sample_rate);
        let chase: f64 = 5e-05 / overallscale;
        let exponent = 3.0 * overallscale.cbrt();
        let q = f64::from(control_resonan).powf(3.0) * 8.0 + 0.33;
        let tune = |control: f32, resonance| {
            let frequency = (f64::from(control).powf(exponent) * 0.42).max(0.0001);
            Coefficients::tune::<Bandpass>(frequency, resonance)
        };
        let tuning = [
            tune(control_narrow, q),
            tune(control_medium, q / 2.0),
            tune(control_wide, q / 4.0),
        ];
        let volume_compensation = q.sqrt();
        let wet = f64::from(control_dry_wet);

        for (l, r) in left.iter_mut().zip(right) {
            // The dry blend uses the original samples before denormal protection.
            let dry = [*l, *r];
            let input = self.noise.input(*l, *r);
            let output = std::array::from_fn(|ch| {
                self.channels[ch].process(input[ch], tuning, chase) * volume_compensation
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
        channel.rebalance(0.0);
        let [bass, mid, high] = channel.bands.each_ref().map(|band| band.balance);
        assert!(bass < mid && mid < high);
    }
}
