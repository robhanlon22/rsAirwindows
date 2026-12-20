//! TapeDustFix · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise, resample};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Clocked = resample::Calibrated<State, 2, State, 44100, resample::Blend<1>>;
type Effect = airwindows_dsp::ramp::Continuous<Clocked, 2>;

#[derive(Debug, Default)]
struct State {
    channels: [Channel; 2],
    negative: bool,
    noise: noise::Stereo,
}

// At full Dust the depth reaches 5 + 2 + 1 samples.
#[derive(Debug, Default)]
struct Channel {
    history: [f64; 8],
}

impl Channel {
    fn process(&mut self, sample: f64, seed: u32, range: f64, negative: bool) -> f64 {
        let change = (sample - self.history[0]).abs();
        self.history.copy_within(..7, 1);
        self.history[0] = sample;

        let random = f64::from(seed) / noise::UINT_MAX;
        let depth = random * range + range * 0.4 + 1.0;
        let grain = random * ((1.0 - change) * range * 0.002);
        let mut output = if negative { -grain } else { grain };
        let mut remaining = depth;
        for &value in &self.history {
            let gain = remaining.min(1.0);
            remaining -= gain;
            output += value * (gain / depth);
        }
        output
    }
}

// Every draw includes at least this fraction of the current sample.
// Carry it at host bandwidth. Only the random remainder and the other
// taps need the design clock, even as Dust moves through zero.
fn direct_share(dust: f64) -> f64 {
    1. / (1. + 7. * dust * dust)
}

impl resample::Direct<2> for State {
    fn direct(input: [f64; 2], p: &[f32; 2]) -> [f64; 2] {
        let [dust, wet] = p.map(f64::from);
        let gain = 1. - wet * (1. - direct_share(dust));
        input.map(|x| x * gain)
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [dust, _] = params.map(f64::from);
        let range = dust.powf(2.0) * 5.0;
        let share = direct_share(dust);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let [left, right] = &mut self.channels;
            let processed = [
                left.process(dry[0], self.noise.left, range, self.negative),
                right.process(dry[1], self.noise.right, range, self.negative),
            ];
            self.negative = !self.negative;
            let residual = std::array::from_fn(|i| processed[i] - dry[i] * share);
            [*l, *r] = self.noise.output_decorrelated(residual, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Channel;

    #[test]
    fn maximum_depth_reads_eight_samples_even_after_zero_dust() {
        let mut channel = Channel::default();
        for i in 1..=7 {
            let x = f64::from(i);
            assert_eq!(channel.process(x, u32::MAX, 0., false), x);
        }
        // Unit changes cancel the grain, leaving only the weighted sum.
        assert_eq!(channel.process(8., u32::MAX, 5., false), 4.5);
        assert_eq!(channel.process(9., u32::MAX, 5., false), 5.5);
    }

    #[test]
    fn fractional_depth_weights_only_the_oldest_sample_partially() {
        let mut channel = Channel::default();
        for x in [1., 2., 3.] {
            channel.process(x, 0, 0., false);
        }
        // Zero random contribution and range 3.75 give a depth of 2.5.
        assert_eq!(
            channel.process(4., 0, 3.75, false),
            4. * 0.4 + 3. * 0.4 + 2. * 0.2
        );
    }
}
