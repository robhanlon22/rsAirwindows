//! kRockstar2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, noise,
    ramp::Control,
    reverb::{
        self,
        matrix::Topology,
        stage::{Rate, Stage, Venue},
    },
};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<airwindows_dsp::resample::Wet<State, 5, 4, 48000>, 5, 0b10000>,
    metadata::METADATA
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

// Distance blends adjacent outputs of a cascade of one to 26 poles.
// Keep all of them current. Switching a prefix in front of a running
// filter would feed old input to it again when the direction reverses.
#[derive(Default)]
struct Cascade {
    stages: [[f64; 2]; 26],
    position: Control,
}

impl Cascade {
    fn process(&mut self, mut frame: [f64; 2], requested: f64, rate: f64) -> [f64; 2] {
        let position = self.position.at_rate(requested, rate);
        let steps = position as usize;
        for stage in &mut self.stages {
            frame = std::array::from_fn(|i| noise::flush_tiny((frame[i] + stage[i]) * 0.5));
            *stage = frame;
        }
        let a = self.stages[steps];
        let b = self.stages[(steps + 1).min(25)];
        airwindows_dsp::math::mix(a, b, position.fract())
    }
}

#[derive(Default)]
struct State {
    room: Stage<Rockstar2>,
    inner: Cascade,
    outer: Cascade,
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.room.reset();
        self.inner = Default::default();
        self.outer = Default::default();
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
        let rate = Rate::rockstar(derez);
        let updates = rate.updates;
        let distance = f64::from((distance * 5.).powf(2.));
        let tuning = self.room.tune(position, regen, rate);
        self.room.render(
            precision,
            sample_rate,
            mix,
            &tuning,
            [left, right],
            (
                |tail| self.inner.process(tail, distance, updates),
                |frame| self.outer.process(frame, distance, Rate::ROCKSTAR_HZ),
            ),
        );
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
    fn a_short_distance_change_keeps_the_same_recording() {
        for rate in [44_100., 14_700., 22.05] {
            let mut held = Cascade::default();
            let mut moved = Cascade::default();
            for i in 0..512 {
                let input = [(f64::from(i) * 0.05).sin(), -0.25];
                let sample = held.process(input, 25., rate);
                let distance = if (128..136).contains(&i) { 0. } else { 25. };
                let change = moved.process(input, distance, rate);
                assert_eq!(moved.stages, held.stages);
                if i >= 224 {
                    assert_eq!(change, sample);
                }
            }
        }
    }

    #[test]
    fn the_first_distance_increase_follows_the_current_input() {
        let mut inner = Cascade::default();
        let current = [0.125, -0.25];
        for _ in 0..4096 {
            inner.process(current, 0., 44_100.);
        }
        for _ in 0..128 {
            assert_eq!(inner.process(current, 25., 44_100.), current);
        }
    }

    #[test]
    fn a_silent_cascade_releases_even_the_last_pole() {
        let mut outer = Cascade::default();
        outer.process([1.; 2], 25., 44_100.);
        for _ in 0..2047 {
            outer.process([0.; 2], 0., 44_100.);
        }
        assert_eq!(outer.stages, [[0.; 2]; 26]);
        assert_eq!(outer.process([0.; 2], 25., 44_100.), [0.; 2]);
    }

    #[test]
    fn a_full_distance_step_does_not_skip_intermediate_stages() {
        let mut filter = Cascade::default();
        filter.process([0.; 2], 0., 44_100.);
        let sample = filter.process([1.; 2], 25., 44_100.);
        assert_eq!(sample, [0.5 - 0.25 * 25. / 88.; 2]);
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
