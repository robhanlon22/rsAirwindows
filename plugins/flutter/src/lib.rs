//! Flutter · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, delay::modulation::Playback, noise, tape};

type Effect = airwindows_dsp::ramp::Continuous<State, 1, 1, airwindows_dsp::ramp::Reversible<1>>;
airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    head: Playback<1024>,
    motion: tape::LinkedMotion,
    noise: noise::Stereo,
}

impl Kernel<1> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            head: Playback::prepared(c),
            motion: Default::default(),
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
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = tape::LinkedSettings::new(params[0], 1.);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let frame = self.head.process(dry, sample_rate, 1., |seed| {
                [self.motion.offset(seed.left, &settings); 2]
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
