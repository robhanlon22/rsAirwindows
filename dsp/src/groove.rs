//! Shared mid/side bass filtering and two stages of slew limiting in
//! DubPlate and DubPlate2.
use crate::routing::{decode, sum_difference};

#[derive(Debug, Default)]
pub struct Cutter {
    side: crate::console::channel::Bass,
    side_tail: f64,
    mid: f64,
    edges: [Edge; 2],
}

#[derive(Debug)]
pub struct Settings {
    tap: crate::delay::FractionalTap,
    side: f64,
    tail: crate::math::Lowpass,
    mid: crate::math::Lowpass,
    slew: [f64; 2],
    blend: [f64; 2],
}
impl Settings {
    pub fn new(rate: f64, side: f64, mid: f64, slew: [f64; 2], blend: [f64; 2]) -> Self {
        let scale = crate::math::scale(rate);
        Self {
            tap: crate::delay::FractionalTap::new(2. * scale - 1.),
            side,
            tail: crate::math::Lowpass::new(side, rate),
            mid: crate::math::Lowpass::new(mid, rate),
            slew: slew.map(|a| a / scale),
            blend,
        }
    }
}

#[derive(Debug, Default)]
struct Edge {
    first: f64,
    second: f64,
}
impl Edge {
    fn limit(&mut self, input: f64, settings: &Settings) -> f64 {
        let [a, b] = settings.slew;
        let first = crate::slew::sinew(input, self.first, a, input);
        self.first = first.clamp(-1.0, 1.0);
        let mixed = input * 0.5 + self.first * 0.5;
        // The second detector reads the blend but keeps the first stage's
        // unclipped result when neither edge crosses its threshold.
        self.second = crate::slew::sinew(mixed, self.second, b, first).clamp(-1.0, 1.0);
        mixed * settings.blend[0] + self.second * settings.blend[1]
    }
}
impl Cutter {
    fn filter_bass(&mut self, input: [f64; 2], settings: &Settings) -> [f64; 2] {
        let [mid, side] = sum_difference(input);
        let cutoff = settings.side;
        let low = self.side.process_at(settings.tap, |low| {
            *low = *low * (1. - cutoff) + side * cutoff;
            *low
        });
        let tail = settings.tail.process(&mut self.side_tail, side - low);
        let side = side - (low + tail * 0.162).sin();
        let bias = settings.mid.process(&mut self.mid, mid);
        decode(mid - bias.sin(), side)
    }

    pub fn process(&mut self, input: [f64; 2], settings: &Settings) -> [f64; 2] {
        let frame = self.filter_bass(input, settings);
        std::array::from_fn(|i| self.edges[i].limit(frame[i], settings))
    }
}
