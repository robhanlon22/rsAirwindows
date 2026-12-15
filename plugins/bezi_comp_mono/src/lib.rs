//! BeziCompMono · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter,
    bezi::{Compression, Envelope},
    clip::ClipOnly2,
    noise,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::mono::<State, _>(
    "BeziCompMono",
    "rsbzcm",
    &[
        Parameter::new("Comp", 0.5),
        Parameter::new("Speed", 0.5),
        Parameter::new("Dry/Wet", 0.5),
    ],
)
.with_latency(1);

#[derive(Debug)]
struct State {
    envelope: Envelope,
    clip: ClipOnly2,
    seed: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            envelope: Envelope::default(),
            clip: ClipOnly2::default(),
            seed: 123_456_789,
        }
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        _precision: airwindows_dsp::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        _right: &mut [f64],
    ) {
        let settings = Compression::new(*params, sample_rate);
        for sample in left {
            let dry = noise::denormal(*sample, self.seed);
            let gain = self.envelope.gain(dry.abs(), &settings);
            let mut output = self.clip.process(settings.apply(dry, gain));

            // BeziCompMono applies float dither in both precision modes.
            noise::xorshift(&mut self.seed);
            noise::dither(&mut output, self.seed, 5.5e-36);
            *sample = output;
        }
    }
}
