//! Moving pitch taps and zero-crossing splice engines.

pub mod detune;

use crate::{
    Precision, clip,
    delay::{
        History,
        modulation::{Emphasis, TAP_SCALE, integer_tap_sum},
    },
    noise, ramp,
};

/// Reintroduce the previous pitch output after one design tick,
/// preserving unity gain in the loop. The first sample of delay
/// is already present because the last output is read on entry.
#[derive(Debug, Default)]
pub struct FeedbackDelay {
    history: [[f64; 2]; 5],
    memory: [f64; 2],
}

impl FeedbackDelay {
    pub fn read(&mut self, previous: [f64; 2], rate: f64) -> [f64; 2] {
        let extra = crate::math::scale(rate).clamp(1., 192000. / 44100.) - 1.;
        let i = extra as usize;
        let f = extra.fract();
        self.history.rotate_right(1);
        self.history[0] = previous;
        let x = self.history[i];
        // A vanishing fractional delay puts the allpass pole almost
        // at -1. Avoid a ringing tail there with a short linear read.
        if f < 1. / 64. {
            self.memory = [0.; 2];
            return crate::math::mix(x, self.history[i + 1], f);
        }
        let a = (1. - f) / (1. + f);
        std::array::from_fn(|ch| {
            let output = a * x[ch] + self.memory[ch];
            self.memory[ch] = noise::flush_tiny(x[ch] - a * output);
            output
        })
    }
}

const MAX_WIDTH: usize = 65_536;
const MIN_WIDTH: usize = 6;
const WIDTH_SPAN: f64 = (MAX_WIDTH - MIN_WIDTH) as f64;
const CROSSINGS: usize = 256;
// Note and Trim together span two octaves each way. At the oldest
// crossing we may also score the two preceding output frames.
const MAX_STRIDE: usize = 4;
const SAMPLES: usize = MAX_WIDTH + 1 + 2 * MAX_STRIDE + 4;

/// Splice timestamps, integer tap arithmetic and emphasis share one
/// 44.1 kHz clock. Keeping their original relative timing also bounds
/// the line at the design width on high-rate hosts.
fn window_width(tightness: f32) -> usize {
    (MAX_WIDTH as f64 - (1. - f64::from(1. - tightness).powi(2)) * WIDTH_SPAN) as usize
}

fn crossed(a: i32, b: i32) -> bool {
    a < 0 && b >= 0 || a > 0 && b <= 0
}

// An edit only forks the read cursors. Audio and crossing times are
// recorded once, with the audible blend as the sole feedback source.
#[derive(Debug, Default, Clone)]
struct Cursor {
    width: usize,
    count: usize,
    position: f64,
    output: [i32; 3],
    since_crossing: Option<usize>,
    outgoing: Option<(f64, f64)>,
    editing: usize,
}

impl Cursor {
    fn tightness(&self) -> f64 {
        (MAX_WIDTH - self.width) as f64 / WIDTH_SPAN
    }

    fn tune(&mut self, width: usize) {
        if self.width != width {
            // Protect the incoming reader through its fade in, and
            // through a queued transition away from the new setting.
            if self.width != 0 {
                self.editing = 2 * 44100_usize.div_ceil(500);
            }
            self.width = width;
            self.count = 0;
            self.since_crossing = None;
            self.outgoing = None;
        }
    }
}

#[derive(Debug, Default)]
struct Channel {
    line: History<i32, SAMPLES>,
    crossings: History<u64, CROSSINGS>,
    clock: u64,
    previous: i32,
    crossing: bool,
}

impl Channel {
    fn reset(&mut self) {
        self.line.reset();
        self.clock = 0;
        self.previous = 0;
        self.crossing = false;
    }

    fn record(&mut self, input: f64, feedback: f64) {
        let sample = (input * TAP_SCALE + f64::from(self.previous) * feedback) as i32;
        self.clock = self.clock.wrapping_add(1);
        self.crossing = crossed(self.line.at(0), sample);
        if self.crossing {
            self.crossings.push(self.clock);
        }
        self.line.push(sample);
    }

    // Find the tap that would have crossed zero at the same time as the
    // output. Compare the preceding three frames and favor recent ties.
    fn splice(&self, head: &Cursor, speed: f64, bias: f64) -> Option<f64> {
        let width = head.width;
        let stride = 1. + speed;
        let elapsed = (head.since_crossing? + 1) as f64 * stride;
        let offsets = [1., 2., 3.].map(|i| i * stride);
        // Chris scores the three samples recorded at the crossing. At
        // short windows this gives the rough splice its character. Weight
        // the phase-aligned comparison by the remaining window span so
        // wide, sustained intervals still join at the playback phase.
        let tightness = head.tightness();
        // Allow 32 design-rate ticks before the next switch, or a quarter of a
        // very tight window. This bounds repeated searches on loud highs.
        let margin = (speed.abs() * 32.).min(width as f64 * 0.25);
        let usable = if speed > 0. {
            margin..width as f64
        } else {
            0.0..width as f64 - margin
        };
        let mut best = None;
        let mut lowest = f64::INFINITY;
        for rank in 0..head.count {
            if lowest <= rank as f64 * bias {
                break;
            }
            let age = self.clock.wrapping_sub(self.crossings.at(rank)) as usize;
            if age >= width {
                break;
            }
            let delay = age as f64 - elapsed;
            if !usable.contains(&delay) {
                continue;
            }
            let mut score = rank as f64 * bias;
            // The tap center is half a frame past its first sample.
            // Round that center to the nearest recorded frame.
            for (i, (offset, previous)) in offsets.into_iter().zip(head.output).enumerate() {
                let aligned = self.line.at((delay + offset + 1.) as usize);
                let crossing = self.line.at(age + i);
                score += f64::from(previous.abs_diff(aligned)) * (1. - tightness)
                    + f64::from(previous.abs_diff(crossing)) * tightness;
            }
            if score < lowest {
                lowest = score;
                best = Some(delay);
            }
        }
        best
    }

    fn advance(&self, head: &mut Cursor, speed: f64, bias: f64) -> bool {
        let width = head.width;
        head.position -= speed;
        // A velocity reversal can return exactly to the writer. Treat
        // one host-control ULP over the window as the same boundary,
        // bounded by a quarter step so a slow bend never stalls there.
        let tolerance = (width as f64 * f64::from(f32::EPSILON)).min(speed.abs() * 0.25);
        if head.position.abs() <= tolerance {
            head.position = 0.;
        }
        if (head.position - width as f64).abs() <= tolerance {
            head.position = width as f64;
        }
        if (0.0..width as f64).contains(&head.position) {
            return false;
        }
        // Crossings remain valid for later splices until they leave the window.
        head.position = match self.splice(head, speed, bias) {
            Some(delay) => delay,
            None => head.position.rem_euclid(width as f64),
        };
        true
    }

    fn read(&self, position: f64) -> i32 {
        // Increasing delay always moves toward older samples.
        let age = position as usize;
        let samples = [age, age + 1, age + 2, age + 3].map(|index| self.line.at(index));
        let sample = integer_tap_sum(position.fract(), samples) / 2;
        // Extrapolating from the previous two outputs during overload
        // can grow without bound, even with no feedback.
        clip::soft_limit(sample as f64, TAP_SCALE) as i32
    }

    fn shift(&self, head: &mut Cursor, width: usize, speed: f64, bias: f64, movement: f64) -> f64 {
        let entering = head.width != width;
        head.tune(width);
        if self.crossing {
            head.count = (head.count + 1).min(CROSSINGS);
        }
        let old = head.position;
        let splicing = self.advance(head, speed, bias);
        // The writer visits width + 1 slots but the original tap wraps by
        // width. A read on the previous lap is one tick older. Move the
        // whole interpolation window together across that boundary, with
        // the same Tightness weight as the crossing score.
        let slot = (self.clock % (width as u64 + 1)) as f64;
        let wrap = (head.position - slot).clamp(0., 1.);
        let mut sample = self.read(head.position + wrap * head.tightness());
        let [last, previous, _] = head.output;
        if splicing {
            if head.editing == 0 {
                // Chris's one-tick splice halves the new tap with the
                // outgoing slope. Predict only here, never on overload.
                // Both stored samples are bounded by twice full scale.
                let bound = 2 * TAP_SCALE as i32;
                let prediction = (2 * last - previous).clamp(-bound, bound);
                sample = (sample + prediction) / 2;
            } else if entering {
                sample = (sample + last) / 2;
            } else {
                head.outgoing.get_or_insert((old, 0.));
            }
        }
        head.editing = head.editing.saturating_sub(1);
        // Continue the outgoing trajectory for at most 32 ticks or
        // half a lap. Never wrap it across the writer to fill the fade.
        if let Some((position, mix)) = &mut head.outgoing {
            *position = (*position - speed).clamp(0., MAX_WIDTH as f64);
            *mix += (2. * speed.abs() / width as f64).max(1. / 32.);
            if *mix >= 1. {
                head.outgoing = None;
            } else {
                sample = (f64::from(self.read(*position)) * (1. - *mix) + f64::from(sample) * *mix)
                    as i32;
            }
        }
        if movement < 1. {
            // A tiny upward bend can wrap to the oldest tap. Keep the
            // head moving, but approach the current recording continuously.
            let center = self.read(0.);
            sample = (f64::from(center) * (1. - movement) + f64::from(sample) * movement) as i32;
        }
        head.since_crossing = if crossed(last, sample) {
            Some(0)
        } else {
            head.since_crossing
                .map(|age| age + 1)
                .filter(|age| *age < width)
        };
        head.output = [sample, last, previous];
        f64::from(sample)
    }
}

/// GlitchShifter and TripleSpread share the pitch reader. Each
/// channel chooses its own splice and keeps a fixed recording history.
#[derive(Debug, Default)]
pub struct Shifter {
    channels: [Channel; 2],
    noise: noise::Stereo,
    heads: [[Cursor; 2]; 2],
    width: ramp::Crossfade<usize>,
    emphasis: Emphasis,
    speed: ramp::Levels<2>,
    pitch: ramp::Controls<3>,
}

#[derive(Debug, Clone, Copy)]
pub struct Tuning {
    /// Extra source frames read per output frame. Zero is unison.
    pub speeds: [f64; 2],
    pub tightness: f32,
    pub feedback: f64,
}

impl Shifter {
    pub fn reset(&mut self) {
        self.channels.iter_mut().for_each(Channel::reset);
        self.noise = Default::default();
        self.heads = Default::default();
        self.width = Default::default();
        self.emphasis = Emphasis::default();
        self.pitch = Default::default();
        self.speed = Default::default();
    }

    pub fn render(
        &mut self,
        precision: Precision,
        tuning: Tuning,
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let width = window_width(tuning.tightness);
        let [left_speed, right_speed] = tuning
            .speeds
            .map(|x| x.clamp(-0.75, MAX_STRIDE as f64 - 1.));
        // A positive speed wraps at the write head, while a negative
        // speed stays near it. Resolve their common limit at unison over
        // one tick of travel per full recording window (0.0265 cents).
        // Follow the target, so a rapid sweep across zero does not
        // trigger an isolated, one-sample return to the center tap.
        let [l_motion, r_motion] = [left_speed, right_speed].map(|speed| {
            let drift = (speed.abs() * MAX_WIDTH as f64).min(1.);
            drift * drift * (3. - 2. * drift)
        });
        let bias = f64::from(tuning.tightness).powf(3.0);
        for (l, r) in left.iter_mut().zip(right) {
            // Smooth the actual playback ratios after applying stepped notes.
            // A brief edit should not leave a long offset in the read head.
            let speeds = self.speed.follow([left_speed, right_speed], 44100.);
            let [feedback, l_motion, r_motion] = self
                .pitch
                .follow([tuning.feedback, l_motion, r_motion], 44100.);
            let dry = self.noise.input(*l, *r);
            let input = self.emphasis.process(dry);
            for (channel, x) in self.channels.iter_mut().zip(input) {
                channel.record(x, feedback);
            }
            let output = self
                .width
                .render_with(width, 44100., &mut self.heads, |size, heads| {
                    std::array::from_fn(|ch| {
                        self.channels[ch].shift(
                            &mut heads[ch],
                            size,
                            speeds[ch],
                            bias,
                            [l_motion, r_motion][ch],
                        )
                    })
                });
            let wet = std::array::from_fn(|ch| {
                self.channels[ch].previous = output[ch] as i32;
                f64::from(self.channels[ch].previous) / TAP_SCALE
            });
            [*l, *r] = self.noise.output(wet, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn held_splices_predict_for_one_tick_only() {
        let mut channel = Channel::default();
        for _ in 0..32 {
            channel.line.push(800);
        }
        let mut head = Cursor {
            width: 16,
            output: [300, 200, 100],
            ..Cursor::default()
        };
        // The extrapolated sample is 400, halfway to the new tap.
        assert_eq!(channel.shift(&mut head, 16, 1., 0., 1.), 600.);
        assert_eq!(channel.shift(&mut head, 16, 1., 0., 1.), 800.);
        assert!(head.outgoing.is_none());
    }

    #[test]
    fn a_splice_cannot_extrapolate_beyond_the_output_ceiling() {
        let channel = Channel::default();
        let limit = 2 * TAP_SCALE as i32;
        for last in [limit, -limit] {
            let mut head = Cursor {
                width: 16,
                output: [last, -last, 0],
                ..Cursor::default()
            };
            assert_eq!(
                channel.shift(&mut head, 16, 1., 0., 1.),
                f64::from(last) / 2.
            );
            assert_eq!(channel.shift(&mut head, 16, 1., 0., 1.), 0.);
        }
    }

    #[test]
    fn fractional_delays_keep_moving_towards_older_samples() {
        let mut channel = Channel::default();
        for i in 1..=10 {
            channel.line.push(100 * i);
        }
        for (position, expected) in [(0., 950), (0.25, 925), (0.5, 900), (0.75, 875), (1., 850)] {
            assert_eq!(channel.read(position), expected);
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
                let sample = channel.read(position);
                assert_eq!(sample.signum(), extreme.signum());
                assert!((TAP_SCALE..2. * TAP_SCALE).contains(&f64::from(sample.abs())));
            }
        }
    }

    #[test]
    fn crossings_expire_by_age_and_the_newest_match_wins_after_wrap() {
        let mut channel = Channel {
            clock: 2,
            ..Channel::default()
        };
        let mut head = Cursor {
            width: 16,
            since_crossing: Some(0),
            count: CROSSINGS,
            ..Cursor::default()
        };
        for age in (0..=CROSSINGS as u64).rev() {
            channel.crossings.push(channel.clock.wrapping_sub(age * 4));
        }
        // Age zero cannot align with a previous output. At age four
        // the matching signal has advanced one sample since crossing.
        assert_eq!(channel.splice(&head, 0., 0.), Some(3.));
        channel.clock += 16;
        assert_eq!(channel.splice(&head, 0., 0.), None);
        head.tune(128);
        assert_eq!(channel.splice(&head, 0., 0.), None);
    }

    #[test]
    fn oldest_candidate_has_room_to_score_all_three_frames_at_four_times_speed() {
        let mut channel = Channel {
            clock: MAX_WIDTH as u64,
            ..Channel::default()
        };
        let head = Cursor {
            width: MAX_WIDTH,
            since_crossing: Some(0),
            count: 1,
            ..Cursor::default()
        };
        channel.crossings.push(1);
        let width = window_width(0.);
        assert_eq!(width, MAX_WIDTH);
        assert_eq!(channel.splice(&head, 3., 0.), Some((MAX_WIDTH - 5) as f64));
        assert_eq!(channel.read(MAX_WIDTH as f64 - 1e-6), 0);
    }
}
