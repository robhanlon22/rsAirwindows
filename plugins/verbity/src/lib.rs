//! Verbity · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, math, noise,
    resample::WetClock,
    reverb::{
        RoomTap,
        four::diffuse,
        verbity::{Lowpass, Return},
    },
};
use std::array;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

type Frame = [f64; 2];

// In signal order the three rows are I–L, A–D and E–H.
const LENGTHS: [[usize; 4]; 3] = [
    [3407, 1823, 859, 331],
    [4801, 2909, 1153, 461],
    [7607, 4217, 2269, 1597],
];
const MAX_SIZE: f64 = 1.77 + 0.1;

#[derive(Debug)]
struct Room {
    delays: [[RoomTap; 4]; 3],
    feedback: [[Return; 4]; 2],
    thunder: Frame,
}

impl Default for Room {
    fn default() -> Self {
        Self {
            delays: LENGTHS
                .map(|row| row.map(|length| RoomTap::new((length as f64 * MAX_SIZE) as usize))),
            feedback: Default::default(),
            thunder: [0.0; 2],
        }
    }
}

impl Room {
    fn reset(&mut self) {
        for delay in self.delays.iter_mut().flatten() {
            delay.reset();
        }
        self.feedback = Default::default();
        self.thunder = [0.0; 2];
    }

    fn process(
        &mut self,
        input: Frame,
        lengths: &[[usize; 4]; 3],
        regen: f64,
        interpolate: f64,
        thunder: f64,
    ) -> Frame {
        let mut lanes: [[f64; 4]; 2] = array::from_fn(|ch| {
            let mut returns: [f64; 4] =
                array::from_fn(|i| self.feedback[ch][i].smooth(interpolate));
            self.thunder[ch] = self.thunder[ch] * 0.99 - returns[0] * thunder;
            returns[0] += self.thunder[ch];
            returns.map(|x| input[ch] + x * regen)
        });

        // Diffuse between stages. Keep the final taps for the wet mix.
        for (row, stage) in self.delays.iter_mut().enumerate() {
            if row != 0 {
                lanes = lanes.map(diffuse);
            }
            for (i, delay) in stage.iter_mut().enumerate() {
                [lanes[0][i], lanes[1][i]] =
                    delay.push([lanes[0][i], lanes[1][i]], lengths[row][i]);
            }
        }
        for (feedback, values) in self.feedback.iter_mut().zip(lanes.map(diffuse)) {
            for (line, sample) in feedback.iter_mut().zip(values) {
                line.reflect(sample);
            }
        }
        lanes.map(|[a, b, c, d]| (a + b + c + d) / 8.0)
    }
}

#[derive(Debug, Default)]
struct State {
    input: Lowpass,
    room: Room,
    interpolation: WetClock,
    blend: airwindows_dsp::ramp::Controls<2>,
    output: Lowpass,
    noise: noise::Stereo,
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.input = Lowpass::default();
        self.room.reset();
        self.interpolation = WetClock::default();
        self.blend = Default::default();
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
        let size = f64::from(params[0]) * 1.77 + 0.1;
        let lengths = LENGTHS.map(|row| row.map(|x| (x as f64 * size) as usize));
        let [_, longness, darkness, wetness] = *params;
        let regen = 0.0625 + f64::from(longness) * 0.03125;
        let darkness = f64::from(darkness);
        let lowpass = 1.0 - darkness.powf(2.0);
        let interpolate = darkness.powf(2.0) * 0.6180339887498949;
        let thunder = (0.3 - f64::from(longness) * 0.22) * darkness * 0.1;

        let mix = math::WetDry::new(wetness);

        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if let Some(send) = self.interpolation.input(dry, sample_rate) {
                let input = self.input.process(send, lowpass);
                let wet = self
                    .room
                    .process(input, &lengths, regen, interpolate, thunder);
                self.interpolation.push(self.output.process(wet, lowpass));
            }
            let output = self.interpolation.smooth();
            [*l, *r] = self.noise.output(
                mix.ramped(&mut self.blend, sample_rate).mix(output, dry),
                precision,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Room;

    #[test]
    fn three_stages_keep_the_feedback_on_its_input_channel() {
        let mut room = Room::default();
        let lengths = [[1; 4]; 3];
        let mut input = [1.0, 0.0];
        for _ in 0..3 {
            let output = room.process(input, &lengths, 0.0, 0.0, 0.0);
            assert_eq!(output, [0.0; 2]);
            input = [0.0; 2];
        }
        let output = room.process(input, &lengths, 0.0, 0.0, 0.0);
        assert_eq!(output, [2.0, 0.0]);
        let [left, right] = room
            .feedback
            .map(|row| row.map(|mut line| line.smooth(0.0)));
        assert_eq!(left, [-8.0; 4]);
        assert_eq!(right, [0.0; 4]);
    }
}
