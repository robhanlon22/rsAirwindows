//! Acceleration · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise, vinyl};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Calibrated<State, 2, airwindows_dsp::resample::Unity, 44100>,
        2,
    >,
    metadata::METADATA
);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    channels: [vinyl::Limiter; 2],
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [limit, wet] = params.map(f64::from);
        let intensity = limit.powf(3.) * 32.;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| {
                let channel = &mut self.channels[i];
                let (limited, sense) = channel.limit(dry[i], intensity);
                channel.smooth(limited, sense)
            });
            [*l, *r] = self.noise.output(math::mix(dry, frame, wet), precision);
        }
    }
}
