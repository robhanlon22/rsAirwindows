//! CrunchCoat · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, noise,
    ramp::{Controls, Switch},
    resample::WetClock,
    stages::HISTORY_FRAMES,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

use airwindows_dsp::reverb::four::Coat;

struct State {
    tank: Coat,
    monitor: WetClock,
    mix: Controls<2>,
    phase: f64,
    idle: usize,
    audible: Switch,
    modulation: f64,
    previous: [f64; 2],
    current: [f64; 2],
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            tank: Coat::default(),
            monitor: Default::default(),
            mix: Default::default(),
            phase: 1.0,
            idle: 0,
            audible: Switch::default(),
            modulation: 0.001,
            previous: [0.; 2],
            current: [0.; 2],
            noise: noise::Stereo::default(),
        }
    }
}

impl State {
    fn restart(&mut self) {
        self.monitor = Default::default();
        self.phase = 1.;
        self.modulation = 0.001;
        self.previous = [0.; 2];
        self.current = [0.; 2];
    }

    fn reflections(&mut self, input: [f64; 2], step: f64) -> [f64; 2] {
        // Only one tick fits in a host frame. Excess phase would
        // persist after slowing down. A previous negative modulation
        // can also pull the playhead backwards past the start.
        self.phase = (self.phase + (step + self.modulation)).clamp(0.0, 2.0);
        let output = if self.phase > 1.0 {
            self.phase -= 1.0;
            self.previous = self.current;
            self.current = self.tank.process(input).map(|x| x / 16.0);
            self.previous
        } else {
            std::array::from_fn(|i| {
                self.previous[i] - (self.previous[i] - self.current[i]) * self.phase
            })
        };
        let limited = output.map(|x| x.clamp(-1.0, 1.0));
        self.modulation = (limited[0] + limited[1]) * (step * 0.029);
        limited
    }
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.tank.reset();
        self.idle = 0;
        self.audible = Switch::default();
        self.restart();
        self.mix = Default::default();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [select, regen, resolution, mix] = *params;
        self.tank.regeneration(regen);
        let step = (f64::from(resolution) * 0.99).powf(2.0);
        // A clock below one update per second is effectively stopped.
        // A single live sample between holds must not preserve an old room.
        let running = step * WetClock::BASE >= 1.;
        let balance = f64::from(mix) * 2.0;
        let dry_gain = (2.0 - balance).min(1.0);
        let wet_gain = balance.min(1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            // Unity regeneration would integrate the dry path's noise.
            let input = [*l, *r].map(noise::flush_tiny);
            let (change, pattern) = self.tank.select(select, rate);
            if change {
                self.restart();
            }
            let level = self.audible.advance(running, rate);
            let wet = if !running && self.idle >= HISTORY_FRAMES {
                [0.; 2]
            } else {
                self.idle = if running {
                    self.idle.saturating_sub(1)
                } else {
                    self.idle + 1
                };
                if self.idle == HISTORY_FRAMES {
                    // The tank invalidates its reads by age in constant time.
                    self.tank.invalidate();
                    self.restart();
                    [0.; 2]
                } else {
                    if let Some(sample) = self.monitor.input(input, rate) {
                        let frame = self.reflections(sample, step);
                        self.monitor.push(frame);
                    }
                    self.monitor.smooth().map(|x| x * level)
                }
            };
            let [wet_gain, dry_gain] = self.mix.follow([wet_gain, dry_gain], rate);
            let mixed = std::array::from_fn(|i| wet[i] * pattern * wet_gain + dry[i] * dry_gain);
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_playhead_stays_between_the_two_interpolation_points() {
        let mut state = State::default();
        for (input, count, resolution) in [
            (-0.5, 44_100, 1.),
            (0., 8192, 0.25),
            (0.5, 10_110, 1.),
            (0., 1, 0.05),
        ] {
            for _ in 0..count {
                let mut l = [input];
                let mut r = l;
                state.render(
                    Precision::Double,
                    44_100.,
                    &[0., 0., resolution, 1.],
                    &mut l,
                    &mut r,
                );
                assert!((0.0..=1.0).contains(&state.phase), "{}", state.phase);
            }
        }
    }

    #[test]
    fn a_stopped_clock_expires_even_with_brief_restarts() {
        for rate in [44100., 192000.] {
            for stopped in [0., 0.0001] {
                let mut state = State::default();
                let mut render = |control: f32, value: f64, frames: usize| {
                    let mut l = vec![value; frames];
                    let mut r = vec![-value; frames];
                    state.render(
                        Precision::Double,
                        rate,
                        &[0.5, 0., control, 1.],
                        &mut l,
                        &mut r,
                    );
                    l.into_iter().chain(r).map(f64::abs).fold(0., f64::max)
                };
                render(1., 0.25, 1024);
                for _ in 0..6 {
                    render(stopped, 0., 512);
                    render(1., 0., 1);
                }
                assert_eq!(render(1., 0., 16_384), 0.);
            }
        }
    }

    #[test]
    fn full_regen_needs_a_signal() {
        let mut state = State::default();
        let mut l = vec![0.; 8192];
        let mut r = vec![0.; 8192];
        state.render(
            Precision::Double,
            44_100.,
            &[0., 1., 1., 1.],
            &mut l,
            &mut r,
        );
        assert!(l.into_iter().chain(r).all(|x| x == 0.));
    }
}
