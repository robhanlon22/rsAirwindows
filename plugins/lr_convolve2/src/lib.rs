//! LRConvolve2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math::Soar, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State,1>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
}

fn gated_mean([l, r]: [f64; 2], soar: Soar) -> f64 {
    // Both inputs contribute their sign. A missing input has no polarity.
    if r == 0. {
        return 0.;
    }
    let input = if r < 0. { -l } else { l };
    soar.match_level(input, soar.level(r))
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let soar = Soar::new(f64::from(params[0]));
        for (l, r) in left.iter_mut().zip(right) {
            let input = [*l, *r].map(noise::flush_tiny);
            let output = gated_mean(input, soar);
            [*l, *r] = self.noise.output([output; 2], precision);
        }
    }
}
