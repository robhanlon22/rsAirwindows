//! Shared mid/side bass filtering and two stages of slew limiting in
//! DubPlate and DubPlate2.
use crate::routing::{decode, sum_difference};

#[derive(Default)]
pub(crate) struct Cutter {
    side: [f64; 2],
    bank: usize,
    side_tail: f64,
    mid: f64,
    edges: [Edge; 2],
}

pub(crate) struct Settings {
    pub(crate) side: f64,
    pub(crate) mid: f64,
    pub(crate) slew: [f64; 2],
    pub(crate) blend: [f64; 2],
}

#[derive(Default)]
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
        let low = &mut self.side[self.bank];
        *low = *low * (1.0 - cutoff) + side * cutoff;
        self.bank ^= 1;
        self.side_tail = self.side_tail * (1.0 - cutoff) + (side - *low) * cutoff;
        let side = side - (*low + self.side_tail * 0.162).sin();
        self.mid = self.mid * (1.0 - settings.mid) + mid * settings.mid;
        decode(mid - self.mid.sin(), side)
    }

    pub(crate) fn process(&mut self, input: [f64; 2], settings: &Settings) -> [f64; 2] {
        let frame = self.filter_bass(input, settings);
        std::array::from_fn(|i| self.edges[i].limit(frame[i], settings))
    }
}
