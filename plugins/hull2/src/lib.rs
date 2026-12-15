//! Hull2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, buffer, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Hull2",
    "rshulm",
    &[
        Parameter::new("Treble", 0.5),
        Parameter::new("Mid", 0.5),
        Parameter::new("Bass", 0.5),
    ],
);

#[derive(Debug)]
struct State {
    hull_l: Box<[f64]>,
    hull_r: Box<[f64]>,
    hullp: i32,
    hullb_l: [f64; 5],
    hullb_r: [f64; 5],
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            hull_l: buffer(old.as_deref_mut().map(|s| &mut s.hull_l), 0.0, 225),
            hull_r: buffer(old.map(|s| &mut s.hull_r), 0.0, 225),
            hullp: 1,
            hullb_l: [0.0; 5],
            hullb_r: [0.0; 5],
            noise: noise::Stereo::default(),
        }
    }
}

fn split(history: &mut [f64], position: usize, input: f64, length: usize) -> f64 {
    let weight = 2.0 / length as f64;
    let mut mid = input;
    for offset in [0, 20, 40] {
        let start = position + offset;
        history[start] = mid;
        history[start + 60] = mid;
        let (recent, older) = history[start..start + length].split_at(length / 2);
        mid = 0.0;
        for &sample in recent.iter() {
            mid += sample * weight;
        }
        mid += mid * 0.125;
        for &sample in older.iter() {
            mid -= sample * 0.125 * weight;
        }
    }
    mid
}

fn bass_band(history: &mut [f64], mut input: f64, amount: f64) -> f64 {
    for stage in &mut history[..3] {
        *stage = *stage * (1.0 - amount) + input * amount;
        if stage.abs() < 1.18e-37 {
            *stage = 0.0;
        }
        input = *stage;
    }
    input
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [treble, mid, bass] = params.map(|x| f64::from(x) * 2.0);
        let cycle = math::scale(sample_rate).floor().clamp(1.0, 4.0);
        let amount = 0.125 / cycle;
        let length = 4 * cycle as usize;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            self.hullp = (self.hullp - 1).rem_euclid(60);
            let mut lines = [&mut self.hull_l, &mut self.hull_r];
            let mut filters = [&mut self.hullb_l, &mut self.hullb_r];
            let frame = std::array::from_fn(|ch| {
                let body = split(lines[ch], self.hullp as usize, dry[ch], length);
                let low = bass_band(filters[ch], body, amount);
                low * bass + (body - low) * mid + (dry[ch] - body) * treble
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
