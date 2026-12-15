//! ClipOnly3Mod keeps the ClipOnly3 transition curve and gives each
//! delayed frame its own clipping decision. The optional moving ceiling
//! follows the steepest transition on either side of that frame.
#![forbid(unsafe_code)]

use airwindows_dsp::ramp::Smoother;
use airwindows_dsp::{Descriptor, Kernel, Menu, Parameter, Precision, clip::SlewLimits, noise};

const MOVING: Menu = Menu::with_selector(&["Off", "On"], |value, _| usize::from(value >= 0.5));
// At the highest supported host rate (192 kHz) the delay is four frames.
const MAX_DELAY: usize = 4;

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ClipOnly3Mod",
    "rsC3md",
    &[Parameter::new("Moving Ceiling", 0.0).menu(MOVING)],
)
.variant_of("ClipOnly3")
.with_rate_dependent_latency(latency, 1);

fn latency(rate: f64) -> u32 {
    ((rate / 44_100.0) as u32).clamp(1, MAX_DELAY as u32)
}

#[derive(Clone, Copy, Default)]
struct Frame {
    level: f64,
    // The signed threshold crossed on entry, or zero for a clean sample.
    onset: f64,
}

impl Frame {
    fn enter(input: f64, previous: f64, weight: f64, threshold: f64) -> Self {
        if input.abs() <= threshold {
            return Self {
                level: input,
                onset: 0.0,
            };
        }
        let onset = threshold.copysign(input);
        Self {
            level: onset * weight + previous * (1.0 - weight),
            onset,
        }
    }

    fn release(self, window: &[Self], input: f64, weight: f64, ceiling: f64) -> f64 {
        if self.onset == 0.0 {
            return self.level;
        }
        // A peak still moving outwards holds the ceiling. On the way back,
        // interpolate toward the next input, limiting opposite-polarity spikes.
        let mean = window.iter().map(|frame| frame.level).sum::<f64>() / window.len() as f64;
        if (input - mean) * self.onset >= 0.0 {
            ceiling.copysign(self.onset)
        } else {
            self.onset * weight + input.clamp(-ceiling, ceiling) * (1.0 - weight)
        }
    }
}

#[derive(Default)]
struct Channel {
    delay: [Frame; MAX_DELAY],
    slopes: [f64; 2 * MAX_DELAY],
}

impl Channel {
    fn process(
        &mut self,
        input: f64,
        seed: u32,
        limits: SlewLimits,
        cursor: usize,
        mix: f64,
    ) -> f64 {
        let width = limits.spacing as usize;
        let head = cursor % width;
        let weight = 1.0 - f64::from(seed) / noise::UINT_MAX * limits.variation;
        let output = self.delay[head].release(&self.delay[..width], input, weight, limits.ceiling);
        // With one frame of delay the most recent sample has just been
        // resolved. With a longer delay it's still waiting in the ring.
        let previous = if width == 1 {
            output
        } else {
            self.delay[(head + width - 1) % width].level
        };
        let next = Frame::enter(input, output, weight, limits.threshold);
        self.delay[head] = next;
        self.slopes[cursor] = (next.level - previous).abs();
        if mix == 0.0 {
            return output;
        }
        let steepest = self.slopes[..2 * width].iter().copied().fold(0.0, f64::max);
        let ceiling = limits.ceiling / (1.0 + steepest * 1.3986013);
        let limited = output.clamp(-ceiling, ceiling);
        output + (limited - output) * mix
    }
}

struct State {
    channels: [Channel; 2],
    random: noise::Stereo,
    cursor: usize,
    rate: f64,
    ceiling: Smoother,
}

impl Default for State {
    fn default() -> Self {
        Self {
            channels: Default::default(),
            // Keep each channel’s noise sequence in sync with the reference render.
            random: noise::Stereo {
                left: 0x868c_eb93,
                right: 0x12a9_bd37,
            },
            cursor: 0,
            rate: 0.0,
            ceiling: Smoother::default(),
        }
    }
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        _precision: Precision,
        rate: f64,
        &[moving]: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let limits = SlewLimits::clip_only3(latency(rate));
        let target = MOVING.index(moving) as f64;
        if self.rate != rate {
            *self = Self::default();
            self.rate = rate;
            self.ceiling.set(target, 0);
        } else {
            self.ceiling.set(target, (0.005 * rate).round() as usize);
        }
        for (l, r) in left.iter_mut().zip(right) {
            let mix = self.ceiling.advance();
            *l = self.channels[0].process(*l, self.random.left, limits, self.cursor, mix);
            *r = self.channels[1].process(*r, self.random.right, limits, self.cursor, mix);
            self.cursor = (self.cursor + 1) % (2 * limits.spacing as usize);
            self.random.advance();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn impulse_follows_the_reported_delay_in_both_modes() {
        for (rate, delay) in [(44100.0, 1), (88200.0, 2), (144000.0, 3), (192000.0, 4)] {
            assert_eq!(DESCRIPTOR.latency_at(rate), delay);
            for (moving, expected) in [(0.0, 0.8), (1.0, 0.44363037955165235)] {
                let mut effect = (DESCRIPTOR.create)();
                let mut left = [0.0; 8];
                let mut right = [0.0; 8];
                left[1] = 0.8;
                right[1] = -0.8;
                for (l, r) in left.chunks_mut(2).zip(right.chunks_mut(2)) {
                    effect.process(rate, &[moving], l, r);
                }
                for (i, (&l, &r)) in left.iter().zip(&right).enumerate() {
                    let target = if i == 1 + delay as usize {
                        expected
                    } else {
                        0.0
                    };
                    assert!((l - target).abs() < 1e-12 && (r + target).abs() < 1e-12);
                }
            }
        }
    }

    #[test]
    fn moving_ceiling_tracks_four_frames_on_both_sides_of_a_step_at_192k() {
        let mut left = [0.8; 20];
        left[16..].fill(0.0);
        let mut right = [0.0; 20];
        assert_eq!(DESCRIPTOR.display(0, f64::from(0.5_f32.next_down())), "Off");
        assert_eq!(DESCRIPTOR.display(0, 0.5), "On");
        (DESCRIPTOR.create)().process_f32(192000.0, &[0.5], &mut left, &mut right);
        assert_eq!(&left[..4], &[0.0; 4]);
        assert_eq!(&left[4..8], &[f64::from(0.44363037_f32); 4]);
        assert_eq!(&left[8..16], &[f64::from(0.8_f32); 8]);
        assert_eq!(&left[16..], &left[4..8]);
        assert_eq!(right, [0.0; 20]);
    }

    #[test]
    fn clipped_frames_keep_their_sign_and_distinct_neighbors() {
        let mut effect = (DESCRIPTOR.create)();
        let mut left = [1.0, 0.06, 0.35, 0.98, 0.22, 0.81, 0.0, 0.0];
        let mut right = [0.0; 8];
        effect.process(96000.0, &[0.0], &mut left, &mut right);
        assert!((left[2] - 0.90732818).abs() < 1e-8);
        assert_eq!(left[3..], [0.06, 0.35, 0.94, 0.22, 0.81]);
        assert_eq!(right, [0.0; 8]);

        let mut spikes = [2.0, -1e20, 2.0, -1e20, 0.0];
        let mut inverse = spikes.map(|x| -x);
        for signal in [&mut spikes, &mut inverse] {
            effect.reset();
            effect.process(48000.0, &[0.0], signal, &mut [0.0; 5]);
        }
        assert_eq!(spikes, inverse.map(|x| -x));
        assert!((spikes[1] - 0.85353282).abs() < 1e-8);
        assert!(spikes.iter().all(|x| x.abs() <= 0.94));
    }

    #[test]
    fn switching_modes_fades_for_five_ms_even_across_blocks() {
        let mut effect = (DESCRIPTOR.create)();
        let mut run = |moving| {
            let mut signal: [f64; 120] =
                std::array::from_fn(|i| if i % 2 == 0 { 0.8 } else { -0.8 });
            effect.process(48000.0, &[moving], &mut signal, &mut [0.0; 120]);
            signal[119].abs()
        };
        let dry = run(0.0);
        let half = run(1.0);
        let wet = run(1.0);
        assert!(wet < half && half < dry);
        assert!((half - 0.5 * (dry + wet)).abs() < 1e-12);
        assert!((run(0.0) - half).abs() < 1e-12);
        assert_eq!(run(0.0), dry);
    }
}
