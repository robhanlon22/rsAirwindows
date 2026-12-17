//! kCathedral · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    linked::curve::Follower,
    math, noise,
    pear::Pole,
    resample,
    reverb::{
        Banks, Delay, Diffusion, Early, delay_banks, diffuse_five,
        hall::{CathedralInput, Row},
        render::Average,
        reset_banks,
    },
};
use std::array;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

type Frame = [f64; 2];

const EARLY: [[usize; 3]; 3] = [[437, 284, 754], [1538, 59, 1829], [37, 3304, 200]];
const LATE: [[usize; 5]; 5] = [
    [253, 1395, 248, 284, 952],
    [430, 1253, 889, 798, 397],
    [1166, 250, 38, 1389, 1103],
    [50, 1317, 40, 1393, 325],
    [11, 265, 1339, 315, 753],
];

#[derive(Default)]
struct Channel {
    feedback: Row,
    filters: [[Pole; 8]; 3],
    previous: [f64; 4],
}

impl Channel {
    fn tail(&mut self, stages: &mut [[Delay; 5]; 5], input: f64) -> Row {
        let mut row = self.feedback.map(|tap| input + tap * 0.000293);
        for (stage, delays) in stages.iter_mut().enumerate() {
            if stage > 0 {
                row = diffuse_five(row);
            }
            for (sample, delay) in row.iter_mut().zip(delays) {
                *sample = delay.process(*sample);
            }
            // Lane one has eight Pear poles in each of the first three
            // stages. Lane two gets a two-sample average in the last four.
            if let Some(filters) = self.filters.get_mut(stage) {
                let frequency = [0.304, 0.566, 0.416][stage];
                for pole in filters {
                    row[0] = pole.process(row[0], frequency);
                }
            }
            if stage > 0 {
                let previous = std::mem::replace(&mut self.previous[stage - 1], row[1]);
                row[1] = (row[1] + previous) * 0.5;
            }
        }
        row
    }
}

struct State {
    input: CathedralInput,
    early: Early,
    late: Banks<5>,
    channels: [Channel; 2],
    gain: [Follower<1>; 2],
    excitation: Average,
    return_path: Average,
    interpolation: resample::Interpolator,
    tail: Average,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            input: CathedralInput::new(3275),
            early: Early::fixed(EARLY, Diffusion::Difference),
            late: delay_banks(LATE),
            channels: Default::default(),
            gain: Default::default(),
            excitation: Default::default(),
            return_path: Default::default(),
            interpolation: Default::default(),
            tail: Default::default(),
            noise: Default::default(),
        }
    }
}

impl State {
    fn reflect(&mut self, input: Frame) -> Frame {
        let (early, late) = self.input.split(self.excitation.process(input), 0.0026856);
        let reflections = self.early.sum(early);
        let taps: [Row; 2] =
            array::from_fn(|ch| self.channels[ch].tail(&mut self.late[ch], late[ch]));
        // The first two lanes cross channels. The last three feed themselves.
        let [mut left, mut right] = taps.map(diffuse_five);
        left[..2].swap_with_slice(&mut right[..2]);
        self.channels[0].feedback = left;
        self.channels[1].feedback = right;
        let room = array::from_fn(|ch| {
            let [a, b, c, d, e] = taps[ch];
            let output = (a + b + c + d + e) * 0.0016 + reflections[ch] * 0.2;
            self.gain[ch].room_return(output, 0.25, input)
        });
        self.return_path.process(room)
    }
}

fn expand(sample: f64) -> f64 {
    let value = (sample * 0.25).clamp(-2.8, 2.8);
    if value > 0.0 {
        value * 2.0 / (2.8274333882308 - value)
    } else {
        -(value * -2.0) / (2.8274333882308 + value)
    }
}

impl Kernel<1> for State {
    fn reset(&mut self) {
        self.input.reset();
        self.early.reset();
        reset_banks(&mut self.late);
        self.channels = Default::default();
        self.gain = Default::default();
        self.excitation = Default::default();
        self.return_path = Default::default();
        self.interpolation = Default::default();
        self.tail = Default::default();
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
        let mix = airwindows_dsp::math::WetDry::new(wetness);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if self.interpolation.advance() {
                let output = self.reflect(dry);
                self.interpolation.push(output);
            }
            let wet = self.interpolation.frame().map(expand);
            let wet = self.tail.smooth_interpolated(wet, period);
            [*l, *r] = self.noise.output(mix.mix(wet, dry), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_tail_does_not_swell_during_gain_recovery() {
        let mut state = State::default();
        for impulse_amplitude in [128., 192.] {
            state.reset();
            for block in 0..862 {
                let mut left = [0.; 1024];
                if block == 0 {
                    left[0] = impulse_amplitude;
                }
                let mut right = left;
                state.render(Precision::Double, 44100., &[1.], &mut left, &mut right);
                if block >= 8 {
                    assert!(
                        left.iter().chain(&right).all(|x| x.abs() < 0.02),
                        "block {block}"
                    );
                }
            }
            // Verify both independent detectors have recovered.
            for gain in &mut state.gain {
                assert_eq!(gain.room_return(0.01, 0.25, [0.; 2]), 0.01);
            }
        }
    }
}
