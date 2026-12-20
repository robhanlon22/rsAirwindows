//! Distance · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise};

// The adaptive slope and both audio feedback delays share one design interval.
type Clocked = airwindows_dsp::resample::Wet<State, 2, 1>;
airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<Clocked,2>, metadata::METADATA);

#[derive(Default)]
struct Channel {
    last: f64,
    slope: f64,
    previous: f64,
    older: f64,
}

impl Channel {
    fn rescale(&mut self, units: f64, keep: f64) {
        self.last *= units * keep;
        self.slope *= units * keep;
        self.previous *= keep;
        self.older *= keep;
    }

    fn process(&mut self, input: f64, slew: f64) -> f64 {
        let slope = input * slew - self.last;
        let change = (slope - self.slope).abs();
        self.slope = slope;
        let damping = (1.0 - change.min(1.5707963267949).sin()).max(0.0);
        self.last += slope * damping;
        let slow = slew / 3.0;
        let fast = change + slew / 2.0;
        let filtered = (self.last / slew + self.older * slow) / (slow + 1.0);
        self.older = self.previous;
        self.previous = (filtered + self.previous * fast) / (fast + 1.0);
        self.previous * (1.0 + slew / 6.0)
    }
}

#[derive(Default)]
struct State {
    previous_slew: f64,
    channels: [Channel; 2],
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [distance, wet] = params.map(f64::from);
        let slew = ((distance * 2.0).powf(3.0) * 12.0 + 0.6) * math::scale(sample_rate);
        // The detector uses slew-scaled units. All four histories
        // feed the output makeup gain. Increasing the distance must
        // not apply that extra gain to stored samples.
        if self.previous_slew > 0.0 && self.previous_slew != slew {
            let units = slew / self.previous_slew;
            let keep = ((6.0 + self.previous_slew) / (6.0 + slew)).min(1.0);
            for channel in &mut self.channels {
                channel.rescale(units, keep);
            }
        }
        self.previous_slew = slew;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|ch| {
                let processed = self.channels[ch].process(dry[ch], slew);
                if wet < 1.0 {
                    dry[ch] * (1.0 - wet) + processed * wet
                } else {
                    processed
                }
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automating_distance_cannot_amplify_history_beyond_makeup_gain() {
        let mut state = State::default();
        for (distance, wet, alternate) in [(1., 1., false), (0., 0., true), (1., 1., true)] {
            let mut left: [f64; 256] =
                std::array::from_fn(|i| if alternate && i % 2 == 1 { -2.0 } else { 2.0 });
            let mut right = left.map(|x| -x);
            state.render(
                airwindows_dsp::Precision::Double,
                44_100.0,
                &[distance, wet],
                &mut left,
                &mut right,
            );
            let ceiling = 2.0 * (1.0 + 96.6 / 6.0);
            assert!(left.iter().chain(&right).all(|x| x.abs() <= ceiling + 1e-9));
        }
    }
}
