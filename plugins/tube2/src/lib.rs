//! Tube2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    console::{Average, curve::Tube},
    math, noise,
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::resample::Serial<State, 2, 96000>, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    pre: Average,
    gain: airwindows_dsp::ramp::Control,
    curve: airwindows_dsp::ramp::Crossfade<Tube>,
    paths: [Path; 2],
}

#[derive(Default, Clone)]
struct Path {
    post: Average,
    previous: [f64; 2],
}

fn asymmetric(sample: f64, pad: f64) -> f64 {
    let x = sample.clamp(-1.0, 1.0) / pad;
    let sharpen = if x < 0.0 {
        1.0 + (-x).sqrt()
    } else {
        1.0 - x.sqrt()
    };
    (x - x * x.abs() * sharpen * 0.25) * pad
}

fn limit_slew(sample: f64, previous: &mut f64, smooth: bool, amount: f64) -> f64 {
    let delta = *previous - sample;
    let x = if smooth {
        (sample + *previous) * 0.5
    } else {
        sample
    };
    *previous = sample;
    let slew = if delta > 0.0 {
        1.0 + delta.sqrt() * 0.5
    } else {
        1.0 - (-delta).sqrt() * 0.5
    };
    let shaped = x - x * x.abs() * slew * amount;
    shaped.clamp(-0.52, 0.52) * 1.923076923076923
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
        let oversampled = math::scale(rate) > 1.9;
        let gain = f64::from(params[0]);
        let tube = Tube::new(params[1], 9.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let gain = self.gain.at_rate(gain, rate);
            let input = input.map(|x| x * gain);
            let filtered = if oversampled {
                self.pre.push(input)
            } else {
                input
            };
            let output = self
                .curve
                .render_with(tube, rate, &mut self.paths, |tube, path| {
                    let driven = filtered.map(|x| asymmetric(x, f64::from(tube.order)));
                    let shaped = driven.map(|x| tube.saturate(x));
                    let output = if oversampled {
                        path.post.push(shaped)
                    } else {
                        shaped
                    };
                    std::array::from_fn(|i| {
                        limit_slew(
                            output[i],
                            &mut path.previous[i],
                            oversampled,
                            tube.attenuation,
                        )
                    })
                });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
