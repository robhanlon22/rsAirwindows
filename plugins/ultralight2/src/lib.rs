//! Ultralight2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision,
    distance::{Depth, Distance},
    noise,
    reverb::ultralight::{Predelay, Room, delay_lengths},
};
use std::array;

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Ultralight2",
    "rsutl2",
    &[
        Parameter::new("Damping", 0.65).curve(|x| (x * 9.99).trunc()),
        Parameter::new("UnSolid", 0.75).curve(|x| (x * 4.99).trunc()),
        Parameter::new("UnReflc", 0.75).curve(|x| (x * 4.99).trunc()),
        Parameter::new("Predlay", 0.54).curve(|x| (x * 998.0).trunc()),
        Parameter::new("Dry/Wet", 0.5),
        Parameter::new("Distnce", 0.0),
    ],
);

const LENGTHS: [[usize; 4]; 4] = [
    [1317, 40, 71, 74],
    [2139, 65, 350, 2025],
    [654, 686, 384, 257],
    [1743, 1764, 217, 1751],
];

struct State {
    predelay: Predelay<2>,
    room: Room,
    distance: Distance,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            predelay: Predelay::default(),
            room: Room::new(LENGTHS),
            distance: Distance::default(),
            noise: noise::Stereo::default(),
        }
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.predelay.reset();
        self.room.reset();
        self.distance = Distance::default();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [damping, solid, reflect, predelay, wet, distance] = *params;
        let step = 1.0 / ((1.0_f32 / 48_000.0) * sample_rate as f32);
        let bypass_predelay = if precision.is_single() {
            predelay * 998.0 < 1.0
        } else {
            f64::from(predelay) * 998.0 < 1.0
        };
        let lengths = delay_lengths(predelay);
        let damping = (damping * 9.99) as usize;
        let decay = 0.0625 - damping as f32 * 0.003_125;
        let solid = (solid * 4.99) as usize;
        let reflect = (reflect * 4.99) as usize;
        let depth = Depth::new(distance);
        for (l, r) in left.iter_mut().zip(right) {
            if self.distance.advance(step) {
                // This version uses float audio even on the double host path.
                let dry = self
                    .noise
                    .float_history_input(f64::from(*l as f32), f64::from(*r as f32))
                    .map(|x| x as f32);
                // Bypass changes the output tap but keeps both histories live.
                let predelayed = self.predelay.process(dry, lengths);
                let source = if bypass_predelay { dry } else { predelayed };
                let sum = self.room.process(source, decay, 0);
                self.room.damp_lows(4 - solid..4, 0.25, 0.125);
                self.room.damp_highs(0..reflect);
                let tail = if damping == 0 {
                    source
                } else {
                    sum.map(|x| x * 0.0625)
                };
                let mixed = array::from_fn(|ch| tail[ch] * wet + dry[ch] * (1.0 - wet));
                self.distance.push_f32(mixed, &depth);
            }
            // Both paths advance the seeds without dither.
            noise::xorshift(&mut self.noise.left);
            noise::xorshift(&mut self.noise.right);
            noise::decorrelate(self.noise.left, &mut self.noise.right);
            [*l, *r] = self.distance.frame();
        }
    }
}
