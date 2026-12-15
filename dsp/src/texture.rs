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
    positive: bool,
    add: bool,
    walk: f64,
    last: f64,
    filtered: f64,
    previous: f64,
}

impl Default for Channel {
    fn default() -> Self {
        Self {
            positive: false,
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
        if x < 0.0 && self.positive {
            self.add = self.walk < 0.0;
        }
        self.positive = x >= 0.0;
        let random = f64::from(seed) / crate::noise::UINT_MAX;
        if self.add {
            self.walk += random;
        } else {
            self.walk -= random;
        }
        self.add = !self.add;
    }

    pub fn process(&mut self, dry: f64, seed: u32, settings: &Settings) -> f64 {
        self.advance(dry, seed);
        let sample = settings.shape(dry);
        let noise = (self.walk * (0.2 - settings.dynamics * 0.125) * sample.abs()).sin();
        let slew = ((sample - self.last).abs() * settings.brightness).min(1.0);
        self.last = sample * (0.86 - settings.dynamics * 0.125);
        let amount = slew * 2.472;
        let amount = (amount * amount).min(1.0);
        self.filtered = self.filtered * (1.0 - amount) + noise * amount;
        self.previous = self.filtered * slew + self.previous * (1.0 - slew);
        self.previous * settings.wet + dry * (1.0 - settings.wet)
    }
}
