//! Hull2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, math, noise};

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
        Self {
            hull_l: vec![0.0; 225].into_boxed_slice(),
            hull_r: vec![0.0; 225].into_boxed_slice(),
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
        for &sample in recent {
            mid += sample * weight;
        }
        mid += mid * 0.125;
        for &sample in older {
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
        self.hull_l.fill(0.0);
        self.hull_r.fill(0.0);
        self.hullp = 1;
        self.hullb_l = [0.0; 5];
        self.hullb_r = [0.0; 5];
        self.noise = noise::Stereo::default();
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
