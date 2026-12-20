//! Hombre · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, clock::Interval, delay::Recording, math, noise, ramp::Crossfade,
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State,2,0b10>, metadata::METADATA);

// At the longest setting the second head reaches
// floor(3.85 * 80.2 + 41) + 14 design frames, under 1600 at 192 kHz.
#[derive(Debug)]
struct State {
    history: Recording<[f64; 2], 1600>,
    motion: Interval,
    taps: Crossfade<[usize; 2]>,
    slide: f64,
    noise: noise::Stereo,
}
impl Default for State {
    fn default() -> Self {
        Self {
            history: Default::default(),
            motion: Default::default(),
            taps: Default::default(),
            slide: 0.421,
            noise: Default::default(),
        }
    }
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        self.history.reset();
        self.motion = Default::default();
        self.taps = Default::default();
        self.slide = 0.421;
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [voicing, wet] = params.map(f64::from);
        let scale = rate / 44100.;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            self.history.push(dry);
            if self.motion.advance(rate) {
                self.slide = self.slide * 0.9997 + voicing * 0.0003;
            }
            let a = self.slide.powf(2.) * 77. + 3.2;
            let b = 3.85 * a + 41.;
            // Quantize the original spacings once, before converting the
            // three taps independently. Width does not follow host samples.
            let read = |i| self.history.at_design(i, scale);
            let tilted = self.taps.render([a as usize, b as usize], rate, |[a, b]| {
                let near = [a, a + 1, a + 2].map(read);
                let far = [b, b + 7, b + 14].map(read);
                std::array::from_fn(|ch| {
                    let near = near[0][ch] * 0.391 + near[1][ch] + near[2][ch] * 0.391;
                    let far = far[0][ch] * 0.918 + far[1][ch] + far[2][ch] * 0.918;
                    (dry[ch] + near * 0.274 - far * 0.629) / 4.
                })
            });
            [*l, *r] = self.noise.output(math::mix(dry, tilted, wet), precision);
        }
    }
}
