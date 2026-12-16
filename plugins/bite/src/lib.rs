//! Bite · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

#[derive(Default)]
struct State {
    channels: [Window; 2],
    noise: noise::Stereo,
}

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

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [amount, level] = params.map(f64::from);
        let gain = (amount * 2.0 - 1.0) * ((1.3 / 44100.0) * rate);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| self.channels[i].emphasize(input[i], gain) * level);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
