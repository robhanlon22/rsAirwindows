//! OneCornerClip · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise};
use metadata::{DEFAULT_VOICING, UNITY};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 5>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    // Preserve the asymmetrical onset's physical duration. No delay on
    // this clipper, so both spacings see the very same native dry frame.
    channels: airwindows_dsp::clip::Timed<[Channel; 2], 3, false>,
}

#[derive(Debug, Default)]
struct Channel {
    previous: f64,
    positive: Corner,
    negative: Corner,
}

#[derive(Debug, Default)]
struct Corner {
    threshold: f64,
    target: f64,
}

impl Corner {
    fn set_threshold(&mut self, threshold: f64) {
        if self.threshold != threshold {
            self.threshold = threshold;
            self.target = threshold;
        }
    }

    fn round(&mut self, previous: f64, voicing: f64) -> f64 {
        if voicing == 1.0 {
            if self.threshold == 0.0 {
                // Even denormal noise can keep triggering a zero threshold.
                self.target = math::release(previous);
                return self.target;
            }
            if previous * self.threshold <= 0.0 {
                // After a reversal, a target across zero would clip
                // silence to the previous sample indefinitely.
                self.target = self.threshold;
                return previous;
            }
        }
        self.target = previous * voicing + self.threshold * (1.0 - voicing);
        self.target
    }
}

impl Channel {
    fn clip(&mut self, mut sample: f64, voicing: f64) -> (f64, bool) {
        let high = sample > self.positive.target;
        if high {
            sample = self.positive.round(self.previous, voicing);
        } else {
            self.positive.target = self.positive.threshold;
        }
        // The negative test sees the result of rounding a positive corner.
        let low = sample < self.negative.target;
        if low {
            sample = self.negative.round(self.previous, voicing);
        } else {
            self.negative.target = self.negative.threshold;
        }
        self.previous = sample;
        (sample, high || low)
    }
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[input, positive, negative, voice, mix] = params;
        // Recognize the two special settings at the host's precision,
        // before widening the normalized controls for the DSP.
        let gain = if input == UNITY {
            1.0
        } else {
            10.0_f64.powf((f64::from(input) * 36.0 - 12.0) / 20.0)
        };
        let voicing = if voice == DEFAULT_VOICING {
            0.6180339887498949
        } else {
            f64::from(voice)
        };
        self.channels.prepare(sample_rate);
        let wet = f64::from(mix);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let [a, b, engaged] = self.channels.process_frame(|channels| {
                for channel in &mut *channels {
                    channel.positive.set_threshold(f64::from(positive));
                    channel.negative.set_threshold(-f64::from(negative));
                }
                let (a, left) = channels[0].clip(dry[0] * gain, voicing);
                let (b, right) = channels[1].clip(dry[1] * gain, voicing);
                [a, b, if left || right { 1. } else { 0. }]
            });
            if gain == 1.0 && engaged == 0.0 {
                self.noise.advance();
                continue;
            }
            [*l, *r] = self.noise.output(math::mix(dry, [a, b], wet), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clipped_polarity_reversal_cannot_hold_dc_for_the_rest_of_the_block() {
        for precision in [Precision::Double, Precision::Single] {
            let mut state = State::default();
            let mut left = [0.0; 1024];
            left[..2].copy_from_slice(&[-0.4, 0.8]);
            let mut right = left.map(|x| -x);
            state.render(
                precision,
                44_100.0,
                &[1.0 / 3.0, 0.5, 0.5, 1.0, 1.0],
                &mut left,
                &mut right,
            );
            for sample in left[2..].iter().chain(&right[2..]) {
                assert!(sample.abs() < 1e-6, "{precision:?} held {sample}");
            }
        }
    }
}
