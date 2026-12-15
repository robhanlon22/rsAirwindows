//! VerbTiny and VerbThic blend a cross-fed tank with a dual-mono tank.
use super::{
    Banks, PhaseReset, delay_banks,
    four::{diffuse, reflections},
    render::Accumulator,
    reset_banks,
};
use crate::{Kernel, Precision};
use std::array;

pub trait Profile: Send {
    const LENGTHS: [[usize; 4]; 4];

    fn gain(_precision: Precision) -> f64 {
        0.5
    }

    fn shape(sample: f64) -> f64 {
        sample
    }
}

#[derive(Debug)]
struct Tank {
    banks: Banks<4>,
    feedback: [[f64; 4]; 2],
}

impl Tank {
    fn new(lengths: [[usize; 4]; 4]) -> Self {
        Self {
            banks: delay_banks(lengths),
            feedback: [[0.0; 4]; 2],
        }
    }

    fn reset(&mut self) {
        reset_banks(&mut self.banks);
        self.feedback = [[0.0; 4]; 2];
    }

    fn process(&mut self, input: [f64; 2], regen: f64, cross: bool) -> [f64; 2] {
        // The right side reads the left side's current feedback, not its last frame.
        array::from_fn(|ch| {
            let source = if cross { 1 - ch } else { ch };
            let taps = reflections(
                &mut self.banks[ch],
                input[ch],
                self.feedback[source],
                regen,
                diffuse,
            );
            self.feedback[ch] = diffuse(taps);
            let [a, b, c, d] = taps;
            (a + b + c + d) * 0.125
        })
    }
}

#[derive(Debug)]
pub struct Room<P> {
    stereo: Tank,
    mono: Tank,
    room: Accumulator,
    filter: Accumulator,
    noise: crate::noise::Stereo,
    profile: std::marker::PhantomData<P>,
}

impl<P: Profile> Default for Room<P> {
    fn default() -> Self {
        Self {
            stereo: Tank::new(P::LENGTHS),
            mono: Tank::new(P::LENGTHS),
            room: Default::default(),
            filter: Default::default(),
            noise: Default::default(),
            profile: std::marker::PhantomData,
        }
    }
}

fn rate(control: f64, scale: f64) -> (f64, f64) {
    let period = (1.0 / (control.powf(2.0) / scale).clamp(0.0001, 1.0)).floor();
    let step = 1.0 / period;
    (step, 1.0 - step * (period / (period + 1.0)))
}

impl<P: Profile> Room<P> {
    fn widen(&mut self, [l, r]: [f64; 2], regen: f64, width: f64) -> [f64; 2] {
        let [left, right] = self.stereo.process([l, r], regen, true);
        let [b, a] = self.mono.process([r, l], regen, false);
        let frame = if width < 1.0 {
            [
                a * width + left * (1.0 - width),
                b * width + right * (1.0 - width),
            ]
        } else {
            [
                a * (2.0 - width) + left * (width - 1.0),
                b * (2.0 - width) + -right * (width - 1.0),
            ]
        };
        frame.map(P::shape)
    }
}

impl<P: Profile> Kernel<5> for Room<P> {
    fn reset(&mut self) {
        self.stereo.reset();
        self.mono.reset();
        self.room = Default::default();
        self.filter = Default::default();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [replace, derez, filter, width, wet] = params.map(f64::from);
        let scale = crate::math::scale(sample_rate);
        let (step, trim) = rate(derez, scale);
        let (frequency, filter_trim) = rate(filter, scale);
        let replace = 1.0 - (1.0 - replace).powf(2.0);
        let regen = 0.03125 + replace * 0.03125;
        let gain = P::gain(precision);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let send = dry.map(|x| x * (1.0 - replace));
            if let Some(input) = self.room.accumulate(send, step, 1.0, PhaseReset::Restart) {
                let response = self.widen(input, regen, width * 2.0);
                self.room.push(response);
            }
            let output = self.room.interpolate(trim, -0.25);
            if let Some(frame) = self
                .filter
                .accumulate(output, frequency, 1.0, PhaseReset::Restart)
            {
                self.filter.push(frame);
            }
            let output = self.filter.interpolate(filter_trim, gain);
            let mixed = array::from_fn(|ch| output[ch] * wet + dry[ch] * (1.0 - wet));
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}
