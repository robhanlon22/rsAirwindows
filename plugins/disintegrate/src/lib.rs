//! Disintegrate · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    delay::History,
    math, noise,
    stages::{StereoSilence, TapIdle},
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::ramp::Continuous<
    airwindows_dsp::resample::Return<State, 5, 4>,
    5,
    0b11001,
    airwindows_dsp::ramp::Reversible<0b1001>,
>;

const DESIGN_HZ: f64 = 44100.;
const LAYERS: usize = 20;
const MAX_LENGTH: usize = 180;
const LIMIT: f64 = 0.222;
// Position follows a weighted average of the drive, whose largest
// magnitude is 0.222 * (0.5 + 0.222 / 4). At length 180 that is
// 22.2 frames or less. Keep ages 0 through 23 for interpolation.
const HISTORY: usize = (LIMIT * (0.5 + LIMIT * 0.25) * MAX_LENGTH as f64) as usize + 2;
type Frame = [f64; 2];

type Tap = airwindows_dsp::propagation::ScaledFrame<2>;

#[derive(Clone, Copy)]
struct Settings {
    gain: f64,
    length: f64,
    layers: usize,
    filter: f64,
    boost: f64,
}

#[derive(Debug, Default)]
struct Motion {
    position: f64,
    velocity: f64,
}
impl Motion {
    fn advance(&mut self, settings: &Settings) -> f64 {
        let f = settings.filter;
        self.position = self.position * (1. - f) + self.velocity * f;
        self.position * settings.length
    }

    fn drive(&mut self, sample: f64, f: f64) {
        self.velocity = self.velocity * (1. - f) + (sample * (sample * 0.25 - 0.5) * f).abs();
    }
}

#[derive(Debug, Default)]
struct Layer {
    taps: History<Tap, HISTORY>,
    idle: TapIdle,
    motion: [Motion; 2],
}
impl Layer {
    fn reset(&mut self) {
        self.idle = TapIdle::default();
        self.taps.reset();
        self.motion = Default::default();
    }

    // A layer holds at most 24 frames. Clear skipped taps once per quiet run.
    fn prepare(&mut self, active: bool, frames: usize, quiet: [usize; 2]) {
        let expired = self.idle.retire(active, frames, quiet);
        if expired == [true; 2] {
            self.taps.reset();
            self.motion = Default::default();
        } else if let Some(ch) = expired.iter().position(|&clear| clear) {
            self.taps.for_each_mut(|tap| {
                tap.frame[ch] = 0.;
            });
            self.motion[ch] = Motion::default();
        }
    }

    fn process(&mut self, input: Frame, settings: &Settings) -> Frame {
        let frame = input.map(|sample| (sample * settings.boost).clamp(-LIMIT, LIMIT));
        // This sample drives the next velocity. Read the old delay
        // before pushing, so the current layer need not wait on a
        // store to its ring. Only a zero-age head needs the new frame.
        let output = std::array::from_fn(|ch| {
            let offset = self.motion[ch].advance(settings);
            let age = offset as usize;
            let fraction = offset - age as f64;
            let a = if age == 0 {
                frame[ch]
            } else {
                self.taps.at(age - 1).read(ch, settings.gain)
            };
            let b = self.taps.at(age).read(ch, settings.gain);
            a * (1. - fraction) + b * fraction
        });
        self.taps.push(Tap::new(frame, settings.gain));
        for (motion, sample) in self.motion.iter_mut().zip(frame) {
            motion.drive(sample, settings.filter);
        }
        output
    }
}

#[derive(Default)]
struct State {
    layers: [Layer; LAYERS],
    silence: StereoSilence,
    selection: airwindows_dsp::stages::Selection<LAYERS>,
    taps: airwindows_dsp::ramp::Gains<2>,
    output: Tap,
    noise: noise::Stereo,
}

impl State {
    fn process(&mut self, input: Frame, settings: &Settings) -> Frame {
        // Keep each complete cascade live while fading its output.
        // Feeding an interpolated sample into the next nonlinear layer
        // would alter the motion and contents of its delay.
        let frame = self.selection.process_tapered(
            settings.layers,
            DESIGN_HZ,
            input.map(|x| x * settings.gain),
            |i, frame| {
                // A gain left by a shallow stack must never be
                // multiplied through all twenty newly active stages.
                let maximum = 1. + 1. / (i + 2) as f64;
                let local = Settings {
                    boost: settings.boost.min(maximum),
                    ..*settings
                };
                self.layers[i].process(frame, &local)
            },
        );
        let amount = 1. - settings.filter;
        std::array::from_fn(|ch| {
            let output = self.output.frame[ch] * settings.filter + frame[ch] * amount;
            // Keep the first sample of a hold, then release a closed
            // or almost closed filter before it can sustain DC.
            self.output.frame[ch] = math::release_near_dc(output, amount);
            output / settings.gain
        })
    }
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        for layer in &mut self.layers {
            layer.reset();
        }
        self.silence = Default::default();
        self.selection = Default::default();
        self.taps = Default::default();
        self.output = Tap::default();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [top, size, layers, filter, _] = params.map(f64::from);
        let gain = 6.4e-08 * 10.0f64.powf((60. + top * 80.) / 20.);
        let layers = (layers * LAYERS as f64) as usize;
        let filter = filter.powf(2.);
        // One slot means both terms read the newest sample.
        let length = (size * (MAX_LENGTH - 1) as f64 + 1.).floor();
        let length = if length == 1. { 0. } else { length };
        let boost = 1. + filter / (layers + 1) as f64;
        let mut settings = Settings {
            gain,
            layers,
            length,
            boost,
            filter: if filter == 0. { 1e-6 } else { filter },
        };
        let quiet = self.silence.count_block([left, right]);
        for (i, layer) in self.layers.iter_mut().enumerate() {
            layer.prepare(i < layers, left.len(), quiet);
        }
        self.output.rescale(gain);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = [*l, *r].map(noise::flush_tiny);
            [settings.length, settings.boost] = self.taps.follow([length, boost], DESIGN_HZ);
            let frame = self.process(dry, &settings);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[test]
fn brief_returns_release_the_quiet_channel() {
    // At half Filter a live tap survives the two-millisecond
    // fade to zero layers and exposes a stale history on re-entry.
    airwindows_validation::checks::assert_depth_release::<State, _>([1., 1., 1., 0.5, 1.], 2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_larger_buffer_uses_the_recent_samples_even_at_maximum_offset() {
        let mut layer = Layer::default();
        let mut settings = Settings {
            length: 0.,
            layers: 1,
            gain: 1.,
            filter: 1.,
            boost: 1.,
        };
        for _ in 0..MAX_LENGTH {
            layer.process([LIMIT; 2], &settings);
        }
        for _ in 0..HISTORY {
            layer.process([-LIMIT; 2], &settings);
        }
        settings.length = MAX_LENGTH as f64;
        let out = layer.process([0.; 2], &settings);
        for x in out {
            assert!((x + LIMIT).abs() < 1e-15);
        }
    }

    #[test]
    fn top_db_step_preserves_filter_and_delay_levels() {
        for layers in [0.0, 0.05] {
            let mut state = State::default();
            let mut left = [1.0; 256];
            let mut right = [-1.0; 256];
            state.render(
                airwindows_dsp::Precision::Double,
                44100.0,
                &[1.0, 1.0, layers, 0.7, 1.0],
                &mut left,
                &mut right,
            );
            let previous = [left[255], right[255]];
            // With no layers, hold the output filter. With one layer, read
            // buffered audio almost directly while the delay time stays put.
            let filter = if layers == 0.0 { 1.0 } else { 0.0 };
            let mut l = [0.0];
            let mut r = [0.0];
            state.render(
                airwindows_dsp::Precision::Double,
                44100.0,
                &[0.0, 1.0, layers, filter, 1.0],
                &mut l,
                &mut r,
            );
            assert!(previous[0] > 0.3 && previous[1] < -0.3);
            assert!((l[0] - previous[0]).abs() < 1e-12);
            assert!((r[0] - previous[1]).abs() < 1e-12);
        }
    }
}
