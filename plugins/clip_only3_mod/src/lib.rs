//! ClipOnly3Mod keeps the ClipOnly3 transition curve and gives each
//! delayed frame its own clipping decision. The optional moving ceiling
//! follows the steepest transition on either side of that frame.
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    clip::{SlewLimits, Timed},
    noise,
    ramp::Smoother,
};
use metadata::MOVING;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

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

    fn release(self, input: f64, weight: f64, ceiling: f64) -> f64 {
        if self.onset == 0.0 {
            return self.level;
        }
        // A peak still moving outwards holds the ceiling. On the way back,
        // interpolate toward the next input, limiting opposite-polarity spikes.
        if (input - self.level) * self.onset >= 0.0 {
            ceiling.copysign(self.onset)
        } else {
            self.onset * weight + input.clamp(-ceiling, ceiling) * (1.0 - weight)
        }
    }
}

#[derive(Default)]
struct Channel {
    pending: Frame,
    slope: f64,
}

impl Channel {
    fn process(&mut self, input: f64, seed: u32) -> [f64; 2] {
        const LIMITS: SlewLimits = SlewLimits::clip_only3(1);
        let weight = 1. - f64::from(seed) / noise::UINT_MAX * LIMITS.variation;
        let output = self.pending.release(input, weight, LIMITS.ceiling);
        self.pending = Frame::enter(input, output, weight, LIMITS.threshold);
        // These two differences straddle the output by one design tick.
        let slope = (self.pending.level - output).abs();
        let steepest = self.slope.max(slope);
        self.slope = slope;
        let ceiling = LIMITS.ceiling / (1. + steepest * 1.3986013);
        [output, output.clamp(-ceiling, ceiling)]
    }
}

struct State {
    channels: Timed<[Channel; 2], 4>,
    random: noise::Stereo,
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
        let target = MOVING.index(moving) as f64;
        if self.rate != rate {
            *self = Self::default();
            self.rate = rate;
            self.channels.prepare(rate);
            self.ceiling.set(target, 0);
        } else {
            self.ceiling.set(target, (0.005 * rate).round() as usize);
        }
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b, limited_l, limited_r] = self.channels.process_frame(|[a, b]| {
                let [x, x_limited] = a.process(*l, self.random.left);
                let [y, y_limited] = b.process(*r, self.random.right);
                [x, y, x_limited, y_limited]
            });
            // Fade the aligned outputs, so a fractional spacing does not
            // change the 5 ms transition duration.
            let mix = self.ceiling.advance();
            *l = a + (limited_l - a) * mix;
            *r = b + (limited_r - b) * mix;
            self.random.advance();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn impulse_follows_the_reported_delay_in_both_modes() {
        for (rate, delay) in [
            (44100.0, 1),
            (48000.0, 2),
            (88200.0, 2),
            (96000.0, 3),
            (144000.0, 4),
            (192000.0, 5),
        ] {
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
    fn moving_ceiling_tracks_one_design_tick_on_both_sides_of_a_step_at_192k() {
        let mut left = [0.8; 21];
        left[16..].fill(0.0);
        let mut right = [0.0; 21];
        assert_eq!(DESCRIPTOR.display(0, f64::from(0.5_f32.next_down())), "Off");
        assert_eq!(DESCRIPTOR.display(0, 0.5), "On");
        (DESCRIPTOR.create)().process_f32(192000.0, &[0.5], &mut left, &mut right);
        // A 192 kHz design tick spans 4.354 host frames. The fifth
        // frame receives the fractional part of the attenuation.
        assert_eq!(&left[..5], &[0.0; 5]);
        assert_eq!(&left[5..9], &[f64::from(0.44363037_f32); 4]);
        let edge = f64::from(0.8_f32) + (left[5] - f64::from(0.8_f32)) * (192000. / 44100. - 4.);
        assert!((left[9] - edge).abs() < 1e-7);
        assert_eq!(&left[10..16], &[f64::from(0.8_f32); 6]);
        assert_eq!(left[16], left[9]);
        assert_eq!(&left[17..], &left[5..9]);
        assert_eq!(right, [0.0; 21]);
    }

    #[test]
    fn clipped_frames_keep_their_sign_and_distinct_neighbors() {
        let mut effect = (DESCRIPTOR.create)();
        let mut left = [1.0, 0.06, 0.35, 0.98, 0.22, 0.81, 0.0, 0.0];
        let mut right = [0.0; 8];
        effect.process(88200.0, &[0.0], &mut left, &mut right);
        assert!((left[2] - 0.90732818).abs() < 1e-8);
        // Frame 3 is receding at the next design tick. The quiet
        // interleaved neighbor cannot turn that release into a hold.
        assert_eq!(left[3..5], [0.06, 0.35]);
        assert!((left[5] - 0.90728454).abs() < 1e-8);
        assert_eq!(left[6..], [0.22, 0.81]);
        assert_eq!(right, [0.0; 8]);

        let mut spikes = [2.0, -1e20, 2.0, -1e20, 0.0];
        let mut inverse = spikes.map(|x| -x);
        for signal in [&mut spikes, &mut inverse] {
            effect.reset();
            effect.process(44100.0, &[0.0], signal, &mut [0.0; 5]);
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
