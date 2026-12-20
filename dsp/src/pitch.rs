//! Moving pitch taps and zero-crossing splice engines.

pub mod detune;

use crate::{
    Precision, clip,
    delay::{
        History,
        modulation::{Emphasis, TAP_SCALE, integer_tap_sum},
    },
    math, noise,
};

const MAX_WIDTH: usize = (65_536_usize * 1920).div_ceil(441);
const CROSSINGS: usize = 256;
// Note and Trim together span two octaves each way. At the oldest
// crossing we may also score the two preceding output frames.
const MAX_STRIDE: usize = 4;
const SAMPLES: usize = MAX_WIDTH + 1 + 2 * MAX_STRIDE + 4;

/// The emphasis compensates interpolation at the host rate. A centered
/// reader has a half-frame delay in the three taps plus 9/16 of a frame
/// in that emphasis. Scale the total for the original dry/wet phase.
#[derive(Clone, Copy, Debug)]
struct Window {
    width: usize,
    offset: f64,
    guard: f64,
}
impl Window {
    fn new(tightness: f32, rate: f64) -> Self {
        let scale = math::scale(rate.clamp(44100., 192000.));
        let width = (65536. - (1. - f64::from(1. - tightness).powi(2)) * 65530.).floor();
        Self {
            width: (width * scale).round() as usize,
            offset: (scale - 1.) * (17. / 16.),
            guard: 32. * scale,
        }
    }
}

fn crossed(a: i32, b: i32) -> bool {
    a < 0 && b >= 0 || a > 0 && b <= 0
}

#[derive(Debug, Default)]
struct Channel {
    line: History<i32, SAMPLES>,
    crossings: History<u64, CROSSINGS>,
    count: usize,
    clock: u64,
    position: f64,
    output: [i32; 3],
    since_crossing: Option<usize>,
}

impl Channel {
    fn reset(&mut self) {
        self.line.reset();
        self.retune();
        self.clock = 0;
        self.position = 0.;
        self.output = [0; 3];
    }

    // The count hides older timestamps. Retuning never clears audio.
    fn retune(&mut self) {
        self.count = 0;
        self.since_crossing = None;
    }

    fn record(&mut self, input: f64, feedback: f64) {
        let sample = (input * TAP_SCALE + f64::from(self.output[0]) * feedback) as i32;
        self.clock = self.clock.wrapping_add(1);
        if crossed(self.line.at(0), sample) {
            self.crossings.push(self.clock);
            self.count = (self.count + 1).min(CROSSINGS);
        }
        self.line.push(sample);
    }

    // Find the tap that would have crossed zero at the same time as the
    // output. Compare the preceding three frames and favor recent ties.
    fn splice(&self, window: Window, speed: f64, bias: f64) -> Option<f64> {
        let width = window.width;
        let stride = 1. + speed;
        let elapsed = (self.since_crossing? + 1) as f64 * stride;
        let offsets = [1., 2., 3.].map(|i| i * stride);
        // Allow 32 design-rate ticks before the next switch, or a quarter of a
        // very tight window. This bounds repeated searches on loud highs.
        let margin = (speed.abs() * window.guard).min(width as f64 * 0.25);
        let usable = if speed > 0. {
            margin..width as f64
        } else {
            0.0..width as f64 - margin
        };
        let mut best = None;
        let mut lowest = f64::INFINITY;
        for rank in 0..self.count {
            if lowest <= rank as f64 * bias {
                break;
            }
            let age = self.clock.wrapping_sub(self.crossings.at(rank)) as usize;
            if age >= width {
                break;
            }
            let delay = age as f64 - elapsed - window.offset;
            if !usable.contains(&delay) {
                continue;
            }
            let mut score = rank as f64 * bias;
            // The tap center is half a frame past its first sample.
            // Round that center to the nearest recorded frame.
            for (offset, previous) in offsets.into_iter().zip(self.output) {
                let source = self.line.at((delay + window.offset + offset + 1.) as usize);
                score += f64::from(previous.abs_diff(source));
            }
            if score < lowest {
                lowest = score;
                best = Some(delay);
            }
        }
        best
    }

    fn advance(&mut self, window: Window, speed: f64, bias: f64) -> bool {
        let width = window.width;
        self.position -= speed;
        if (0.0..width as f64).contains(&self.position) {
            return false;
        }
        // Crossings remain valid for later splices until they leave the window.
        self.position = match self.splice(window, speed, bias) {
            Some(delay) => delay,
            None => self.position.rem_euclid(width as f64),
        };
        true
    }

    fn read(&self, offset: f64) -> i32 {
        // Increasing delay always moves toward older samples.
        let position = self.position + offset;
        let age = position as usize;
        let samples = [age, age + 1, age + 2].map(|index| self.line.at(index));
        let sample = integer_tap_sum(position.fract(), samples) / 2;
        // Extrapolating from the previous two outputs during overload
        // can grow without bound, even with no feedback.
        clip::soft_limit(sample as f64, TAP_SCALE) as i32
    }

    fn shift(&mut self, window: Window, speed: f64, bias: f64) -> f64 {
        let splicing = self.advance(window, speed, bias);
        let mut sample = self.read(window.offset);
        let [last, previous, _] = self.output;
        if splicing {
            sample = (sample + last) / 2;
        }
        self.since_crossing = if crossed(last, sample) {
            Some(0)
        } else {
            self.since_crossing
                .map(|age| age + 1)
                .filter(|age| *age < window.width)
        };
        self.output = [sample, last, previous];
        f64::from(sample) / TAP_SCALE
    }
}

/// GlitchShifter and TripleSpread share the pitch reader. Each
/// channel chooses its own splice and keeps a fixed recording history.
#[derive(Debug, Default)]
pub struct Shifter {
    channels: [Channel; 2],
    noise: noise::Stereo,
    width: usize,
    emphasis: Emphasis,
}

#[derive(Debug, Clone, Copy)]
pub struct Tuning {
    /// Extra source frames read per output frame. Zero is unison.
    pub speeds: [f64; 2],
    pub tightness: f32,
    pub feedback: f64,
    pub wet: f64,
}

impl Shifter {
    pub fn reset(&mut self) {
        self.channels.iter_mut().for_each(Channel::reset);
        self.noise = Default::default();
        self.width = 0;
        self.emphasis = Emphasis::default();
    }

    pub fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        tuning: Tuning,
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let window = Window::new(tuning.tightness, rate);
        let width = window.width;
        let speeds = tuning
            .speeds
            .map(|x| x.clamp(-0.75, MAX_STRIDE as f64 - 1.));
        let bias = f64::from(tuning.tightness).powf(3.0);
        if self.width != width {
            self.channels.iter_mut().for_each(Channel::retune);
            self.width = width;
        }
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let input = self.emphasis.process(dry);
            let wet = std::array::from_fn(|ch| {
                let channel = &mut self.channels[ch];
                channel.record(input[ch], tuning.feedback);
                channel.shift(window, speeds[ch], bias)
            });
            let frame = math::mix(dry, wet, tuning.wet).map(|s| s.clamp(-4., 4.));
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fractional_delays_keep_moving_towards_older_samples() {
        let mut channel = Channel::default();
        for i in 1..=10 {
            channel.line.push(100 * i);
        }
        for (position, expected) in [(0., 950), (0.25, 925), (0.5, 900), (0.75, 875), (1., 850)] {
            channel.position = position;
            assert_eq!(channel.read(0.), expected);
        }
    }

    #[test]
    fn overload_preserves_sign_even_at_the_integer_limits() {
        let mut channel = Channel::default();
        for extreme in [i32::MAX, i32::MIN] {
            for _ in 0..3 {
                channel.line.push(extreme);
            }
            for position in [0., 0.5, 0.99] {
                channel.position = position;
                let sample = channel.read(0.);
                assert_eq!(sample.signum(), extreme.signum());
                assert!((TAP_SCALE..2. * TAP_SCALE).contains(&f64::from(sample.abs())));
            }
        }
    }

    #[test]
    fn crossings_expire_by_age_and_the_newest_match_wins_after_wrap() {
        let mut channel = Channel {
            clock: 2,
            since_crossing: Some(0),
            count: CROSSINGS,
            ..Channel::default()
        };
        for age in (0..=CROSSINGS as u64).rev() {
            channel.crossings.push(channel.clock.wrapping_sub(age * 4));
        }
        // Age zero cannot align with a previous output. At age four
        // the matching signal has advanced one sample since crossing.
        assert_eq!(
            channel.splice(
                Window {
                    width: 16,
                    ..Window::new(1., 44100.)
                },
                0.,
                0.
            ),
            Some(3.)
        );
        channel.clock += 16;
        assert_eq!(
            channel.splice(
                Window {
                    width: 16,
                    ..Window::new(1., 44100.)
                },
                0.,
                0.
            ),
            None
        );
        channel.retune();
        assert_eq!(
            channel.splice(
                Window {
                    width: 128,
                    ..Window::new(1., 44100.)
                },
                0.,
                0.
            ),
            None
        );
    }

    #[test]
    fn oldest_candidate_has_room_to_score_all_three_frames_at_four_times_speed() {
        let mut channel = Channel {
            clock: MAX_WIDTH as u64,
            since_crossing: Some(0),
            count: 1,
            ..Channel::default()
        };
        channel.crossings.push(1);
        let window = Window::new(0., 192000.);
        assert_eq!(window.width, MAX_WIDTH);
        assert_eq!(
            channel.splice(window, 3., 0.),
            Some((MAX_WIDTH - 5) as f64 - window.offset)
        );
        channel.position = MAX_WIDTH as f64 - 1e-6;
        assert_eq!(channel.read(window.offset), 0);
    }
}
