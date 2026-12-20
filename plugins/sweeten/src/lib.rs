//! Sweeten · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, clip,
    delay::{FractionalTap, Interval},
    math, noise,
    ramp::Gains,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    pre: [Interval; 2],
    post: [Interval; 2],
    level: Gains<1>,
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
        // Both two-point averages span the original physical interval.
        let tap = FractionalTap::new(math::scale(rate));
        let attenuation = 10.0 - (f64::from(params[0]) * 10.0).floor();
        let target = 2_f64.powf(-attenuation);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            // Interpolate the actual harmonic amount after the stepped selector.
            let [amount] = self.level.follow([target], rate);
            let filtered: [f64; 2] = std::array::from_fn(|i| self.pre[i].process(input[i], tap));
            // A large square can otherwise be replayed by every postfilter.
            let harmonic = filtered.map(|x| clip::soft_limit(x * x * amount, 8.0));
            let correction: [f64; 2] =
                std::array::from_fn(|i| self.post[i].process(harmonic[i], tap));
            let output = std::array::from_fn(|i| input[i] - correction[i]);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[test]
fn changing_the_sample_rate_cannot_restore_old_audio() {
    airwindows_validation::checks::assert_rate_return::<State, _>([1.]);
}
