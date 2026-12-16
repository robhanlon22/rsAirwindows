//! kBeyond · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    reverb::{Diffusion, Early, render::PredelayedRoom},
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

const LATE: [[usize; 6]; 6] = [
    [2, 3, 536, 190, 504, 609],
    [8, 574, 558, 516, 12, 13],
    [488, 560, 416, 585, 18, 19],
    [495, 21, 30, 578, 104, 487],
    [157, 27, 280, 360, 452, 31],
    [537, 291, 34, 483, 28, 542],
];
const EARLY: [[usize; 3]; 3] = [[250, 1174, 305], [1267, 1240, 1387], [1461, 1448, 1564]];

// Only the previous 47 frames are read by the original 32,768-frame delay.
const HISTORY: usize = 48;
struct State {
    room: PredelayedRoom,
    filter: Sinc,
}

struct Sinc {
    history: [[f64; 2]; HISTORY],
    position: usize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            room: PredelayedRoom::new(Early::fixed(EARLY, Diffusion::Difference), LATE),
            filter: Sinc {
                history: [[0.0; 2]; HISTORY],
                position: 0,
            },
        }
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.room.reset();
        self.filter.history.fill([0.0; 2]);
        self.filter.position = 0;
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let frequency = (f64::from(params[2]) * std::f64::consts::FRAC_PI_2).max(0.5);
        let taps = Sinc::coefficients(frequency);
        let gain = frequency.sqrt();
        self.room.render(
            precision,
            sample_rate,
            params,
            0.125,
            [left, right],
            |early| self.filter.process(early, &taps, gain),
        );
    }
}

impl Sinc {
    fn coefficients(frequency: f64) -> [f64; HISTORY - 1] {
        std::array::from_fn(|i| {
            let x = (i as f64 - 23.0) * frequency;
            if x == 0.0 { 1.0 } else { x.sin() / x }
        })
    }

    fn process(&mut self, early: [f64; 2], taps: &[f64; HISTORY - 1], gain: f64) -> [f64; 2] {
        self.history[self.position] = early;
        let mut filtered = [0.0; 2];
        for (i, weight) in taps.iter().enumerate() {
            let [l, r] = self.history[(self.position + i + 1) % HISTORY];
            filtered[0] += l * weight;
            filtered[1] += r * weight;
        }
        self.position = (self.position + HISTORY - 1) % HISTORY;
        filtered.map(|x| x * 0.25 * gain)
    }
}
