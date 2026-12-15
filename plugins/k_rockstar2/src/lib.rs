//! kRockstar2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::reverb::matrix::Topology;
use airwindows_dsp::reverb::stage::{Rate, Stage, Venue};
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise, reverb};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "kRockstar2",
    "rskro2",
    &[
        Parameter::new("Regen", 0.5),
        Parameter::new("Positin", 0.75),
        Parameter::new("DownRez", 1.0),
        Parameter::new("Distnce", 0.25),
        Parameter::new("Dry/Wet", 0.5),
    ],
);

struct Rockstar2;

impl Venue for Rockstar2 {
    const LENGTHS: [[usize; 6]; 6] = reverb::stage::ROCKSTAR_DELAYS;
    const COLOR_PERIOD: u8 = 13;
    const COLOR_STEP: f64 = 0.125;
    const FEEDBACK_PERIOD: u8 = 4;
    const FEEDBACK_STEP: f64 = 7.629e-06;
    const MAX_FEEDBACK: f64 = 0.0078125;
    const VOLUME: f64 = 0.015625;

    fn boost(quiet: f64) -> f64 {
        (1.0 - quiet * quiet * quiet) * 0.0002
    }

    fn topology(noise: f64) -> Topology {
        Topology::FilteredConference { noise }
    }
}

struct Distance {
    steps: usize,
    dry: f64,
    wet: f64,
}

impl Distance {
    fn new(control: f32, precision: Precision) -> Self {
        let scaled = (control * 5.0).powf(2.0);
        let steps = scaled as usize;
        let wet = f64::from(scaled) - steps as f64;
        // Only the original double path rounds the complementary weight.
        let dry = if precision.is_single() {
            1.0 - wet
        } else {
            f64::from(1.0 - wet as f32)
        };
        Self { steps, dry, wet }
    }
}

#[derive(Default)]
struct Cascade {
    average: [f64; 2],
    stages: [[f64; 2]; 26],
}

impl Cascade {
    fn process(&mut self, input: [f64; 2], distance: &Distance) -> [f64; 2] {
        let mut frame = std::array::from_fn(|ch| {
            self.average[ch] = (input[ch] + self.average[ch]) * 0.5;
            input[ch] * distance.dry + self.average[ch] * distance.wet
        });
        // Stage A is always active. New stages precede the existing ones.
        for stage in self.stages[..=distance.steps].iter_mut().rev() {
            frame = std::array::from_fn(|ch| (frame[ch] + stage[ch]) * 0.5);
            *stage = frame;
        }
        frame
    }
}

#[derive(Default)]
struct Filters {
    inner: Cascade,
    outer: Cascade,
    furthest: usize,
}

impl Filters {
    fn finish(&mut self, frame: [f64; 2], distance: &Distance) -> [f64; 2] {
        if self.furthest < distance.steps {
            self.inner.stages[self.furthest..].fill([0.0; 2]);
            self.outer.stages[self.furthest..].fill(frame);
            self.furthest = distance.steps;
        }
        self.outer.process(frame, distance)
    }
}

struct State {
    room: Stage<Rockstar2>,
    noise: noise::Stereo,
    filter: Filters,
}

impl Default for State {
    fn default() -> Self {
        Self {
            room: Stage::new(None),
            noise: Default::default(),
            filter: Default::default(),
        }
    }
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.room = Stage::new(Some(&mut self.room));
        self.noise = Default::default();
        self.filter = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[regen, position, derez, distance, mix] = params;
        let scale = (1.0 / 48000.0) * sample_rate;
        let rate = Rate::rockstar(derez, scale);
        let distance = Distance::new(distance, precision);
        let tuning = self.room.tune(position, regen, rate);
        let wet = f64::from(mix);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let room = self.room.process(dry, &tuning, &self.noise, |tail| {
                self.filter.inner.process(tail, &distance)
            });
            let output = self.filter.finish(room, &distance);
            let frame = std::array::from_fn(|ch| output[ch] * wet + dry[ch] * (1.0 - wet));
            [*l, *r] = self.noise.output_decorrelated(frame, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_only_reseeds_when_extending_the_previous_range() {
        let mut filters = Filters::default();
        let far = Distance::new(1.0, airwindows_dsp::Precision::Double);
        let near = Distance::new(0.0, airwindows_dsp::Precision::Double);
        filters.finish([1.0; 2], &far);
        let old = filters.outer.stages[25];
        filters.finish([0.0; 2], &near);
        assert_eq!(filters.outer.stages[25], old);
        filters.finish([0.0; 2], &far);
        assert_eq!(filters.outer.stages[25], old.map(|x| x * 0.5));
    }
}
