//! ZRegion2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise, stages::StereoSilence};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::filters::regions::Clocked<State>,
    metadata::METADATA
);

use airwindows_dsp::filters::{
    drive,
    regions::{Bands, TransposedRegion},
    z::Output,
};

#[derive(Debug, Default)]
struct State {
    silence: StereoSilence,
    region: TransposedRegion,
    output: Output,
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [input, first, last, depth, wet] = params.map(f64::from);
        self.output.tune(rate);
        if left.is_empty() {
            return;
        }
        let trim = drive::input_gain(input);
        let bands = Bands::new(rate, first, last, depth);
        let quiet = self.silence.count_block([left, right]);
        let mut region = self.region.prepare(&bands, left.len(), quiet);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.high_gain_input(*l, *r);
            let bands = region.process(dry.map(|x| x * trim));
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
