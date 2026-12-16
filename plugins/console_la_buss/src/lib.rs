//! ConsoleLABuss · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision, bass, console::strip::LinearControl, math, noise, ramp, slew,
};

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

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    previous: [f64; 2],
    sub: bass::Filter<3>,
    gain: LinearControl,
}

fn decode(sample: f64) -> f64 {
    let x = sample.clamp(-2.8, 2.8);
    x * 2.0 / (3.0 - x.abs())
}

impl State {
    // Unlike MC and MD, LA stores the clamped reference but sends
    // the unrestricted result of the slew limit to the master gain.
    fn limit(&mut self, input: [f64; 2], threshold: f64) -> [f64; 2] {
        std::array::from_fn(|i| {
            let last = self.previous[i];
            let output = slew::limit(input[i], last, input[i] - last, threshold * last.cos());
            self.previous[i] = output.clamp(-1., 1.);
            output
        })
    }
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = math::scale(sample_rate);
        self.gain.set(f64::from(params[0].sqrt()));
        let threshold = 0.718 / scale;
        let trim = 0.0011 / scale;
        for (l, r, ramp) in ramp::frames(left, right) {
            let input = self.noise.input(*l, *r);
            let gain = self.gain.at(ramp);
            let input = self.sub.subtract(input, trim);
            let decoded = std::array::from_fn(|i| decode(input[i] * gain) * gain);
            let output = self.limit(decoded, threshold).map(|x| x * gain);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
