//! Tube · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    console::{Average, curve::Tube},
    math, noise,
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::resample::Serial<State, 1, 96000>, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    pre: Average,
    gain: airwindows_dsp::ramp::Control,
    curve: airwindows_dsp::ramp::Crossfade<Tube>,
    post: [Average; 2],
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let oversampled = math::scale(rate) > 1.9;
        let gain = 1.0 + f64::from(params[0]) * 0.2246161992650486;
        let tube = Tube::new(params[0], 5.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let gain = self.gain.at_rate(gain, rate);
            let filtered = if oversampled {
                self.pre.push(input)
            } else {
                input
            };
            let output = self
                .curve
                .render_with(tube, rate, &mut self.post, |tube, post| {
                    let driven = filtered.map(|x| (x * gain).clamp(-1.0, 1.0));
                    let shaped = driven.map(|x| tube.saturate(x));
                    if oversampled {
                        post.push(shaped)
                    } else {
                        shaped
                    }
                });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
