//! ConsoleX's parallel tone and dynamics paths. Channel encodes before
//! the last cut pair. Buss decodes after the first and ramps all three pairs.
use super::strip::{LinearControl, Pan};
use crate::{
    Parameter, Precision, air,
    filters::{Highpass, Lowpass, kalman, limits::THREE, parametric, sections::Cut},
    linked::pop,
    math, noise,
    propagation::{ConsoleHead, Drive},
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
    high: Cut<3>,
    low: Cut<3>,
    mix: [f64; 2],
}

impl Cuts {
    fn tune(&mut self, high: f64, low: f64, rate: f64) {
        let upper = (high * 330.0 + 20.0) / rate;
        let lower = ((1.0 - low).powf(2.0) * 17000.0 + 3000.0) / rate;
        self.high
            .target_weighted(upper, super::engagement(high), rate);
        self.low
            .target_weighted(lower, super::engagement(low), rate);
    }

    #[inline(always)]
    fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        self.mix = [
            self.high.advance_sections::<Highpass>(THREE),
            self.low.advance_sections::<Lowpass>(THREE),
        ];
        self.stage(0, input)
    }

    #[inline]
    fn stage(&mut self, index: usize, input: [f64; 2]) -> [f64; 2] {
        let high = self.high.section(index, input, self.mix[0]);
        self.low.section(index, high, self.mix[1])
    }
}

#[derive(Debug, Default)]
struct EqBand {
    band: parametric::SweptBand,
    settings: Option<([f32; 3], f64)>,
    driven: bool,
}

impl EqBand {
    #[inline(always)]
    fn prepare(
        &mut self,
        controls: [f32; 3],
        span: f64,
        base: f64,
        rate: f64,
        curve: &mut Option<(f64, f64)>,
    ) -> Option<parametric::Tuning> {
        if self.settings == Some((controls, rate)) {
            return None;
        }
        self.settings = Some((controls, rate));
        let [frequency, drive, resonance] = controls.map(f64::from);
        let position = match *curve {
            Some((last, y)) if last == frequency => y,
            _ => {
                let y = frequency.powf(3.);
                *curve = Some((frequency, y));
                y
            }
        };
        self.design((position * span + base) / rate, drive, resonance)
    }

    #[inline(always)]
    fn design(&mut self, frequency: f64, drive: f64, resonance: f64) -> Option<parametric::Tuning> {
        // A neutral band with empty history produces zero. Once driven,
        // keep ticking it even after the control returns to neutral.
        self.driven |= drive != 0.5;
        self.driven
            .then(|| parametric::Tuning::new(frequency.max(0.0001), drive, resonance))
    }

    #[inline]
    fn apply(&mut self, target: Option<parametric::Tuning>) {
        if let Some(tuning) = target {
            self.band.retune(tuning);
        }
    }

    #[inline(always)]
    fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        if self.driven {
            self.band.process::<{ u16::MAX }>(input)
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

/// Fader curves and pan weights at one point on the audible ramp.
/// A run of identical design ticks reuses these exact endpoint values.
#[derive(Debug, Clone, Copy)]
pub struct Gains {
    air: f64,
    fire: f64,
    stone: f64,
    output: f64,
    pan: [f64; 2],
}

impl Faders {
    #[inline]
    fn at(&mut self, ramp: Ramp) -> Gains {
        Gains {
            air: self.air.gain(ramp),
            fire: self.fire.gain(ramp),
            stone: self.stone.gain(ramp),
            output: self.output.gain(ramp),
            pan: Pan::weights(self.pan.angle(ramp)),
        }
    }
}

#[derive(Debug)]
pub struct Block {
    air: air::Tuning,
    range: f64,
    fire: pop::Settings,
    stone: pop::Settings,
    top_db: f64,
    rate: f64,
}

#[derive(Debug, Default)]
pub struct Strip {
    noise: noise::Stereo,
    cuts: Cuts,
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
    // Drive runs at unity scale after the strip converts to 96 kHz.
    top_db: [ConsoleHead; 2],
    level: crate::ramp::Control,
    dynamics: Option<([f32; 16], f64, [pop::Settings; 2])>,
    drive: Option<(f32, f64, f64)>,
}

impl Mixer {
    pub fn prepare(&mut self, rate: f64, params: &[f32; 37]) -> Block {
        let scale = math::scale(rate);
        let [air, fire, stone, range] = [params[2], params[3], params[4], params[5]].map(f64::from);
        let [pan, fader] = [params[35], params[36]].map(f64::from);
        let eq = |i: usize| [params[i], params[i + 1], params[i + 2]];
        // Resolve all independent targets before touching the four
        // histories. Only linked frequencies share the control curve.
        let mut curve = None;
        let treble = self.treble.prepare(eq(22), 14500., 1500., rate, &mut curve);
        let high = self.high_mid.prepare(eq(25), 6400., 600., rate, &mut curve);
        let low = self.low_mid.prepare(eq(28), 2200., 200., rate, &mut curve);
        let bass = self.bass.prepare(eq(31), 570., 30., rate, &mut curve);
        self.treble.apply(treble);
        self.high_mid.apply(high);
        self.low_mid.apply(low);
        self.bass.apply(bass);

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
                // Linked controls may have identical timing, but their
                // detectors and their gate histories always stay separate.
                let design = |i: usize| {
                    pop::Settings::new(
                        std::array::from_fn(|j| f64::from(keys[i + j * 2])),
                        std::array::from_fn(|j| f64::from(keys[i + 8 + j * 2])),
                        scale,
                    )
                };
                let fire = design(0);
                let stone = if keys.as_chunks::<2>().0.iter().all(|[a, b]| a == b) {
                    fire
                } else {
                    design(1)
                };
                let settings = [fire, stone];
                self.dynamics = Some((keys, rate, settings));
                settings
            }
        };
        let top_db = match self.drive {
            Some((value, hz, drive)) if value == params[34] && hz == rate => drive,
            _ => {
                // Retain the high-rate gain without expanding the head
                // delay a second time inside the 96 kHz console.
                let drive = Drive::top(params[34], rate).gain * scale;
                self.drive = Some((params[34], rate, drive));
                drive
            }
        };
        Block {
            air: air::Tuning::new(scale),
            range: 1.0 - range.powf(2.0) / scale,
            fire,
            stone,
            top_db,
            rate,
        }
    }

    #[inline]
    pub fn gains(&mut self, ramp: Ramp) -> Gains {
        self.faders.at(ramp)
    }

    #[inline(always)]
    fn mix(
        &mut self,
        input: [f64; 2],
        gains: Gains,
        block: &Block,
        middle: impl FnOnce([f64; 2]) -> [f64; 2],
    ) -> [f64; 2] {
        let treble = self.treble.process(input);
        let high_mid = self.high_mid.process(input);
        let low_mid = self.low_mid.process(input);
        let bass = self.bass.process(input);

        let [air_l, fire_l, stone_l] = self.bands[0].split(input[0], block);
        let [air_r, fire_r, stone_r] = self.bands[1].split(input[1], block);
        let air_gain = gains.air;
        let air = [air_l, air_r].map(|x| x * air_gain);
        let mut fire = [fire_l, fire_r];
        let mut stone = [stone_l, stone_r];
        #[cfg(feature = "meters")]
        let peaks = [math::peak(fire), math::peak(stone)];
        let upper_gate = self.fire.process_band(&mut fire, gains.fire, &block.fire);
        let lower_gate = self
            .stone
            .process_band(&mut stone, gains.stone, &block.stone);

        #[cfg(feature = "meters")]
        super::meter::bands(
            peaks,
            [self.fire.minimum_gain(), self.stone.minimum_gain()],
            [upper_gate, lower_gate],
        );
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
    fn finish(&mut self, mix: [f64; 2], gains: Gains, block: &Block, trim: f64) -> [f64; 2] {
        let frame: [f64; 2] =
            std::array::from_fn(|i| mix[i] * gains.pan[i] * (gains.output * trim));
        let gain = self.level.at_rate(block.top_db, block.rate);
        let [left, right] = &mut self.top_db;
        [left.process(frame[0], gain), right.process(frame[1], gain)]
    }

    #[inline(always)]
    pub fn process_buss(
        &mut self,
        input: [f64; 2],
        gains: Gains,
        block: &Block,
        middle: impl FnOnce([f64; 2]) -> [f64; 2],
    ) -> [f64; 2] {
        let mix = self.mix(input, gains, block, middle);
        self.finish(mix, gains, block, 1.527864045000421)
    }
}

impl Strip {
    /// An edited target already reached the end of its fader ramp
    /// on the first design tick. Keep clocking the filters and signal
    /// histories across the held tail without redesigning the mixer.
    #[inline]
    pub fn render_edit(
        &mut self,
        rate: f64,
        params: &[f32; 37],
        left: &mut [f64],
        right: &mut [f64],
        encode: impl Fn([f64; 2]) -> [f64; 2],
    ) {
        let block = self.prepare(rate, params);
        let gains = self.mixer.gains(Ramp::END);
        for (index, (l, r)) in left.iter_mut().zip(right).enumerate() {
            if index == 1 {
                self.cuts.high.settle();
                self.cuts.low.settle();
            }
            let frame = self.process_at([*l, *r], gains, &block);
            [*l, *r] = self.output(encode(frame), Precision::Double);
        }
    }

    pub fn prepare(&mut self, rate: f64, params: &[f32; 37]) -> Block {
        let [highpass, lowpass] = [params[0], params[1]].map(f64::from);
        self.cuts.tune(highpass, lowpass, rate);
        self.mixer.prepare(rate, params)
    }

    #[inline(always)]
    pub fn process(&mut self, frame: [f64; 2], ramp: Ramp, block: &Block) -> [f64; 2] {
        let gains = self.mixer.gains(ramp);
        self.process_at(frame, gains, block)
    }

    #[inline(always)]
    fn process_at(&mut self, [left, right]: [f64; 2], gains: Gains, block: &Block) -> [f64; 2] {
        let input = self.cuts.process(self.noise.high_gain_input(left, right));
        let mix = self
            .mixer
            .mix(input, gains, block, |bands| self.cuts.stage(1, bands));
        self.mixer.finish(mix, gains, block, 0.763932022500211)
    }

    #[inline(always)]
    pub fn output(&mut self, frame: [f64; 2], precision: Precision) -> [f64; 2] {
        self.noise
            .dither_both(super::meter::sample(self.cuts.stage(2, frame)), precision)
    }
}

#[cfg(test)]
mod tests {
    use super::Cuts;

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
                    full.drive = None;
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
                        let gains = m.gains(crate::ramp::Ramp::END);
                        m.process_buss([0.32, -0.27], gains, &block, |x| x)
                    };
                    assert_eq!(run(&mut cached), run(&mut full), "{i} at {rate}");
                }
            }
        }
    }

    #[test]
    fn edited_ticks_match_a_single_target_followed_by_a_held_tail() {
        let mut combined = super::Strip::default();
        let mut split = super::Strip::default();
        for i in 0..120 {
            let p = std::array::from_fn(|j| match i % 8 {
                0 => 0.,
                1 => 1.,
                2 => 0.5,
                _ => ((i * 19 + j * 37) % 251) as f32 / 250.,
            });
            let mut a = [0.41, -0.35, 0., 0., 0.5, 0.75, 0., -0.21];
            let mut b = a.map(|x| x * -0.73);
            let mut c = a;
            let mut d = b;
            let n = 2 + i % 7;
            combined.render_edit(96000., &p, &mut a[..n], &mut b[..n], std::convert::identity);
            for span in [0..1, 1..n] {
                let block = split.prepare(96000., &p);
                for (l, r, ramp) in crate::ramp::frames(&mut c[span.clone()], &mut d[span]) {
                    let y = split.process([*l, *r], ramp, &block);
                    [*l, *r] = split.output(y, crate::Precision::Double);
                }
            }
            assert_eq!(a.map(f64::to_bits), c.map(f64::to_bits));
            assert_eq!(b.map(f64::to_bits), d.map(f64::to_bits));
        }
    }

    #[test]
    fn shared_frequency_curve_keeps_independent_resonance_and_late_edits() {
        use super::{EqBand, Mixer};
        let mut combined = Mixer::default();
        let mut separate: [EqBand; 4] = Default::default();
        for tick in 0..512 {
            let mut controls = [0.5; 37];
            let shared = ((tick * 7) % 127) as f32 / 126.;
            for i in 0..4 {
                let j = 22 + 3 * i;
                controls[j] = if i == 2 && tick % 3 == 1 {
                    1. - shared
                } else {
                    shared
                };
                controls[j + 1] = ((tick * 13 + i * 3) % 53) as f32 / 52.;
                controls[j + 2] = ((tick * 11 + i * 7) % 29) as f32 / 28.;
            }
            let rate = if tick < 256 { 96000. } else { 44100. };
            let _ = combined.prepare(rate, &controls);
            let bands = [
                &mut combined.treble,
                &mut combined.high_mid,
                &mut combined.low_mid,
                &mut combined.bass,
            ];
            for (i, (actual, reference)) in bands.into_iter().zip(&mut separate).enumerate() {
                let j = 22 + 3 * i;
                let (span, base) = [(14500., 1500.), (6400., 600.), (2200., 200.), (570., 30.)][i];
                let frequency = (f64::from(controls[j]).powf(3.) * span + base) / rate;
                let tuning = reference.design(
                    frequency,
                    f64::from(controls[j + 1]),
                    f64::from(controls[j + 2]),
                );
                reference.apply(tuning);
                let input = [f64::from(shared) - 0.5, -0.];
                assert_eq!(
                    actual.process(input).map(f64::to_bits),
                    reference.process(input).map(f64::to_bits)
                );
            }
        }
    }

    #[test]
    fn returning_to_neutral_keeps_clocking_the_eq_history() {
        let mut band = super::EqBand::default();
        let mut reference = super::parametric::Band::default();
        for drive in [0.5, 1.0, 0.5, 0.5, 0.8] {
            let tuning = band.design(0.2, drive, 0.3);
            band.apply(tuning);
            let tuning = super::parametric::Tuning::new(0.2, drive, 0.3);
            reference.retune(&tuning);
            for input in [[0.5, -0.25], [0.0; 2]] {
                assert_eq!(band.process(input), reference.process(input, &tuning));
            }
        }
    }

    #[test]
    fn separated_cuts_follow_three_independent_sweeps_and_fades() {
        use super::{Cut, Highpass, Lowpass, THREE};
        let mut cuts = Cuts::default();
        let mut reference: [(Cut<1>, Cut<1>); 3] = Default::default();
        for rate in [44100., 96000., 48000.] {
            for (hi, lo, len) in [
                (0., 0., 6),
                (0.81, 0.075, 193),
                (0., 0., 27),
                (0.003, 0.999, 57),
                (0.65, 0.3, 16),
                (0., 0., 220),
                (0.7, 0.56, 23),
            ] {
                cuts.tune(hi, lo, rate);
                for (high, low) in &mut reference {
                    high.target_weighted(
                        (hi * 330. + 20.) / rate,
                        crate::ramp::engagement(hi),
                        rate,
                    );
                    low.target_weighted(
                        ((1. - lo).powf(2.) * 17000. + 3000.) / rate,
                        crate::ramp::engagement(lo),
                        rate,
                    );
                }
                for tick in 0..len {
                    let mut x = [
                        (f64::from(tick) * 0.31).sin(),
                        (f64::from(tick) * 0.67).cos(),
                    ];
                    for (i, (high, low)) in reference.iter_mut().enumerate() {
                        let hp = high.process_swept::<Highpass>(x, [THREE[i]]);
                        let expected = low.process_swept::<Lowpass>(hp, [THREE[i]]);
                        let actual = if i == 0 {
                            cuts.process(x)
                        } else {
                            cuts.stage(i, x)
                        };
                        assert_eq!(actual.map(f64::to_bits), expected.map(f64::to_bits));
                        x = actual.map(|v| (v * 1.25).tanh());
                    }
                }
            }
        }
    }

    #[test]
    fn bypass_flushes_cut_histories_only_after_the_fade() {
        let mut cuts = Cuts::default();
        cuts.tune(0.4, 0.6, 48000.0);
        cuts.process([1.0, -1.0]);
        cuts.tune(0.0, 0.0, 48000.0);
        // An empty bypass block cannot discard this tail.
        let dry = [0.3, -0.2];
        assert_ne!(cuts.process(dry), dry);
        for _ in 1..96 {
            cuts.process(dry);
        }
        assert_eq!(cuts.process(dry), dry);
        cuts.tune(0.4, 0.6, 48000.0);
        assert_eq!(cuts.process([0.0, 0.0]), [0.0, 0.0]);
    }
}
