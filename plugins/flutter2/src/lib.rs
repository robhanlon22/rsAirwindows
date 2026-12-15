//! Flutter2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise, tape};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Flutter2",
    "rsfluu",
    &[
        Parameter::new("Flutter", 0.5),
        Parameter::new("Speed", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    heads: [tape::Transport; 2],
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        for head in &mut self.heads {
            head.reset();
        }
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[depth, speed, wet] = params;
        let flutter = tape::Flutter::standalone(depth, speed, math::scale(sample_rate));
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let frame = flutter.independent(&mut self.heads, dry, &self.noise);
            [*l, *r] = self
                .noise
                .output(math::mix(dry, frame, f64::from(wet)), precision);
        }
    }
}
