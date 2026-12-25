//! BitGlitter · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console::channel::spiral, de_rez, math, noise};
use std::array;

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::ramp::Retraced<airwindows_dsp::resample::Wet<State, 4, 3>, 4, 0b1101>;

type Frame = [f64; 2];

// Both channels capture on the same frame. Keep the raw samples for
// the next transition and round the held pair at most once.
#[derive(Clone)]
struct Hold {
    resolution: f64,
    position: f64,
    value: Frame,
    rounded: Option<Frame>,
}

impl Hold {
    fn new(resolution: f64) -> Self {
        Self {
            resolution,
            position: 0.,
            value: [0.; 2],
            rounded: Some([0.; 2]),
        }
    }

    fn sample(&mut self, input: Frame, rate: f64) -> Frame {
        self.position += rate;
        if self.position > 1. {
            self.position -= 1.;
            // BitGlitter's other interpolation tap stays at zero.
            let next = input.map(|x| x * (1. - self.position));
            let previous = std::mem::replace(&mut self.value, next);
            // Only this frame blends two unrounded captures.
            self.rounded = None;
            return array::from_fn(|i| {
                quantize(previous[i] * 0.5 + next[i] * 0.5, self.resolution)
            });
        }
        *self
            .rounded
            .get_or_insert_with(|| self.value.map(|x| quantize(x, self.resolution)))
    }
}

fn quantize(x: f64, resolution: f64) -> f64 {
    let rounded = de_rez::round_away(x, resolution) * (1. - resolution);
    if rounded.abs() < resolution {
        0.
    } else {
        rounded
    }
}

#[derive(Clone)]
struct Capture {
    full: Hold,
    half: Hold,
    output: Frame,
}

impl Default for Capture {
    fn default() -> Self {
        Self {
            full: Hold::new(0.0016666666666667),
            half: Hold::new(0.0026666666666667),
            output: [0.; 2],
        }
    }
}

#[derive(Default)]
struct State {
    previous: Frame,
    noise: noise::Stereo,
    change: airwindows_dsp::ramp::Crossfade<[f64; 2]>,
    heads: [Capture; 2],
}

impl Capture {
    fn crush(&mut self, shaped: Frame, halfway: Frame, rates: [f64; 2], wet: f64) -> Frame {
        let full = self.full.sample(shaped, rates[0]);
        let half = self.half.sample(halfway, rates[1]);
        let crushed = array::from_fn(|i| (full[i] + half[i]) / 2.);
        let previous = std::mem::replace(&mut self.output, crushed);
        math::mix(crushed, previous, wet * 0.5)
    }
}

// Both trims use the original 14 dB divisor.
fn gain(control: f64) -> f64 {
    10.0_f64.powf((control * 36.0 - 18.0) / 14.0)
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [input, glitter, output, wet] = params.map(f64::from);
        let period = (((glitter + 1.0).powf(7.0) + 2.0) * math::scale(sample_rate)).trunc();
        #[expect(
            clippy::approx_constant,
            reason = "the original rounded ratio sets the second capture clock"
        )]
        let rates = [1.0 / period, 1.61803398875 / period];
        let input_gain = gain(input);
        let output_gain = gain(output);

        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let shaped = dry.map(|x| spiral(x * input_gain));
            let halfway = array::from_fn(|i| (shaped[i] + self.previous[i]) / 2.);
            self.previous = shaped;
            // A new period must not commit a capture to the old head
            // if a one-frame edit returns to its starting clock.
            let crushed =
                self.change
                    .render_with(rates, sample_rate, &mut self.heads, |rates, head| {
                        head.crush(shaped, halfway, rates, wet)
                    });
            let processed = crushed.map(|x| x * output_gain);
            [*l, *r] = self.noise.output(math::mix(dry, processed, wet), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capture_blends_raw_values_and_replaces_the_previous_hold() {
        let mut hold = Capture::default().full;
        let resolution = hold.resolution;
        let rounded = |pair: Frame| pair.map(|x| quantize(x, resolution));
        let silent = [0.; 2];

        // Reaching one does not capture. The next step leaves 3/4
        // of the incoming signal in the hold.
        for _ in 0..2 {
            assert_eq!(hold.sample([1., -1.], 0.5), silent);
        }
        let first = [0.1875, -0.375];
        assert_eq!(
            hold.sample([0.25, -0.5], 0.25),
            rounded(first.map(|x| x * 0.5))
        );
        for _ in 0..3 {
            assert_eq!(hold.sample(silent, 0.25), rounded(first));
        }

        let next = [-0.375, 0.09375];
        let transition = array::from_fn(|i| (first[i] + next[i]) * 0.5);
        assert_eq!(hold.sample([-0.5, 0.125], 0.25), rounded(transition));
        assert_eq!(hold.sample(silent, 0.25), rounded(next));
    }
}
