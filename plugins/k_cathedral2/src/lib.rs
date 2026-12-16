//! kCathedral2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision, math, noise,
    pear::Pole,
    resample,
    reverb::{
        Banks, Delay, delay_banks, diffuse_five, four,
        hall::{Bass, CathedralInput, Row, Vibrato},
        reset_banks,
    },
};
use std::array;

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

type Frame = [f64; 2];
const PEAR: f64 = 0.388;

const EARLY: [[usize; 4]; 4] = [
    [78, 760, 982, 528],
    [445, 1128, 130, 708],
    [22, 2144, 354, 1169],
    [11, 2782, 58, 1515],
];
const LATE: [[usize; 5]; 5] = [
    [871, 1037, 1205, 297, 467],
    [884, 173, 1456, 799, 361],
    [1432, 338, 186, 1408, 1014],
    [23, 807, 501, 1468, 1102],
    [11, 1119, 1315, 94, 1270],
];

fn early_reflections(stages: &mut [[Delay; 4]; 4], input: f64) -> f64 {
    let mut row = [input; 4];
    for (stage, delays) in stages.iter_mut().enumerate() {
        if stage > 0 {
            row = four::diffuse(row);
        }
        for (sample, delay) in row.iter_mut().zip(delays) {
            *sample = delay.fixed_allpass(*sample, 0.6180339887498949);
        }
    }
    let [a, b, c, d] = row;
    -(a + b + c + d) / 8.0
}

struct Channel {
    vibrato: Vibrato,
    feedback: Row,
    filters: [[Pole; 2]; 5],
    bass: Bass,
    output: Pole,
}

impl Channel {
    fn new(phase: f64) -> Self {
        Self {
            vibrato: Vibrato::new(phase),
            feedback: Row::default(),
            filters: Default::default(),
            bass: Default::default(),
            output: Default::default(),
        }
    }

    fn tail(
        &mut self,
        stages: &mut [[Delay; 5]; 5],
        input: f64,
        vibrato_lane: usize,
        seed: u32,
    ) -> Row {
        let mut row = self.feedback.map(|tap| input + tap * 0.000285);
        for (stage, delays) in stages.iter_mut().enumerate() {
            if stage > 0 {
                row = diffuse_five(row);
            }
            for (lane, (sample, delay)) in row.iter_mut().zip(delays).enumerate() {
                *sample = if stage == 4 && lane == vibrato_lane {
                    self.vibrato.allpass(delay, *sample, seed)
                } else {
                    delay.process(*sample)
                };
            }
        }
        row
    }

    fn damp_feedback(&mut self, returns: Row) {
        // The crossover goes through one pole. Each other return passes
        // through two poles (the original interleaved offsets 0 and 4).
        for (i, sample) in returns.into_iter().enumerate() {
            let filtered = self.filters[i][0].process(sample, PEAR);
            self.feedback[i] = if i == 0 {
                filtered
            } else {
                self.filters[i][1].process(filtered, PEAR)
            };
        }
    }
}

fn channels() -> [Channel; 2] {
    [Channel::new(0.0), Channel::new(std::f64::consts::FRAC_PI_4)]
}

struct State {
    input: CathedralInput,
    early: Banks<4>,
    late: Banks<5>,
    channels: [Channel; 2],
    interpolation: resample::Interpolator,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            input: CathedralInput::new(11000),
            early: delay_banks(EARLY),
            late: delay_banks(LATE),
            channels: channels(),
            interpolation: Default::default(),
            noise: Default::default(),
        }
    }
}

impl State {
    fn reflect(&mut self, input: Frame) -> Frame {
        let (early, late) = self.input.split(input, 0.00187);
        let seeds = [self.noise.left, self.noise.right];
        // Line U is first in the left final row and last in the right column.
        let taps: [Row; 2] = array::from_fn(|ch| {
            self.channels[ch].tail(&mut self.late[ch], late[ch], ch * 4, seeds[ch])
        });
        let [mut left, mut right] = taps.map(diffuse_five);
        std::mem::swap(&mut left[0], &mut right[0]);
        self.channels[0].damp_feedback(left);
        self.channels[1].damp_feedback(right);
        array::from_fn(|ch| {
            let [a, b, c, d, e] = taps[ch];
            let output = (a + b + c + d + e) * 0.0004;
            let bass = self.channels[ch].bass.extract(output * 0.00186) * 32.0;
            output + bass + early_reflections(&mut self.early[ch], early[ch]) * 0.25
        })
    }
}

impl Kernel<1> for State {
    fn reset(&mut self) {
        self.input.reset();
        reset_banks(&mut self.early);
        reset_banks(&mut self.late);
        self.channels = channels();
        self.interpolation = Default::default();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        &[wetness]: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let period = self.interpolation.configure(math::scale(sample_rate));
        let frequency = PEAR * 0.388 / f64::from(period);
        let mix = airwindows_dsp::math::WetDry::new(wetness);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if self.interpolation.advance() {
                let output = self.reflect(dry);
                self.interpolation.push(output);
            }
            let room = self.interpolation.frame();
            let wet = array::from_fn(|ch| self.channels[ch].output.process(room[ch], frequency));
            [*l, *r] = self.noise.output(mix.mix(wet, dry), precision);
        }
    }
}
