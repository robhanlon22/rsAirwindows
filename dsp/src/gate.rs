//! Gatelope and its always-dithered Gatelinked edition.
use crate::{Kernel, Precision, noise};

#[derive(Debug, Clone, Copy, Default)]
struct Band {
    low: f64,
    high: f64,
}
impl Band {
    fn process(&mut self, x: f64, treble: f64, bass: f64) -> f64 {
        self.low = if treble >= 1.0 {
            x
        } else {
            self.low * (1.0 - treble) + x * treble
        };
        self.high = if bass > 0.0 {
            self.high * (1.0 - bass) + x * bass
        } else {
            0.0
        };
        if treble > bass {
            self.low - self.high
        } else {
            0.0
        }
    }
}
pub type Gatelope = Gate<false>;
pub type Linked = Gate<true>;
#[derive(Debug)]
pub struct Gate<const ALWAYS_DITHER: bool> {
    filters: [[Band; 2]; 2],
    lane: usize,
    treble: f64,
    bass: f64,
    noise: noise::Stereo,
}
impl<const ALWAYS_DITHER: bool> Default for Gate<ALWAYS_DITHER> {
    fn default() -> Self {
        Self {
            filters: Default::default(),
            lane: 0,
            treble: 1.0,
            bass: 0.0,
            noise: Default::default(),
        }
    }
}
#[derive(Debug)]
struct Settings {
    threshold: f64,
    attack: f64,
    treble_decay: f64,
    bass_decay: f64,
    wet: f64,
}
impl Settings {
    fn new([threshold, treble, bass, attack, wet]: [f32; 5], rate: f64) -> Self {
        let scale = crate::math::scale(rate);
        Self {
            threshold: f64::from(threshold).powf(2.0),
            attack: (f64::from(attack).powf(3.0) * 3.0 + 0.003) / scale,
            treble_decay: (1.0 - f64::from(treble)).powf(2.0) / 4196.0 / scale + 1.0,
            bass_decay: (1.0 - f64::from(bass)).powf(2.0) / 8192.0 / scale + 1.0,
            wet: f64::from(wet),
        }
    }
}
impl<const ALWAYS_DITHER: bool> Gate<ALWAYS_DITHER> {
    fn follow(&mut self, dry: [f64; 2], s: &Settings) {
        let peak = dry[0].abs().max(dry[1].abs());
        if peak > s.threshold {
            let attack = (s.attack - peak * s.attack * 0.5).max(0.0);
            self.treble = (self.treble + attack).min(2.0);
            self.bass = (self.bass - attack - attack).max(0.0);
            self.filters = [dry.map(|low| Band { low, high: 0.0 }); 2];
        } else {
            self.treble = (self.treble - self.bass) / s.treble_decay + self.bass;
            self.bass = (self.bass - self.treble) / s.bass_decay + self.treble;
        }
        self.bass = self.bass.min(1.0);
    }
}
impl<const ALWAYS_DITHER: bool> Kernel<5> for Gate<ALWAYS_DITHER> {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let s = Settings::new(*params, rate);
        let precision = if ALWAYS_DITHER {
            Precision::Single
        } else {
            precision
        };
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            self.follow(dry, &s);
            let lane = &mut self.filters[self.lane];
            self.lane ^= 1;
            let wet = std::array::from_fn(|i| {
                let gated = lane[i].process(dry[i], self.treble, self.bass);
                (1.0 - s.wet) * dry[i] + s.wet * gated
            });
            [*l, *r] = self.noise.output(wet, precision);
        }
    }
}
