//! ZRegion2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise, ramp, stages::StereoSilence};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

use airwindows_dsp::filters::{
    drive,
    regions::{Bands, RampedRegion},
    z::Output,
};

#[derive(Debug, Default)]
struct State {
    block_tail: usize,
    silence: StereoSilence,
    region: RampedRegion,
    output: Output,
    controls: ramp::Targets<3>,
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn set_block_tail(&mut self, frames: usize) {
        self.block_tail = frames;
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let span = ramp::Span::take(&mut self.block_tail, left.len());
        let [input, first, last, poles, mix] = params.map(f64::from);
        let gain = drive::input_gain(input);
        let controls = self.controls.update_in(span, [gain, poles, mix]);
        let gains = self
            .region
            .tune_in(span, &Bands::new(rate, first, last, poles));
        self.output.tune(rate);
        for (l, r, step) in span.frames(left, right) {
            let quiet = self.silence.count_frame([*l, *r]);
            let dry = self.noise.high_gain_input(*l, *r);
            let [trim, depth, wet] = controls.at(step);
            let bands = self
                .region
                .process(dry.map(|x| x * trim), &gains, depth, step, quiet);
            let shaped = self.output.process(bands);
            [*l, *r] = self.noise.output(math::mix(dry, shaped, wet), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inactive_tunings_cannot_change_the_returning_bands() {
        for precision in [Precision::Single, Precision::Double] {
            for gap in [1, 2047, 2048] {
                for prime in [false, true] {
                    let render = |last| {
                        let mut fx = State::default();
                        let active = [0.1, 0.25, 0.1875, 1., 1.];
                        let mut process = |params: &[f32; 5], sample: f64| {
                            let mut l = [sample];
                            let mut r = [-sample];
                            fx.render(precision, 44100., params, &mut l, &mut r);
                            [l[0], r[0]]
                        };
                        if prime {
                            for i in 0..128 {
                                process(
                                    &active,
                                    0.125
                                        * (std::f64::consts::TAU * 1000. * f64::from(i) / 44100.)
                                            .cos(),
                                );
                            }
                        }
                        // Complete each ramp in one frame. Last varies symmetrically
                        // around First, so the active stage sees identical gain.
                        for _ in 0..gap {
                            process(&[0.1, 0.25, last, 0., 1.], 0.125);
                        }
                        std::array::from_fn::<_, 128, _>(|_| process(&active, 1e-20))
                    };
                    let reference = render(0.1875);
                    assert!(reference.iter().flatten().any(|x| x.abs() > 1e-5));
                    assert_eq!(
                        reference,
                        render(0.3125),
                        "{precision:?} prime={prime} frames={gap}"
                    );
                }
            }
        }
    }
}
