//! Capacitor · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, clip, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Capacitor",
    "rscapa",
    &[
        Parameter::new("Lowpass", 1.0),
        Parameter::new("Highpass", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

use airwindows_dsp::capacitor::{Bank, Controls};

#[derive(Default)]
struct State {
    bank: Bank,
    controls: Controls,
    noise: noise::Stereo,
}
impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [low, high, wet] = params.map(f64::from);

        let speeds = self.controls.chase(low, high, wet);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let [low, high, wet] = self.controls.advance(speeds);

            let filtered = self.bank.process(input, [low; 2], [high; 2]);
            // Only the dry copy rounds to float before the blend.
            let frame = std::array::from_fn(|i| {
                clip::working_sample(input[i], precision) * (1.0 - wet) + filtered[i] * wet
            });

            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
