//! Hombre · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, clock::Interval, delay::PreparedHistory, math, noise, ramp::Crossfade,
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State,2,0b10>, metadata::METADATA);

// At the longest setting the second head reaches
// floor(3.85 * 80.2 + 41) + 14 design frames, under 1600 at 192 kHz.
#[derive(Debug)]
struct State {
    grid: airwindows_dsp::delay::DelayGrid,
    history: PreparedHistory<[f64; 2], 1600>,
    motion: Interval,
    taps: Crossfade<[usize; 2]>,
    banks: [airwindows_dsp::delay::TapBank<2, 3, [usize; 2]>; 2],
    slide: f64,
    noise: noise::Stereo,
}
impl Default for State {
    fn default() -> Self {
        Self::prepared(airwindows_dsp::Preparation::default())
    }
}

impl Kernel<2> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            grid: Default::default(),
            history: PreparedHistory::prepared(c),
            motion: Default::default(),
            taps: Default::default(),
            banks: Default::default(),
            slide: 0.421,
            noise: Default::default(),
        }
    }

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
        let grid = self.grid.retune(rate);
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
            let frames = self.history.recorded();
            let tilted = self.taps.render_with(
                [a as usize, b as usize],
                rate,
                &mut self.banks,
                |[a, b], bank| {
                    let [near, far] =
                        bank.tune(grid, [a, b], || [[a, a + 1, a + 2], [b, b + 7, b + 14]]);
                    let read = |row: &[airwindows_dsp::delay::DelayTap; 3]| {
                        std::array::from_fn::<_, 3, _>(|i| frames.stereo(&row[i]))
                    };
                    let near = read(near);
                    let far = read(far);
                    std::array::from_fn(|ch| {
                        let near = near[0][ch] * 0.391 + near[1][ch] + near[2][ch] * 0.391;
                        let far = far[0][ch] * 0.918 + far[1][ch] + far[2][ch] * 0.918;
                        (dry[ch] + near * 0.274 - far * 0.629) / 4.
                    })
                },
            );
            [*l, *r] = self.noise.output(math::mix(dry, tilted, wet), precision);
        }
    }
}
