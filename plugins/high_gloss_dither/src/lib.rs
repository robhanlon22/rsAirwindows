//! HighGlossDither · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, dither::PhaseClock, listening::HighGloss, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    gloss: HighGloss,
    phase: PhaseClock,
    noise: noise::Stereo,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        _precision: Precision,
        rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        const SCALE: f64 = 8_388_608.0;
        for (l, r) in left.iter_mut().zip(right) {
            let (phase, tick) = self.phase.tick(rate);
            let offset = self.gloss.offset(phase, tick);
            [*l, *r] = self
                .noise
                .input(*l, *r)
                .map(|sample| (sample * SCALE + offset).floor() / SCALE);
        }
    }
}
