//! Pop2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision, clip, linked::pressure::Envelope, math, noise,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Pop2",
    "rspopd",
    &[
        Parameter::new("Compres", 0.5),
        Parameter::new("Attack", 0.5),
        Parameter::new("Release", 0.5),
        Parameter::new("Drive", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    noise: noise::Stereo,
    detectors: [[Envelope; 2]; 2],
    active: usize,
    clips: [clip::ClipOnly2; 2],
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: Default::default(),
            detectors: [[Envelope::pop2(); 2]; 2],
            active: 0,
            clips: Default::default(),
        }
    }
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [amount, attack, release, drive, wet] = params.map(f64::from);
        let scale = math::scale(sample_rate);
        let threshold = 1.0 - (1.0 - (1.0 - amount).powf(2.0)) * 0.9;
        let attack = (attack.powf(4.0) * 100000.0 + 10.0) * scale;
        let release = (release.powf(5.0) * 2000000.0 + 20.0) * scale;
        let pre = 1.0 / threshold;
        let makeup = pre.sqrt() * drive;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let bank = &mut self.detectors[self.active];
            self.active ^= 1;
            let frame = std::array::from_fn(|i| {
                let input = dry[i] * pre;
                let gain = bank[i].track_pop2(input.abs(), threshold, attack, release);
                self.clips[i].process(input * gain.powf(2.0) * makeup)
            });
            // Only the wet path goes through the one-sample clipper.
            [*l, *r] = self.noise.output(math::mix(dry, frame, wet), precision);
        }
    }
}
