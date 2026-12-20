//! ConsoleX's parallel tone and dynamics paths. Channel encodes before
//! the last cut pair. Buss decodes after the first and ramps all three pairs.
use super::strip::{LinearControl, Pan};
use crate::{
    Parameter, Precision, air,
    filters::{Highpass, Lowpass, kalman, limits::THREE, parametric, sections::Cut},
    linked::pop,
    math, noise,
    propagation::{Discontinuity, Drive},
    ramp::Ramp,
};

pub const PARAMETERS: [Parameter; 37] = [
    Parameter::percent("Highpass", 0.0),
    Parameter::percent("Lowpass", 0.0),
    Parameter::percent("Air", 0.5),
    Parameter::percent("Fire", 0.5),
    Parameter::percent("Stone", 0.5),
    Parameter::percent("Crossover", 0.5),
    Parameter::percent("Fire Compressor Threshold", 1.0).short("Fire Comp Thresh"),
    Parameter::percent("Stone Compressor Threshold", 1.0).short("Stone Comp Thr"),
    Parameter::percent("Fire Compressor Ratio", 1.0).short("Fire Comp Ratio"),
    Parameter::percent("Stone Compressor Ratio", 1.0).short("Stone Comp Ratio"),
    Parameter::percent("Fire Compressor Attack", 0.5).short("Fire Comp Atk"),
    Parameter::percent("Stone Compressor Attack", 0.5).short("Stone Comp Atk"),
    Parameter::percent("Fire Compressor Release", 0.5).short("Fire Comp Rel"),
    Parameter::percent("Stone Compressor Release", 0.5).short("Stone Comp Rel"),
    Parameter::percent("Fire Gate Threshold", 0.0).short("Fire Gate Thresh"),
    Parameter::percent("Stone Gate Threshold", 0.0).short("Stone Gate Thr"),
    Parameter::percent("Fire Gate Ratio", 1.0),
    Parameter::percent("Stone Gate Ratio", 1.0),
    Parameter::percent("Fire Gate Sustain", 0.5).short("Fire Gate Sus"),
    Parameter::percent("Stone Gate Sustain", 0.5).short("Stone Gate Sus"),
    Parameter::percent("Fire Gate Release", 0.5).short("Fire Gate Rel"),
    Parameter::percent("Stone Gate Release", 0.5).short("Stone Gate Rel"),
    Parameter::new("Treble Frequency", 0.5)
        .short("Treble Freq")
        .curve(|x| x.powf(3.0) * 14_500.0 + 1_500.0)
        .unit("Hz"),
    Parameter::percent("Treble", 0.5),
    Parameter::percent("Treble Resonance", 0.5).short("Treble Res"),
    Parameter::new("High Mid Frequency", 0.5)
        .short("High Mid Freq")
        .curve(|x| x.powf(3.0) * 6_400.0 + 600.0)
        .unit("Hz"),
    Parameter::percent("High Mid", 0.5),
    Parameter::percent("High Mid Resonance", 0.5).short("High Mid Res"),
    Parameter::new("Low Mid Frequency", 0.5)
        .short("Low Mid Freq")
        .curve(|x| x.powf(3.0) * 2_200.0 + 200.0)
        .unit("Hz"),
    Parameter::percent("Low Mid", 0.5),
    Parameter::percent("Low Mid Resonance", 0.5).short("Low Mid Res"),
    Parameter::new("Bass Frequency", 0.5)
        .curve(|x| x.powf(3.0) * 570.0 + 30.0)
        .unit("Hz"),
    Parameter::percent("Bass", 0.5),
    Parameter::percent("Bass Resonance", 0.5),
    Parameter::new("Operating Level", 0.5)
        .short("Level")
        .linear(70.0, 140.0)
        .unit("dB"),
    Parameter::new("Pan", 0.5).bipolar_percent(),
    Parameter::percent("Fader", 0.5),
];

#[derive(Debug, Default)]
struct Cuts {
    high: Cut<1>,
    low: Cut<1>,
    q: f64,
}

impl Cuts {
    fn tune(&mut self, high: f64, low: f64, q: f64, rate: f64) {
        let upper = (high * 330.0 + 20.0) / rate;
        let lower = ((1.0 - low).powf(2.0) * 17000.0 + 3000.0) / rate;
        self.q = q;
        self.high
            .target_weighted(upper, super::engagement(high), rate);
        self.low
            .target_weighted(lower, super::engagement(low), rate);
    }

    #[inline(always)]
    fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        let high = self.high.process_swept::<Highpass>(input, [self.q]);
        self.low.process_swept::<Lowpass>(high, [self.q])
    }
}

#[derive(Debug, Default)]
struct EqBand {
    band: parametric::Band,
    settings: Option<[f64; 3]>,
    driven: bool,
    tuning: parametric::Tuning,
}

impl EqBand {
    fn tune(&mut self, frequency: f64, drive: f64, resonance: f64) {
        // Several internal ticks share a host frame. A pan or
        // compressor sweep need not redesign all twelve sections.
        let settings = [frequency, drive, resonance];
        if self.settings == Some(settings) {
            return;
        }
        self.settings = Some(settings);
        // A neutral band with empty history produces zero. Once driven,
        // keep ticking it even after the control returns to neutral.
        self.driven |= drive != 0.5;
        self.tuning = parametric::Tuning::new(frequency.max(0.0001), drive, resonance);
        if self.driven {
            self.band.retune(&self.tuning);
        }
    }

    #[inline(always)]
    fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        if self.driven {
            let frame = self.band.process(input, &self.tuning);
            self.band.bound::<{ u16::MAX }>();
            frame
        } else {
            [0.0; 2]
        }
    }
}

#[derive(Debug, Default)]
struct Splitter {
    air: air::Predictor,
    stone: kalman::Predictor,
}

impl Splitter {
    #[inline(always)]
    fn split(&mut self, sample: f64, block: &Block) -> [f64; 3] {
        let ground = self.air.ground(sample, &block.air);
        let stone = self.stone.process(ground, block.range) * 0.777;
        [sample - ground, ground - stone, stone]
    }
}

#[derive(Debug, Default)]
struct Faders {
    air: LinearControl,
    fire: LinearControl,
    stone: LinearControl,
    pan: Pan,
    output: LinearControl,
}

impl Faders {
    fn apply(&mut self, frame: [f64; 2], ramp: Ramp, trim: f64) -> [f64; 2] {
        self.pan.apply(frame, self.output.gain(ramp) * trim, ramp)
    }
}

#[derive(Debug)]
pub struct Block {
    air: air::Tuning,
    range: f64,
    fire: pop::Settings,
    stone: pop::Settings,
    top_db: Drive,
    rate: f64,
}

#[derive(Debug, Default)]
pub struct Strip {
    noise: noise::Stereo,
    input: Cuts,
    middle: Cuts,
    output: Cuts,
    mixer: Mixer,
}

/// EQ sends bypass the middle filter pair and share the main bands' gates.
#[derive(Debug, Default)]
pub struct Mixer {
    treble: EqBand,
    high_mid: EqBand,
    low_mid: EqBand,
    bass: EqBand,
    bands: [Splitter; 2],
    fire: pop::Band,
    stone: pop::Band,
    faders: Faders,
    top_db: [Discontinuity; 2],
    level: crate::ramp::Control,
    dynamics: Option<([f32; 16], f64, [pop::Settings; 2])>,
}

impl Mixer {
    pub fn prepare(&mut self, rate: f64, params: &[f32; 37]) -> Block {
        let [
            _,
            _,
            air,
            fire,
            stone,
            range,
            ..,
            tr_freq,
            treble,
            tr_reso,
            hm_freq,
            high_mid,
            hm_reso,
            lm_freq,
            low_mid,
            lm_reso,
            bs_freq,
            bass,
            bs_reso,
            top_db,
            pan,
            fader,
        ] = params.map(f64::from);
        let scale = math::scale(rate);
        self.treble.tune(
            (tr_freq.powf(3.0) * 14500.0 + 1500.0) / rate,
            treble,
            tr_reso,
        );
        self.high_mid.tune(
            (hm_freq.powf(3.0) * 6400.0 + 600.0) / rate,
            high_mid,
            hm_reso,
        );
        self.low_mid.tune(
            (lm_freq.powf(3.0) * 2200.0 + 200.0) / rate,
            low_mid,
            lm_reso,
        );
        self.bass
            .tune((bs_freq.powf(3.0) * 570.0 + 30.0) / rate, bass, bs_reso);

        self.faders.air.set(air * 2.0);
        self.faders.fire.set(fire * 2.0);
        self.faders.stone.set(stone * 2.0);
        self.faders.pan.set(pan);
        self.faders.output.set(fader * 2.0);
        // The compressor and gate each interleave four pairs of
        // Fire/Stone controls. Fader and EQ edits often leave both intact.
        let keys = std::array::from_fn(|i| params[i + 6]);
        let [fire, stone] = match self.dynamics {
            Some((prior, hz, settings)) if hz == rate && prior == keys => settings,
            _ => {
                let values = keys.map(f64::from);
                let settings = std::array::from_fn(|i| {
                    pop::Settings::new(
                        std::array::from_fn(|j| values[i + j * 2]),
                        std::array::from_fn(|j| values[i + 8 + j * 2]),
                        scale,
                    )
                });
                self.dynamics = Some((keys, rate, settings));
                settings
            }
        };
        Block {
            air: air::Tuning::new(scale),
            range: 1.0 - range.powf(2.0) / scale,
            fire,
            stone,
            // Retain the high-rate gain, not a second expansion of the
            // head delay, inside the 96 kHz console.
            top_db: Drive::new(Drive::top(top_db, rate).gain * scale, 1.),
            rate,
        }
    }

    #[inline(always)]
    fn mix(
        &mut self,
        input: [f64; 2],
        ramp: Ramp,
        block: &Block,
        middle: impl FnOnce([f64; 2]) -> [f64; 2],
    ) -> [f64; 2] {
        let treble = self.treble.process(input);
        let high_mid = self.high_mid.process(input);
        let low_mid = self.low_mid.process(input);
        let bass = self.bass.process(input);

        let [air_l, fire_l, stone_l] = self.bands[0].split(input[0], block);
        let [air_r, fire_r, stone_r] = self.bands[1].split(input[1], block);
        let air_gain = self.faders.air.gain(ramp);
        let air = [air_l, air_r].map(|x| x * air_gain);
        let mut fire = [fire_l, fire_r];
        let mut stone = [stone_l, stone_r];
        let upper_gate =
            self.fire
                .process_band(&mut fire, self.faders.fire.gain(ramp), &block.fire);
        let lower_gate =
            self.stone
                .process_band(&mut stone, self.faders.stone.gain(ramp), &block.stone);

        let bands = std::array::from_fn(|i| {
            stone[i] * lower_gate + fire[i] * upper_gate + air[i] * upper_gate
        });
        let eq: [f64; 2] = std::array::from_fn(|i| {
            treble[i] * upper_gate
                + high_mid[i] * upper_gate
                + low_mid[i] * lower_gate
                + bass[i] * lower_gate
        });
        // Only the dynamics bands pass through the middle cuts. The EQ
        // returns join them immediately before the faders.
        let filtered = middle(bands);
        std::array::from_fn(|i| filtered[i] + eq[i])
    }

    #[inline(always)]
    fn finish(&mut self, mix: [f64; 2], ramp: Ramp, block: &Block, trim: f64) -> [f64; 2] {
        let frame = self.faders.apply(mix, ramp, trim);
        let mut drive = block.top_db;
        drive.gain = self.level.at_rate(drive.gain, block.rate);
        std::array::from_fn(|i| self.top_db[i].limited(frame[i], drive))
    }

    #[inline(always)]
    pub fn process_buss(
        &mut self,
        input: [f64; 2],
        ramp: Ramp,
        block: &Block,
        middle: impl FnOnce([f64; 2]) -> [f64; 2],
    ) -> [f64; 2] {
        let mix = self.mix(input, ramp, block, middle);
        self.finish(mix, ramp, block, 1.527864045000421)
    }
}

impl Strip {
    pub fn prepare(&mut self, rate: f64, params: &[f32; 37]) -> Block {
        let [highpass, lowpass] = [params[0], params[1]].map(f64::from);
        self.input.tune(highpass, lowpass, THREE[0], rate);
        self.middle.tune(highpass, lowpass, THREE[1], rate);
        self.output.tune(highpass, lowpass, THREE[2], rate);
        self.mixer.prepare(rate, params)
    }

    #[inline(always)]
    pub fn process(&mut self, [left, right]: [f64; 2], ramp: Ramp, block: &Block) -> [f64; 2] {
        let input = self.input.process(self.noise.high_gain_input(left, right));
        let mix = self
            .mixer
            .mix(input, ramp, block, |bands| self.middle.process(bands));
        self.mixer.finish(mix, ramp, block, 0.763932022500211)
    }

    #[inline(always)]
    pub fn output(&mut self, frame: [f64; 2], precision: Precision) -> [f64; 2] {
        self.noise
            .dither_both(self.output.process(frame), precision)
    }
}

#[cfg(test)]
mod tests {
    use super::{Cuts, THREE};

    #[test]
    fn asymmetric_cutoff_automation_keeps_the_parallel_returns_finite() {
        let mut strip = super::Strip::default();
        for i in 0..1024 {
            let high = i % 2 == 0;
            let block = strip.prepare(44100.0, &[if high { 0.99 } else { 0.01 }; 37]);
            let n = if high { 1 } else { 3 };
            let mut left = [if high { 0.125 } else { -0.25 }; 3];
            let mut right = left.map(|x| x * -0.75);
            for (l, r, ramp) in crate::ramp::frames(&mut left[..n], &mut right[..n]) {
                let frame = strip.process([*l, *r], ramp, &block);
                assert!(frame.iter().all(|x| x.is_finite()), "block {i}");
            }
        }
    }

    #[test]
    fn retuning_one_control_matches_rebuilding_both_dynamics_bands_and_all_eq() {
        let mut cached = super::Mixer::default();
        let mut full = super::Mixer::default();
        let mut params = [0.5; 37];
        for rate in [44100., 96000., 48000.] {
            for i in 0..37 {
                params[i] = if rate == 96000. { 0.13 } else { 0.71 };
                for _ in 0..3 {
                    full.dynamics = None;
                    for eq in [
                        &mut full.treble,
                        &mut full.high_mid,
                        &mut full.low_mid,
                        &mut full.bass,
                    ] {
                        eq.settings = None;
                    }
                    let run = |m: &mut super::Mixer| {
                        let block = m.prepare(rate, &params);
                        m.process_buss([0.32, -0.27], crate::ramp::Ramp::END, &block, |x| x)
                    };
                    assert_eq!(run(&mut cached), run(&mut full), "{i} at {rate}");
                }
            }
        }
    }

    #[test]
    fn returning_to_neutral_keeps_clocking_the_eq_history() {
        let mut band = super::EqBand::default();
        let mut reference = super::parametric::Band::default();
        for drive in [0.5, 1.0, 0.5, 0.5, 0.8] {
            band.tune(0.2, drive, 0.3);
            reference.retune(&band.tuning);
            for input in [[0.5, -0.25], [0.0; 2]] {
                assert_eq!(band.process(input), reference.process(input, &band.tuning));
            }
        }
    }

    #[test]
    fn bypass_flushes_cut_histories_only_after_the_fade() {
        let mut cuts = Cuts::default();
        cuts.tune(0.4, 0.6, THREE[0], 48000.0);
        cuts.process([1.0, -1.0]);
        cuts.tune(0.0, 0.0, THREE[0], 48000.0);
        // An empty bypass block cannot discard this tail.
        let dry = [0.3, -0.2];
        assert_ne!(cuts.process(dry), dry);
        for _ in 1..96 {
            cuts.process(dry);
        }
        assert_eq!(cuts.process(dry), dry);
        cuts.tune(0.4, 0.6, THREE[0], 48000.0);
        assert_eq!(cuts.process([0.0, 0.0]), [0.0, 0.0]);
    }
}
