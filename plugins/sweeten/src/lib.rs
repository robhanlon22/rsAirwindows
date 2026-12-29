//! Sweeten · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, math, noise, ramp::Gains};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    pre: [[f64; 4]; 2],
    post: [[f64; 4]; 2],
    level: Gains<1>,
}

fn average(mut sample: f64, stages: &mut [f64]) -> f64 {
    for previous in stages {
        sample = (sample + std::mem::replace(previous, sample)) * 0.5;
    }
    sample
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
        // Stack adjacent averages on both sides of the nonlinearity.
        // Clear inactive stages so a rate change cannot replay old audio.
        let count = (math::scale(rate) as usize).clamp(1, 4);
        for bank in self.pre.iter_mut().chain(&mut self.post) {
            bank[count..].fill(0.);
        }
        let attenuation = 10.0 - (f64::from(params[0]) * 10.0).floor();
        let target = 2_f64.powf(-attenuation);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            // Interpolate the actual harmonic amount after the stepped selector.
            let [amount] = self.level.follow([target], rate);
            let output = std::array::from_fn(|i| {
                let filtered = average(input[i], &mut self.pre[i][..count]);
                // Limit before every postfilter can replay a large square.
                let harmonic = clip::soft_limit(filtered * filtered * amount, 8.);
                input[i] - average(harmonic, &mut self.post[i][..count])
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[test]
fn changing_the_sample_rate_cannot_restore_old_audio() {
    airwindows_validation::checks::assert_rate_return::<State, _>([1.]);
}
