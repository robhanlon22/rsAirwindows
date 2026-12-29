//! Bite · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Precision, noise, ramp};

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

// The edge moves up in frequency as the project rate rises.
#[derive(Default)]
struct Window([f64; 9]);

impl Window {
    fn emphasize(&mut self, input: f64, gain: f64) -> f64 {
        self.0.rotate_right(1);
        self.0[0] = input;
        let [a, b, c, d, center, f, g, h, i] = self.0;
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
        let scale = (1.3 / 44_100.) * rate;
        for (params, left, right) in segments {
            let [amount, level] = params.map(f64::from);
            let gain = (amount * 2.0 - 1.0) * scale;
            for (l, r) in left.iter_mut().zip(right) {
                let input = self.noise.input(*l, *r);
                let frame =
                    std::array::from_fn(|i| self.channels[i].emphasize(input[i], gain) * level);
                [*l, *r] = self.noise.output(frame, precision);
            }
        }
    }
}
