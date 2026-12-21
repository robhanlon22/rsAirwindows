//! Bite · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Precision, delay::FractionalTap, math, noise, ramp};

airwindows_dsp::plugin!(
    stereo,
    ramp::Continuous<ramp::Batched<State>, 2>,
    metadata::METADATA
);

#[derive(Default)]
struct State {
    channels: [Window; 2],
    noise: noise::Stereo,
}

// At 192 kHz even the farthest flank needs fewer than 40 host frames
// including interpolation support.
struct Window {
    samples: [f64; 64],
    pos: usize,
}
impl Default for Window {
    fn default() -> Self {
        Self {
            samples: [0.; 64],
            pos: 0,
        }
    }
}
impl Window {
    fn emphasize(&mut self, input: f64, gain: f64, taps: &[FractionalTap; 9]) -> f64 {
        self.pos = (self.pos + 63) % 64;
        self.samples[self.pos] = input;
        let [a, b, c, d, center, f, g, h, i] =
            taps.map(|tap| tap.read(|age| self.samples[(self.pos + age) % 64]));
        // Compare each flank to the four-sample-delayed center. Weight the
        // difference by the deviation from a straight line through the endpoints.
        let recent = (a - center) * (((b + c + d) / 3.0 - (a + center) / 2.0) * gain);
        let older = (i - center) * (((f + g + h) / 3.0 - (center + i) / 2.0) * gain);
        let near = (c - center) * ((d - (c + center) / 2.0) * gain);
        let far = (g - center) * ((f - (center + g) / 2.0) * gain);
        center + (recent + older + near + far).sin() * 8.0
    }
}

impl ramp::Segments<2> for State {
    fn process<'a>(
        &mut self,
        precision: Precision,
        rate: f64,
        segments: impl ExactSizeIterator<Item = ramp::Segment<'a, 2>>,
    ) {
        let center = f64::from(metadata::latency(rate));
        let taps = std::array::from_fn(|i| {
            FractionalTap::new(center + (i as f64 - 4.) * math::scale(rate))
        });

        for (params, left, right) in segments {
            let [amount, level] = params.map(f64::from);
            let gain = (amount * 2.0 - 1.0) * ((1.3 / 44100.0) * 44100.);
            for (l, r) in left.iter_mut().zip(right) {
                let input = self.noise.input(*l, *r);
                let frame = std::array::from_fn(|i| {
                    self.channels[i].emphasize(input[i], gain, &taps) * level
                });
                [*l, *r] = self.noise.output(frame, precision);
            }
        }
    }
}
