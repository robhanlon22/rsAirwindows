//! BeziComp · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel,
    bezi::{Compression, TimedEnvelope},
    clip::TimedClipOnly2,
    noise,
};

type Smoothed = airwindows_dsp::ramp::Continuous<
    State,
    3,
    { u64::MAX },
    airwindows_dsp::ramp::Reversible<0b010>,
>;
airwindows_dsp::plugin!(stereo, Smoothed, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    envelope: TimedEnvelope,
    clip_l: TimedClipOnly2,
    clip_r: TimedClipOnly2,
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
        self.clip_l.prepare(sample_rate);
        self.clip_r.prepare(sample_rate);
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
