//! StoneFireComp · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    delay::History,
    filters::kalman,
    linked::pop::{Compression, Compressor},
    math, noise,
    resample::Parallel,
};

type Smoothed = airwindows_dsp::ramp::Continuous<
    State,
    10,
    0b1110001000,
    airwindows_dsp::ramp::Reversible<0b1010001000>,
>;
airwindows_dsp::plugin!(stereo, Smoothed, metadata::METADATA);

type Frame = [f64; 2];

struct Settings {
    fire: Compression,
    stone: Compression,
    fire_trim: f64,
    stone_trim: f64,
    cutoff: f64,
}
impl Settings {
    fn new(params: [f32; 10]) -> Self {
        let [fire, fa, fr, ft, stone, sa, sr, st, range, ratio] = params.map(f64::from);
        Self {
            fire: Compression::new([fire, ratio, fa, fr], 1.),
            stone: Compression::new([stone, ratio, sa, sr], 1.),
            fire_trim: (ft * 2.).powf(3.),
            stone_trim: (st * 2.).powf(3.),
            cutoff: 1. - range.powf(2.),
        }
    }
}

#[derive(Default)]
struct State {
    clock: Parallel<[f32; 10]>,
    // The return filter's center is less than 25 design frames old.
    gains: History<Frame, 32>,
    bass: [kalman::Predictor; 2],
    fire: Compressor,
    stone: Compressor,
    noise: noise::Stereo,
}

impl State {
    fn bands(&mut self, input: Frame, settings: &Settings) -> (Frame, Frame, Frame) {
        let stone: Frame =
            std::array::from_fn(|i| self.bass[i].process(input[i], settings.cutoff) * 0.777);
        let fire: Frame = std::array::from_fn(|i| input[i] - stone[i]);
        let gain = self.fire.gains(fire, &settings.fire, settings.fire_trim);
        let low = self
            .stone
            .process(stone, &settings.stone, settings.stone_trim);
        (stone, gain, low)
    }
}

impl Kernel<10> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            clock: airwindows_dsp::resample::Parallel::prepared(c),
            gains: Default::default(),
            bass: Default::default(),
            fire: Default::default(),
            stone: Default::default(),
            noise: Default::default(),
        }
    }
    fn reset(&mut self) {
        self.clock.reset();
        self.gains.reset();
        self.bass = Default::default();
        self.fire = Compressor::default();
        self.stone = Compressor::default();
        self.noise = noise::Stereo::default();
    }
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.clock.start_full_window(sample_rate);
        let mut last = *params;
        let mut settings = Settings::new(last);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.high_gain_input(*l, *r);
            let output = if sample_rate == 44100. {
                let (stone, gain, low) = self.bands(dry, &settings);
                std::array::from_fn(|i| low[i] + (dry[i] - stone[i]) * gain[i])
            } else {
                // Threshold crossings depend on the phases sampled by
                // the detector. Clock both detectors with the crossover.
                if let Some((input, p)) = self.clock.capture(dry, dry, *params) {
                    if last != p {
                        settings = Settings::new(p);
                        last = p;
                    }
                    let (stone, gain, low) = self.bands(input, &settings);
                    self.gains.push(gain);
                    self.clock
                        .push(std::array::from_fn(|i| low[i] - stone[i] * gain[i]));
                }
                // Reconstruct only the low correction. Interpolate the
                // slow Fire gain at the matching native input time.
                let (correction, aligned) = self.clock.frame();
                let age = self.clock.control_age();
                let j = age as usize;
                let gain = math::mix(self.gains.at(j), self.gains.at(j + 1), age.fract());
                std::array::from_fn(|i| correction[i] + aligned[i] * gain[i])
            };
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
