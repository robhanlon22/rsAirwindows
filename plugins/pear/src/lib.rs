//! Pear · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise, pear::Pole, stages::StereoDepth};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    depth: StereoDepth<10>,
    poles: [[Pole; 2]; 10],
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[bit_frequency, poles, mix] = params;
        let octave = (math::scale(sample_rate).floor() as i32).clamp(1, 3) - 1;
        let shift = (10.0 - f64::from(bit_frequency) * 10.0 + f64::from(octave)) as i32;
        let frequency = 2.0_f64.powi(-shift);
        // The original loop runs one more stage for any fractional remainder.
        let count = (poles * 10.0).ceil() as usize;
        let wet = f64::from(mix) * 2.0 - 1.0;
        let dry = (2.0 - f64::from(mix) * 2.0).min(1.0);
        let stages = self
            .depth
            .active(&mut self.poles, count, [left, right], Pole::attenuate);
        for (l, r) in left.iter_mut().zip(right) {
            let [dry_l, dry_r] = self.noise.input(*l, *r);
            let (mut a, mut b) = (dry_l, dry_r);
            for [left_pole, right_pole] in stages.iter_mut() {
                a = left_pole.process(a, frequency);
                b = right_pole.process(b, frequency);
            }
            [*l, *r] = self
                .noise
                .output([a * wet + dry_l * dry, b * wet + dry_r * dry], precision);
        }
    }
}

#[test]
fn brief_returns_release_the_quiet_channel() {
    airwindows_validation::checks::assert_depth_release::<State, _>([0.3, 1., 1.], 1);
}
