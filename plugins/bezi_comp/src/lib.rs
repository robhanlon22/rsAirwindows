//! BeziComp · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter,
    bezi::{Compression, Envelope},
    clip::ClipOnly2,
    noise,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BeziComp",
    "rsbzcp",
    &[
        Parameter::new("Comp", 0.5),
        Parameter::new("Speed", 0.5),
        Parameter::new("Dry/Wet", 0.5),
    ],
)
.with_latency(1);

#[derive(Debug, Default)]
struct State {
    envelope: Envelope,
    clip_l: ClipOnly2,
    clip_r: ClipOnly2,
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: airwindows_dsp::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Compression::new(*params, sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            let [dry_l, dry_r] = self.noise.input(*l, *r);
            let peak = dry_l.abs().max(dry_r.abs());
            let gain = self.envelope.gain(peak, &settings);
            let frame = [
                self.clip_l.process(settings.apply(dry_l, gain)),
                self.clip_r.process(settings.apply(dry_r, gain)),
            ];
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
