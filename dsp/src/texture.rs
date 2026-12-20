//! Signal-controlled noise synthesis for Texturize and its mid/side variant.

#[derive(Debug)]
pub struct Settings {
    brightness: f64,
    dynamics: f64,
    wet: f64,
}

impl Settings {
    pub fn new([brightness, dynamics, wet]: [f32; 3], rate: f64) -> Self {
        Self {
            brightness: (f64::from(brightness).powf(2.0) * 4.0 + 0.71) / crate::math::scale(rate),
            dynamics: f64::from(dynamics).powf(2.0),
            wet: f64::from(wet).powf(5.0),
        }
    }

    fn shape(&self, x: f64) -> f64 {
        let amount = self.dynamics;
        let x = x.clamp(-1.0, 1.0);
        if amount < 0.4999 {
            x * amount * 2.0 + x.sin() * (1.0 - amount * 2.0)
        } else if amount > 0.5001 {
            x.asin() * (amount * 2.0 - 1.0) + x * (1.0 - (amount * 2.0 - 1.0))
        } else {
            x
        }
    }
}

#[derive(Debug)]
pub struct Channel {
    silent: bool,
    positive: bool,
    crossing_floor: f64,
    add: bool,
    walk: f64,
    last: f64,
    filtered: f64,
    previous: f64,
}

impl Default for Channel {
    fn default() -> Self {
        Self {
            silent: false,
            positive: false,
            crossing_floor: 0.,
            add: true,
            walk: 0.0,
            last: 0.0,
            filtered: 0.0,
            previous: 0.0,
        }
    }
}

impl Channel {
    fn advance(&mut self, x: f64, seed: u32) {
        // At a falling zero crossing start the next pair toward zero.
        // True zeros can reconstruct on either side of zero. A one-tick
        // difference changes the subsequent random walk. Classify values
        // within one 16-bit step of the preceding magnitude as zero.
        let negative = x < -self.crossing_floor;
        self.crossing_floor = x.abs() / 32768.;
        if negative && self.positive {
            self.add = self.walk < 0.0;
        }
        self.positive = !negative;
        let random = f64::from(seed) / crate::noise::UINT_MAX;
        if self.add {
            self.walk += random;
        } else {
            self.walk -= random;
        }
        self.add = !self.add;
    }

    /// Detect silence on the original signal, before denormal noise is
    /// added. The random walk and dry mix still use the protected sample.
    pub fn process(&mut self, source: f64, dry: f64, seed: u32, settings: &Settings) -> f64 {
        self.advance(dry, seed);
        let sample = settings.shape(dry);
        let slew = ((sample - self.last).abs() * settings.brightness).min(1.0);
        self.last = sample * (0.86 - settings.dynamics * 0.125);
        // A single zero crossing still drives the original slew response.
        // On sustained silence both stages would hold the last noise value.
        let silent = source.abs() < crate::noise::DENORMAL_THRESHOLD;
        if self.silent && silent {
            self.filtered = crate::math::release(self.filtered);
            self.previous = crate::math::release(self.previous);
        } else {
            let noise = (self.walk * (0.2 - settings.dynamics * 0.125) * sample.abs()).sin();
            let amount = slew * 2.472;
            let amount = (amount * amount).min(1.0);
            self.filtered = self.filtered * (1.0 - amount) + noise * amount;
            self.previous = self.filtered * slew + self.previous * (1.0 - slew);
        }
        self.silent = silent;
        self.previous * settings.wet + dry * (1.0 - settings.wet)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_sustained_silence_releases_both_histories() {
        let mut channel = Channel {
            filtered: -0.25,
            previous: 0.75,
            ..Channel::default()
        };
        let settings = Settings::new([0.5; 3], 44_100.0);
        // An isolated zero and a very quiet signal both keep the original
        // response. Denormal protection can make a true zero look louder.
        for input in [0.0, 1e-12, 0.0] {
            channel.process(input, crate::noise::denormal(input, 42), 42, &settings);
        }
        assert!((channel.previous - 0.75).abs() < 1e-9);
        let previous = channel.previous;
        let filtered = channel.filtered;
        channel.process(
            0.0,
            crate::noise::denormal(0.0, u32::MAX),
            u32::MAX,
            &settings,
        );
        assert_eq!(channel.previous, crate::math::release(previous));
        assert_eq!(channel.filtered, crate::math::release(filtered));
    }
}
