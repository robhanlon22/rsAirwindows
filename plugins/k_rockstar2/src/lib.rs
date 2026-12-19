//! kRockstar2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, noise,
    reverb::{
        self,
        matrix::Topology,
        stage::{Rate, Stage, Venue},
    },
    stages::HISTORY_FRAMES,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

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
    active: usize,
    visited: usize,
    frame: usize,
    pauses: [Pause; 26],
}

// A one-frame excursion to a greater distance updates every pole
// once, leaving most of the previous signal in the cascade.
// Subtract active frames from the accumulated bypass time.
#[derive(Default)]
struct Pause {
    edge: usize,
    missed: usize,
}

impl Pause {
    // Include only the span from the first to the last actual update.
    // The next update may follow a long gap at low DownRez.
    fn elapsed(&mut self, end: usize, start: usize) -> usize {
        end.wrapping_sub(std::mem::replace(&mut self.edge, start))
    }

    fn stop(&mut self, end: usize, start: usize) {
        let active = self.elapsed(end, start);
        self.missed = self.missed.saturating_sub(active);
    }

    fn expired_on_resume(&mut self, end: usize, start: usize) -> bool {
        let idle = self.elapsed(end, start);
        self.missed = self.missed.saturating_add(idle);
        if self.missed >= HISTORY_FRAMES {
            self.missed = 0;
            true
        } else {
            false
        }
    }
}

impl Cascade {
    fn select(&mut self, distance: &Distance, start: usize, end: usize) {
        let count = distance.steps + 1;
        if count < self.active {
            for pause in &mut self.pauses[count..self.active] {
                pause.stop(self.frame, start);
            }
        } else if count > self.active {
            // A stage that has never run has no inactive history.
            for i in self.active..count.min(self.visited) {
                if self.pauses[i].expired_on_resume(self.frame, start) {
                    // Use the current signal level. Starting at zero
                    // would drop a continuous signal for up to 25 stages.
                    self.stages[i] = self.average;
                }
            }
            self.visited = self.visited.max(count);
        }
        self.active = count;
        self.frame = end;
    }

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

#[derive(Default)]
struct State {
    room: Stage<Rockstar2>,
    noise: noise::Stereo,
    filter: Filters,
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.room.reset();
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
        if left.is_empty() {
            return;
        }
        let start = self.filter.outer.frame;
        self.filter
            .outer
            .select(&distance, start, start.wrapping_add(left.len()));
        for (i, (l, r)) in left.iter_mut().zip(right).enumerate() {
            let dry = self.noise.input(*l, *r);
            let room = self.room.process(dry, &tuning, &self.noise, |tail| {
                // A Distnce edit can begin and end between DownRez updates.
                // Age this cascade only at actual updates, in host frames.
                let now = start.wrapping_add(i);
                self.filter
                    .inner
                    .select(&distance, now, now.wrapping_add(1));
                self.filter.inner.process(tail, &distance)
            });
            let output = self.filter.finish(room, &distance);
            let frame = std::array::from_fn(|ch| output[ch] * wet + dry[ch] * (1.0 - wet));
            [*l, *r] = self.noise.output_decorrelated(frame, precision);
        }
    }
}

#[test]
fn digital_silence_does_not_feed_the_late_network() {
    airwindows_validation::checks::recovery::assert_quiet_room(&DESCRIPTOR);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_distance_change_keeps_the_previous_range() {
        let mut filters = Filters::default();
        let far = Distance::new(1.0, airwindows_dsp::Precision::Double);
        let near = Distance::new(0.0, airwindows_dsp::Precision::Double);
        filters.outer.select(&far, 0, 1);
        filters.finish([1.0; 2], &far);
        let old = filters.outer.stages[25];
        filters.outer.select(&near, 1, 2);
        filters.finish([0.0; 2], &near);
        assert_eq!(filters.outer.stages[25], old);
        filters.outer.select(&far, 2, 3);
        filters.finish([0.0; 2], &far);
        assert_eq!(filters.outer.stages[25], old.map(|x| x * 0.5));
    }

    #[test]
    fn the_first_distance_increase_has_no_previous_gap() {
        let far = Distance::new(1., Precision::Double);
        let near = Distance::new(0., Precision::Double);
        let mut inner = Cascade::default();
        inner.select(&near, 0, 4096);
        for _ in 0..4096 {
            inner.process([0.5; 2], &near);
        }
        inner.select(&far, 4096, 4097);
        assert_eq!(inner.stages[25], [0.; 2]);
        inner.process([0.25, -0.5], &far);
        let saved = inner.stages[25];

        // Neither interval between DownRez updates belongs to the
        // bypass. Only 2,047 frames separate the first and last samples.
        inner.select(&near, 4099, 6146);
        inner.process([0.; 2], &near);
        inner.select(&far, 6148, 6149);
        assert_eq!(inner.stages[25], saved);
    }

    #[test]
    fn resuming_distance_uses_the_current_level_in_both_channels() {
        let far = Distance::new(1., Precision::Double);
        let near = Distance::new(0., Precision::Double);
        let mut filters = Filters::default();
        filters.outer.select(&far, 0, 1);
        filters.finish([0.5; 2], &far);
        let current = [0.125, -0.25];
        filters.outer.select(&near, 1, 2049);
        for _ in 0..2048 {
            filters.finish(current, &near);
        }
        filters.outer.select(&far, 2049, 2050);
        assert_eq!(filters.finish(current, &far), current);
    }

    #[test]
    fn bypass_time_counts_only_until_the_stage_catches_up() {
        let mut pause = Pause::default();
        pause.stop(1, 1);
        assert!(!pause.expired_on_resume(2048, 2048));
        pause.stop(4096, 4096);
        assert!(!pause.expired_on_resume(6143, 6143));
        pause.stop(6144, 6144);
        assert!(pause.expired_on_resume(6146, 6146));
        pause.stop(6147, 6147);
        assert!(!pause.expired_on_resume(6148, 6148));
    }

    #[test]
    fn the_reverb_tail_can_decay_during_sparse_distance_changes() {
        for precision in [Precision::Single, Precision::Double] {
            let mut state = State::default();
            let mut render = |distance, l: &mut [f64], r: &mut [f64]| {
                state.render(precision, 44100., &[0., 0.75, 1., distance, 1.], l, r);
            };
            render(1., &mut [0.25; 1024], &mut [-0.125; 1024]);
            render(1., &mut [0.125; 1024], &mut [-0.125; 1024]);
            for _ in 0..32 {
                render(0., &mut [0.; 1024], &mut [0.; 1024]);
                render(0., &mut [0.; 1023], &mut [0.; 1023]);
                render(1., &mut [0.], &mut [0.]);
            }
            let mut l = [0.; 1024];
            let mut r = l;
            render(1., &mut l, &mut r);
            let peak = l.into_iter().chain(r).map(f64::abs).fold(0., f64::max);
            assert!(peak < 1e-4, "peak {peak}");
        }
    }
}
