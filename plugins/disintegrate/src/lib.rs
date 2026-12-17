//! Disintegrate · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    delay::History,
    math, noise,
    stages::{StereoSilence, TapIdle},
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

const LAYERS: usize = 20;
const MAX_LENGTH: usize = 180;
const LIMIT: f64 = 0.222;
// Position follows a weighted average of the drive, whose largest
// magnitude is 0.222 * (0.5 + 0.222 / 4). At length 180 that is
// 22.2 frames or less. Keep ages 0 through 23 for interpolation.
const HISTORY: usize = (LIMIT * (0.5 + LIMIT * 0.25) * MAX_LENGTH as f64) as usize + 2;
type Frame = [f64; 2];

type Tap = airwindows_dsp::propagation::ScaledFrame<2>;

struct Settings {
    gain: f64,
    length: usize,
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
    fn advance(&mut self, sample: f64, settings: &Settings) -> f64 {
        let f = settings.filter;
        self.position = self.position * (1. - f) + self.velocity * f;
        self.velocity = self.velocity * (1. - f) + (sample * (sample * 0.25 - 0.5) * f).abs();
        self.position * settings.length as f64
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
        self.taps.push(Tap::new(frame, settings.gain));
        std::array::from_fn(|ch| {
            let offset = self.motion[ch].advance(frame[ch], settings);
            let age = offset as usize;
            let fraction = offset.fract();
            // A length of one repeats the newest sample for both terms.
            let next = (age + 1).min(settings.length - 1);
            let a = self.taps.at(age).read(ch, settings.gain);
            let b = self.taps.at(next).read(ch, settings.gain);
            a * (1. - fraction) + b * fraction
        })
    }
}

#[derive(Default)]
struct State {
    layers: [Layer; LAYERS],
    silence: StereoSilence,
    output: Tap,
    noise: noise::Stereo,
}

impl State {
    fn process(&mut self, input: Frame, settings: &Settings) -> Frame {
        let mut frame = input.map(|x| x * settings.gain);
        for layer in &mut self.layers[..settings.layers] {
            frame = layer.process(frame, settings);
        }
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
        self.output = Tap::default();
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
        let [top, size, layers, filter, wet] = params.map(f64::from);
        let gain = 6.4e-08 * 10.0f64.powf((60. + top * 80.) / 20.) * math::scale(sample_rate);
        let layers = (layers * LAYERS as f64) as usize;
        let filter = filter.powf(2.);
        let settings = Settings {
            gain,
            layers,
            length: (size * (MAX_LENGTH - 1) as f64 + 1.) as usize,
            boost: 1. + filter / (layers + 1) as f64,
            filter: if filter == 0. { 1e-6 } else { filter },
        };
        let quiet = self.silence.count_block([left, right]);
        for (i, layer) in self.layers.iter_mut().enumerate() {
            layer.prepare(i < layers, left.len(), quiet);
        }
        self.output.rescale(gain);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let processed = self.process(dry, &settings);
            let frame = std::array::from_fn(|ch| processed[ch] * wet + dry[ch] * (1. - wet));
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[test]
fn brief_returns_release_the_quiet_channel() {
    airwindows_validation::checks::assert_depth_release::<State, _>([1., 1., 1., 0.75, 1.], 2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_larger_buffer_uses_the_recent_samples_even_at_maximum_offset() {
        let mut layer = Layer::default();
        let mut settings = Settings {
            length: 1,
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
        settings.length = MAX_LENGTH;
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
