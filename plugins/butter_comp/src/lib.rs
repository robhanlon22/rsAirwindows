//! ButterComp · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, linked::butter, math, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    channels: [butter::Channel<1>; 2],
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
        let &[compress, wet] = params;
        let settings = butter::Settings::new(compress, math::scale(sample_rate));
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| self.channels[i].fixed(dry[i], &settings));
            [*l, *r] = self
                .noise
                .output(math::mix(dry, frame, f64::from(wet)), precision);
        }
    }
}
