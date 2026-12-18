//! Sweeten · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, console::Average, math, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    pre: [Average; 4],
    post: [Average; 4],
}

fn smooth(stages: &mut [Average], frame: [f64; 2]) -> [f64; 2] {
    stages
        .iter_mut()
        .fold(frame, |frame, stage| stage.push(frame))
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
        let stages = (math::scale(rate) as usize).clamp(1, 4);
        // Discard the filters that this block skips before a later
        // increase in rate can reintroduce their previous samples.
        if !left.is_empty() {
            self.pre[stages..].fill_with(Average::default);
            self.post[stages..].fill_with(Average::default);
        }
        let attenuation = 10.0 - (f64::from(params[0]) * 10.0).floor();
        let amount = 2_f64.powf(-attenuation);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let filtered = smooth(&mut self.pre[..stages], input);
            // A large square can otherwise be replayed by every postfilter.
            let harmonic = filtered.map(|x| clip::soft_limit(x * x * amount, 8.0));
            let correction = smooth(&mut self.post[..stages], harmonic);
            let output = std::array::from_fn(|i| input[i] - correction[i]);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[test]
fn changing_the_sample_rate_cannot_restore_old_audio() {
    airwindows_validation::checks::assert_rate_return::<State, _>([1.]);
}
