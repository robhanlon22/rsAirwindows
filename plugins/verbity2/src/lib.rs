//! Verbity2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision, math, noise, resample,
    reverb::{
        StereoDelay, diffuse_five,
        verbity::{Lowpass, Return},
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

const LENGTHS: [[usize; 5]; 5] = [
    [5003, 4349, 3323, 2141, 677],
    [4951, 4157, 2791, 1811, 643],
    [4919, 3929, 2767, 1733, 439],
    [4799, 3529, 2389, 1171, 349],
    [4751, 3329, 2347, 787, 281],
];

// The folded return x * (1 - |x|) begins amplifying its input beyond
// |x| = 2. Bound it there to avoid quadratic growth around the loop.
fn damped_feedback(sample: f64, regen: f64) -> f64 {
    (sample * (regen * (1.0 - (sample * regen).abs()))).clamp(-2.0, 2.0)
}

#[derive(Debug)]
struct Room {
    delays: [[StereoDelay; 5]; 5],
    feedback: [[Return; 5]; 2],
}

impl Default for Room {
    fn default() -> Self {
        Self {
            delays: LENGTHS.map(|row| row.map(StereoDelay::new)),
            feedback: Default::default(),
        }
    }
}

impl Room {
    fn reset(&mut self) {
        for delay in self.delays.iter_mut().flatten() {
            delay.reset();
        }
        self.feedback = Default::default();
    }

    fn process(
        &mut self,
        input: Frame,
        lengths: &[[usize; 5]; 5],
        regen: f64,
        interpolate: Frame,
    ) -> Frame {
        let mut lanes: [[f64; 5]; 2] = array::from_fn(|ch| {
            array::from_fn(|i| {
                let returned = self.feedback[ch][i].smooth(interpolate[ch]);
                input[ch] + damped_feedback(returned, regen)
            })
        });

        // Diffuse between stages. Keep the final taps for the wet mix.
        for (row, stage) in self.delays.iter_mut().enumerate() {
            if row != 0 {
                lanes = lanes.map(diffuse_five);
            }
            for (i, delay) in stage.iter_mut().enumerate() {
                [lanes[0][i], lanes[1][i]] =
                    delay.push([lanes[0][i], lanes[1][i]], lengths[row][i]);
            }
        }
        // Only return paths A, C and E cross to the opposite channel.
        let reflected = lanes.map(diffuse_five);
        for (ch, feedback) in self.feedback.iter_mut().enumerate() {
            for (i, line) in feedback.iter_mut().enumerate() {
                let source = if i % 2 == 0 { 1 - ch } else { ch };
                line.reflect(reflected[source][i]);
            }
        }
        lanes.map(|[a, b, c, d, e]| (a + b + c + d + e) * 0.0016)
    }
}

#[derive(Debug, Default)]
struct State {
    input: Lowpass,
    room: Room,
    interpolation: resample::Interpolator,
    output: Lowpass,
    noise: noise::Stereo,
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.input = Lowpass::default();
        self.room.reset();
        self.interpolation = resample::Interpolator::default();
        self.output = Lowpass::default();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [room_size, sustain, mulch, wetness] = *params;
        let scale = math::scale(sample_rate);
        self.interpolation.configure(scale);
        let size = f64::from(room_size).powf(2.0) * 0.9 + 0.1;
        let regen = (1.0 - (1.0 - f64::from(sustain)).powf(3.0)) * 0.00032;
        let mulch = f64::from(mulch);
        let lowpass = (1.0 - mulch * 0.75) / scale.sqrt();
        let highpass = (0.007 + mulch * 0.022) / scale.sqrt();
        let depth = 0.07 + mulch * 0.4;
        let lengths = LENGTHS.map(|row| row.map(|x| (x as f64 * size) as usize));
        let mix = airwindows_dsp::math::WetDry::new(wetness);

        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let low = self.input.process(dry, highpass);
            let input = array::from_fn(|ch| dry[ch] - low[ch]);
            if self.interpolation.advance() {
                let interpolate = [self.noise.left, self.noise.right]
                    .map(|seed| depth + depth * (f64::from(seed) / noise::UINT_MAX));
                let wet = self.room.process(input, &lengths, regen, interpolate);
                self.interpolation.push(wet);
            }
            let output = self.output.process(self.interpolation.frame(), lowpass);
            [*l, *r] = self.noise.output(mix.mix(output, dry), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Room;

    #[test]
    fn five_stages_cross_only_alternating_feedback_paths() {
        let mut room = Room::default();
        let lengths = [[1; 5]; 5];
        let mut input = [1.0, 0.0];
        for _ in 0..5 {
            let output = room.process(input, &lengths, 0.0, [0.0; 2]);
            assert_eq!(output, [0.0; 2]);
            input = [0.0; 2];
        }
        let output = room.process(input, &lengths, 0.0, [0.0; 2]);
        assert_eq!(output, [5.0, 0.0]);
        let [left, right] = room
            .feedback
            .map(|row| row.map(|mut line| line.smooth(0.0)));
        assert_eq!(left, [0.0, -3125.0, 0.0, -3125.0, 0.0]);
        assert_eq!(right, [-3125.0, 0.0, -3125.0, 0.0, -3125.0]);
    }
}
