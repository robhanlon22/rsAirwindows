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
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            envelope: TimedEnvelope::prepared(c),
            clip_l: Default::default(),
            clip_r: Default::default(),
            noise: Default::default(),
        }
    }
    fn reset(&mut self) {
        self.envelope.reset();
        self.clip_l = Default::default();
        self.clip_r = Default::default();
        self.noise = Default::default();
    }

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
            let compressed = self.envelope.frame([dry_l, dry_r], &settings);
            let frame = [
                self.clip_l.process(compressed[0]),
                self.clip_r.process(compressed[1]),
            ];
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
