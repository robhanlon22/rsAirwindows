//! Pop2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, linked::pressure::Envelope, math, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 5>, metadata::METADATA);

#[derive(Debug)]
struct State {
    noise: noise::Stereo,
    detectors: [[Envelope; 2]; 2],
    active: usize,
    clip: clip::Timed<Stage, 4>,
}

#[derive(Debug, Default)]
struct Stage {
    clips: [clip::ClipOnly2; 2],
    dry: [f64; 2],
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: Default::default(),
            detectors: [[Envelope::pop2(); 2]; 2],
            active: 0,
            clip: Default::default(),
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
        let attack = attack.powf(4.0) * 100000.0 + 10.0;
        let release = release.powf(5.0) * 2000000.0 + 20.0;
        let pre = 1.0 / threshold;
        let makeup = pre.sqrt() * drive;
        self.clip.prepare(sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.high_gain_input(*l, *r);
            let bank = &mut self.detectors[self.active];
            self.active ^= 1;
            let driven: [f64; 2] = std::array::from_fn(|i| {
                let input = dry[i] * pre;
                let gain = bank[i].track_pop2_at(input.abs(), threshold, attack, release, scale);
                input * gain.powf(2.0) * makeup
            });
            // Every lookahead phase carries its own matching dry sample,
            // even when a mix edit starts at the next buffer boundary.
            let [lwet, rwet, ldry, rdry] = self.clip.process_frame(|stage| {
                let [x, y] = std::mem::replace(&mut stage.dry, dry);
                [
                    stage.clips[0].process(driven[0]),
                    stage.clips[1].process(driven[1]),
                    x,
                    y,
                ]
            });
            [*l, *r] = self
                .noise
                .output(math::mix([ldry, rdry], [lwet, rwet], wet), precision);
        }
    }
}
