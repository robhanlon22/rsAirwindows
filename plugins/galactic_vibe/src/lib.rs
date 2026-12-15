//! GalacticVibe · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision, math, noise, reverb::galactic::Vibrato,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "GalacticVibe",
    "rsglvb",
    &[Parameter::new("Drift", 0.0), Parameter::new("Dry/Wet", 1.0)],
);

#[derive(Debug, Default)]
struct State {
    vibrato: Vibrato,
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [drift, wet] = params.map(f64::from);
        let drift = drift.powf(3.0) * 0.001;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let modulated = self.vibrato.process(dry, drift, self.noise.left);
            [*l, *r] = self.noise.output(math::mix(dry, modulated, wet), precision);
        }
    }
}
