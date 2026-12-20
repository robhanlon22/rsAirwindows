//! GalacticVibe · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, delay::modulation::Playback, noise, reverb::galactic::Drift,
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State,2,0b10>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    motion: Drift,
    head: Playback<1280>,
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            motion: Default::default(),
            head: Playback::prepared(c),
            noise: Default::default(),
        }
    }

    fn reset(&mut self) {
        self.head.reset();
        self.motion = Default::default();
        self.noise = Default::default();
    }
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [drift, wet] = params.map(f64::from);
        let drift = drift.powf(3.0) * 0.001;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            // The 257-slot forward ring reads one slot after the write.
            let modulated = self.head.process(dry, sample_rate, wet, |seed| {
                self.motion
                    .offsets(drift, seed.left)
                    .map(|offset| 256. - offset)
            });
            [*l, *r] = self.noise.output(modulated, precision);
        }
    }
}
