//! DeHiss · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise};

// The slope compares six errors against its own gated output.
// Pass the full-band input untouched when the gate is open. The
// filtered difference already includes the wet control.
impl airwindows_dsp::resample::Direct<2> for State {
    fn direct(input: [f64; 2], _p: &[f32; 2]) -> [f64; 2] {
        input
    }
}
type Clocked = airwindows_dsp::resample::Calibrated<State, 2>;
airwindows_dsp::plugin!(stereo, Clocked, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
}

#[derive(Debug)]
struct Channel {
    stored: f64,
    differences: [f64; 6],
    previous_slope: f64,
    gate: f64,
    raw: f64,
}

impl Default for Channel {
    fn default() -> Self {
        Self {
            stored: 0.0,
            differences: [0.0; 6],
            previous_slope: 0.0,
            gate: 1.0,
            raw: 2.0,
        }
    }
}

impl Channel {
    fn slope(&mut self, input: f64) -> f64 {
        self.differences.copy_within(..5, 1);
        self.differences[0] = input - self.stored;
        let mut sum = self.differences[0];
        let averages: [f64; 5] = std::array::from_fn(|i| {
            sum += self.differences[i + 1];
            sum / (i + 2) as f64
        });
        // Search longest to shortest. Keep the last two record lows,
        // which can differ from the two smallest absolute values.
        let mut best = self.differences[0];
        let mut prior = best;
        for average in averages.into_iter().rev() {
            if average.abs() < best.abs() {
                prior = best;
                best = average;
            }
        }
        (prior + best) / 2.0
    }

    fn update_gate(&mut self, level: f64, threshold: f64) {
        if level > threshold {
            self.gate = 1.0;
            self.raw = 2.0;
        } else {
            if self.raw > 0.0 {
                self.raw -= 0.001;
            }
            self.gate *= 0.999;
            if threshold > 0.0 {
                self.gate += level / threshold * 0.001;
            }
        }
    }

    fn process(&mut self, input: f64, threshold: f64) -> f64 {
        let slope = self.slope(input);
        self.update_gate(input.abs(), threshold);
        // The two-sample slope test must span host block boundaries.
        let previous = std::mem::replace(&mut self.previous_slope, slope);
        if slope.abs() <= threshold && previous.abs() <= threshold {
            self.stored += slope * self.gate;
        } else {
            self.stored = input;
        }
        if self.raw < 1.0 {
            input * self.raw + self.stored * (1.0 - self.raw)
        } else {
            input
        }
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
        let [threshold, wet] = params.map(f64::from);
        let threshold = threshold.powf(9.0);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| self.channels[i].process(dry[i], threshold));
            [*l, *r] = self.noise.output(math::mix(dry, frame, wet), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slope_gate_preserves_a_quiet_transition_across_blocks() {
        let mut input = vec![-0.0019; 2050];
        input[2048] = 0.0019;
        input[2049] = 0.0017;
        let mut whole = input.clone();
        let mut split = input.clone();
        let mut other = input.clone();
        let mut state = State::default();
        let params = [0.5, 1.0];
        state.render(Precision::Double, 44100.0, &params, &mut whole, &mut other);
        state.reset();
        other = input;
        state.render(
            Precision::Double,
            44100.0,
            &params,
            &mut split[..2049],
            &mut other[..2049],
        );
        state.render(
            Precision::Double,
            44100.0,
            &params,
            &mut split[2049..],
            &mut other[2049..],
        );
        assert_eq!(whole[2049], split[2049]);
    }
}
