//! ConsoleLABuss · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, bass, math, noise, ramp, slew};

airwindows_dsp::plugin!(stereo, airwindows_dsp::resample::RampedSplit<State,1>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    previous: [f64; 2],
    gain: ramp::Control,
    sub: bass::Filter<3>,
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

impl airwindows_dsp::resample::Balance<1> for State {
    fn gains(params: &[f32; 1]) -> [f64; 2] {
        let f = f64::from(params[0].sqrt());
        [2. * f * f * f / 3., 0.]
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
        let target = f64::from(params[0].sqrt());
        let threshold = 0.718 / scale;
        let warp = bass::warp(scale);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let gain = self.gain.at_rate(target, sample_rate);
            let input = self.sub.subtract_at(input, 0.0011, warp);
            let decoded = std::array::from_fn(|i| decode(input[i] * gain) * gain);
            let output = self.limit(decoded, threshold).map(|x| x * gain);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
