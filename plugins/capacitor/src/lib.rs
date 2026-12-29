//! Capacitor · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    capacitor::{Bank, Controls},
    clip, noise,
};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Retraced<State, 3>,
    metadata::METADATA
);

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
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [low, high, wet] = params.map(f64::from);

        self.controls.set_at(low, high, wet, rate);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let [low, high, wet] = self.controls.advance();

            // Only the chase runs in seconds. The three-way rotation
            // gives the high-pass its notch at one third of the host rate.
            let filtered = self.bank.process(input, [low; 2], [high; 2]);
            // Only the dry copy rounds to float before the blend.
            let frame = std::array::from_fn(|i| {
                clip::working_sample(input[i], precision) * (1.0 - wet) + filtered[i] * wet
            });

            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
