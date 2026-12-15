//! ConsoleX's parallel tone and dynamics paths. Channel encodes before
//! the last cut pair. Buss decodes after the first and ramps all three pairs.
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded pan angle used by ConsoleX"
)]

use super::strip::LinearControl;
use crate::{
    Parameter, Precision, air,
    biquad::TransposedState,
    filters::{Coefficients, Highpass, Lowpass, kalman, limits::THREE, parametric},
    math, noise,
    ramp::Ramp,
};
use std::f64::consts::FRAC_PI_2;

pub const PARAMETERS: [Parameter; 37] = [
    Parameter::new("Highpas", 0.0),
    Parameter::new("Lowpass", 0.0),
    Parameter::new("Air", 0.5),
    Parameter::new("Fire", 0.5),
    Parameter::new("Stone", 0.5),
    Parameter::new("Range", 0.5),
    Parameter::new("FC Thrs", 1.0),
    Parameter::new("SC Thrs", 1.0),
    Parameter::new("FC Rati", 1.0),
    Parameter::new("SC Rati", 1.0),
    Parameter::new("FC Atk", 0.5),
    Parameter::new("SC Atk", 0.5),
    Parameter::new("FC Rls", 0.5),
    Parameter::new("SC Rls", 0.5),
    Parameter::new("FG Thrs", 0.0),
    Parameter::new("SG Thrs", 0.0),
    Parameter::new("FG Rati", 1.0),
    Parameter::new("SG Rati", 1.0),
    Parameter::new("FG Sust", 0.5),
    Parameter::new("SG Sust", 0.5),
    Parameter::new("FG Rls", 0.5),
    Parameter::new("SG Rls", 0.5),
    Parameter::new("Tr Freq", 0.5),
    Parameter::new("Treble", 0.5),
    Parameter::new("Tr Reso", 0.5),
    Parameter::new("HM Freq", 0.5),
    Parameter::new("HighMid", 0.5),
    Parameter::new("HM Reso", 0.5),
    Parameter::new("LM Freq", 0.5),
    Parameter::new("LowMid", 0.5),
    Parameter::new("LM Reso", 0.5),
    Parameter::new("Bs Freq", 0.5),
    Parameter::new("Bass", 0.5),
    Parameter::new("Bs Reso", 0.5),
    Parameter::new("Top dB", 0.5).linear(70.0, 140.0).unit("dB"),
    Parameter::new("Pan", 0.5),
    Parameter::new("Fader", 0.5),
];

const PAN_ANGLE: f64 = 1.57079633;

#[derive(Debug, Default)]
struct Cut {
    retune: super::strip::Retune,
    coefficients: Option<Coefficients>,
    channels: [TransposedState; 2],
}

impl Cut {
    fn retune(&mut self, cutoff: f64, coefficients: Option<Coefficients>) {
        let gain = self.retune.gain(cutoff);
        if gain < 1.0 {
            for state in &mut self.channels {
                state.z1 *= gain;
                state.z2 *= gain;
            }
        }
        self.coefficients = coefficients;
    }

    #[inline(always)]
    fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        self.retune.advance();
        let Some(coefficients) = self.coefficients else {
            // Bypass clears both histories on the first bypassed sample.
            self.channels = [TransposedState::default(); 2];
            return input;
        };
        std::array::from_fn(|i| {
            let sample = self.channels[i].filter(input[i], coefficients);
            self.channels[i].bound::<16>();
            sample
        })
    }
}

#[derive(Debug, Default)]
struct Cuts {
    high: Cut,
    low: Cut,
}

impl Cuts {
    fn tune(&mut self, high: f64, low: f64, q: f64, rate: f64) {
        let upper = (high * 330.0 + 20.0) / rate;
        let lower = ((1.0 - low).powf(2.0) * 17000.0 + 3000.0) / rate;
        self.high.retune(
            upper,
            (high != 0.0).then(|| Coefficients::tune::<Highpass>(upper, q)),
        );
        self.low.retune(
            lower,
            (low != 0.0).then(|| Coefficients::tune::<Lowpass>(lower, q)),
        );
    }

    #[inline(always)]
    fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        self.low.process(self.high.process(input))
    }
}

#[derive(Debug, Default)]
struct EqBand {
    band: parametric::Band,
    retune: super::strip::Retune,
    driven: bool,
    tuning: parametric::Tuning,
}

impl EqBand {
    fn tune(&mut self, frequency: f64, drive: f64, resonance: f64) {
        // A neutral band with empty history produces zero. Once driven,
        // keep ticking it even after the control returns to neutral.
        self.driven |= drive != 0.5;
        let gain = self.retune.gain(frequency);
        if gain < 1.0 {
            self.band.scale_history(gain);
        }
        self.tuning = parametric::Tuning::new(frequency.max(0.0001), drive, resonance);
    }

    #[inline(always)]
    fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        if self.driven {
            self.retune.advance();
            let frame = self.band.process(input, &self.tuning);
            self.band.bound::<{ u16::MAX }>();
            frame
        } else {
            [0.0; 2]
        }
    }
}

#[derive(Debug)]
struct DynamicsSettings {
    threshold: f64,
    ratio: f64,
    attack: f64,
    release: f64,
    gate_threshold: f64,
    gate_ratio: f64,
    sustain: f64,
    gate_release: f64,
}

impl DynamicsSettings {
    fn new(compressor: [f64; 4], gate: [f64; 4], scale: f64) -> Self {
        let [threshold, ratio, attack, release] = compressor;
        let [gate_threshold, gate_ratio, sustain, gate_release] = gate;
        Self {
            threshold: threshold.powf(4.0),
            ratio: 1.0 - (1.0 - ratio).powf(2.0),
            attack: 1.0 / ((attack.powf(3.0) * 5000.0 + 500.0) * scale),
            release: 1.0 / ((release.powf(5.0) * 50000.0 + 500.0) * scale),
            gate_threshold: gate_threshold.powf(4.0),
            gate_ratio: 1.0 - (1.0 - gate_ratio).powf(2.0),
            sustain: FRAC_PI_2 * (sustain + 1.0).powf(4.0),
            gate_release: 1.0 / ((gate_release.powf(5.0) * 500000.0 + 500.0) * scale),
        }
    }
}

#[derive(Debug)]
struct Dynamics {
    compression: [f64; 2],
    gate: f64,
}

impl Default for Dynamics {
    fn default() -> Self {
        Self {
            compression: [1.0; 2],
            gate: 1.0,
        }
    }
}

impl Dynamics {
    // Compress the band and return the gate gain shared with its EQ sends.
    #[inline(always)]
    fn process(&mut self, band: &mut [f64; 2], gain: f64, settings: &DynamicsSettings) -> f64 {
        let peaks = band.map(f64::abs);
        for (comp, peak) in self.compression.iter_mut().zip(peaks) {
            if peak > settings.threshold {
                *comp -= *comp * settings.attack;
                *comp += settings.threshold / peak * settings.attack;
            } else {
                *comp = *comp * (1.0 - settings.release) + settings.release;
            }
        }
        // The second comparison deliberately sees the updated left gain.
        let [left, right] = &mut self.compression;
        if *left > *right {
            *left -= *left * settings.attack;
        }
        if *right > *left {
            *right -= *right * settings.attack;
        }
        if peaks[0] > settings.gate_threshold || peaks[1] > settings.gate_threshold {
            self.gate = settings.sustain;
        } else {
            self.gate = (self.gate * (1.0 - settings.gate_release)).max(0.0);
        }
        let pad = gain.min(1.0);
        for (sample, comp) in band.iter_mut().zip(&mut self.compression) {
            *comp = comp.clamp(0.0, 1.0);
            *sample *= (1.0 - settings.ratio) * pad + *comp * settings.ratio * gain;
        }
        if self.gate < FRAC_PI_2 {
            1.0 - settings.gate_ratio + self.gate.sin() * settings.gate_ratio
        } else {
            1.0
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

#[derive(Debug)]
struct Faders {
    air: LinearControl,
    fire: LinearControl,
    stone: LinearControl,
    pan: LinearControl,
    output: LinearControl,
}

impl Default for Faders {
    fn default() -> Self {
        Self {
            air: LinearControl::new(0.5),
            fire: LinearControl::new(0.5),
            stone: LinearControl::new(0.5),
            pan: LinearControl::new(0.5),
            output: LinearControl::new(1.0),
        }
    }
}

impl Faders {
    fn apply(&self, [left, right]: [f64; 2], ramp: Ramp, trim: f64) -> [f64; 2] {
        let pan = self.pan.at(ramp);
        let gain = self.output.gain(ramp) * trim;
        [
            left * (PAN_ANGLE - pan).sin() * gain,
            right * pan.sin() * gain,
        ]
    }
}

const DELAY: i32 = 90;

#[derive(Debug)]
struct TopDb {
    samples: [f64; DELAY as usize],
    cursor: i32,
    position: f64,
}

impl Default for TopDb {
    fn default() -> Self {
        Self {
            samples: [0.0; DELAY as usize],
            cursor: 1,
            position: 0.0,
        }
    }
}

impl TopDb {
    fn process(&mut self, sample: f64, gain: f64) -> f64 {
        let x = (sample * gain).clamp(-0.222, 0.222);
        self.samples[self.cursor as usize] = x;
        self.position = self.position * 0.5 + (x * (x * 0.25 - 0.5) * 0.5).abs();
        let delay = self.position * f64::from(DELAY);
        let offset = delay.floor() as i32;
        let fraction = delay - f64::from(offset);
        let read = self.cursor - offset;
        let first = self.samples[read.rem_euclid(DELAY) as usize];
        let second = self.samples[(read - 1).rem_euclid(DELAY) as usize];
        self.cursor = (self.cursor + 1) % DELAY;
        (first * (1.0 - fraction) + second * fraction) / gain
    }
}

#[derive(Debug)]
pub struct Block {
    air: air::Tuning,
    range: f64,
    fire: DynamicsSettings,
    stone: DynamicsSettings,
    top_db: f64,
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
    fire: Dynamics,
    stone: Dynamics,
    faders: Faders,
    top_db: [TopDb; 2],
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
            fc_threshold,
            sc_threshold,
            fc_ratio,
            sc_ratio,
            fc_attack,
            sc_attack,
            fc_release,
            sc_release,
            fg_threshold,
            sg_threshold,
            fg_ratio,
            sg_ratio,
            fg_sustain,
            sg_sustain,
            fg_release,
            sg_release,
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
        self.faders.pan.set(pan * PAN_ANGLE);
        self.faders.output.set(fader * 2.0);
        let reference = top_db * 70.0 + 70.0;
        Block {
            air: air::Tuning::new(scale),
            range: 1.0 - range.powf(2.0) / scale,
            fire: DynamicsSettings::new(
                [fc_threshold, fc_ratio, fc_attack, fc_release],
                [fg_threshold, fg_ratio, fg_sustain, fg_release],
                scale,
            ),
            stone: DynamicsSettings::new(
                [sc_threshold, sc_ratio, sc_attack, sc_release],
                [sg_threshold, sg_ratio, sg_sustain, sg_release],
                scale,
            ),
            top_db: 7.5e-08 * 10.0_f64.powf(reference / 20.0) * scale,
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
        let upper_gate = self
            .fire
            .process(&mut fire, self.faders.fire.gain(ramp), &block.fire);
        let lower_gate = self
            .stone
            .process(&mut stone, self.faders.stone.gain(ramp), &block.stone);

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
        std::array::from_fn(|i| self.top_db[i].process(frame[i], block.top_db))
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
        let input = self.input.process(self.noise.input(left, right));
        let mix = self
            .mixer
            .mix(input, ramp, block, |bands| self.middle.process(bands));
        self.mixer.finish(mix, ramp, block, 0.763932022500211)
    }

    #[inline(always)]
    pub fn output(&mut self, frame: [f64; 2], precision: Precision) -> [f64; 2] {
        output(&mut self.noise, self.output.process(frame), precision)
    }
}

#[inline]
pub fn output(
    noise: &mut noise::Stereo,
    [left, right]: [f64; 2],
    precision: Precision,
) -> [f64; 2] {
    noise.advance();
    [
        dither(left, noise.left, precision),
        dither(right, noise.right, precision),
    ]
}

// ConsoleX dithers both precisions and takes the exponent at the host precision.
fn dither(sample: f64, seed: u32, precision: Precision) -> f64 {
    let (quantized, weight) = if precision.is_single() {
        (f64::from(sample as f32), 5.5e-36)
    } else {
        (sample, 1.1e-44)
    };
    let exponent = noise::exponent(quantized);
    sample + (f64::from(seed) - 2147483647.0) * weight * 2.0_f64.powf(f64::from(exponent + 62))
}

#[cfg(test)]
mod tests {
    use super::{Cuts, Dynamics, DynamicsSettings, THREE};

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
    fn returning_to_neutral_keeps_clocking_the_eq_history() {
        let mut band = super::EqBand::default();
        let mut reference = super::parametric::Band::default();
        for drive in [0.5, 1.0, 0.5, 0.5, 0.8] {
            band.tune(0.2, drive, 0.3);
            for input in [[0.5, -0.25], [0.0; 2]] {
                assert_eq!(band.process(input), reference.process(input, &band.tuning));
            }
        }
    }

    #[test]
    fn bypass_flushes_cut_histories_only_when_a_frame_arrives() {
        let mut cuts = Cuts::default();
        cuts.tune(0.4, 0.6, THREE[0], 48000.0);
        cuts.process([1.0, -1.0]);
        cuts.tune(0.0, 0.0, THREE[0], 48000.0);
        assert_ne!(cuts.high.channels[0].z1, 0.0);
        assert_eq!(cuts.process([0.3, -0.2]), [0.3, -0.2]);
        cuts.tune(0.4, 0.6, THREE[0], 48000.0);
        assert_eq!(cuts.process([0.0, 0.0]), [0.0, 0.0]);
    }

    #[test]
    fn compressor_links_the_right_side_after_updating_the_left() {
        let mut dynamics = Dynamics {
            compression: [1.0, 0.9],
            gate: 1.0,
        };
        let mut settings = DynamicsSettings::new([1.0; 4], [0.0; 4], 1.0);
        settings.release = 0.0;
        settings.attack = 0.25;
        let mut frame = [0.25, -0.25];
        dynamics.process(&mut frame, 1.0, &settings);
        assert_eq!(dynamics.compression, [0.75, 0.675]);
    }
}
