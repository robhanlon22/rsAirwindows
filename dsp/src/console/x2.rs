//! ConsoleX2 and ConsoleH share tape, level detection and output filtering.
//! Each kernel chooses the sidechain signal, stereo linking and bypass timing.
use super::strip::LinearControl;
use crate::{
    biquad::{self, TransposedState},
    clip,
    filters::{Coefficients, Lowpass, angle::Pole},
    ramp::Ramp,
};

#[derive(Debug, Default)]
pub(super) struct Averages {
    longest: [f64; 32],
    long: [f64; 16],
    middle: [f64; 8],
    short: [f64; 4],
    shortest: [f64; 2],
}

impl Averages {
    // Window lengths are fixed. Keep the additions in storage order and
    // leave each inactive window untouched until the rate selects it again.
    #[inline]
    fn average<const N: usize>(
        window: &mut [f64; N],
        input: f64,
        position: usize,
        spacing: usize,
    ) -> f64 {
        if spacing < N {
            return input;
        }
        window[position % N] = input;
        window.iter().fold(0.0, |sum, &x| sum + x) / N as f64
    }

    pub(super) fn process(&mut self, input: f64, position: usize, spacing: usize) -> f64 {
        let x = Self::average(&mut self.longest, input, position, spacing);
        let x = Self::average(&mut self.long, x, position, spacing);
        let x = Self::average(&mut self.middle, x, position, spacing);
        let x = Self::average(&mut self.short, x, position, spacing);
        Self::average(&mut self.shortest, x, position, spacing)
    }
}

const DELAY: i32 = 256;

#[derive(Debug)]
struct TapeChannel {
    before: Averages,
    after: Averages,
    last: f64,
    samples: Box<[f64]>,
    cursor: i32,
    position: f64,
}

impl Default for TapeChannel {
    fn default() -> Self {
        Self {
            before: Averages::default(),
            after: Averages::default(),
            last: 0.0,
            samples: vec![0.0; DELAY as usize].into_boxed_slice(),
            cursor: 1,
            position: 0.0,
        }
    }
}

impl TapeChannel {
    fn reset(&mut self) {
        self.before = Averages::default();
        self.after = Averages::default();
        self.last = 0.0;
        self.samples.fill(0.0);
        self.cursor = 1;
        self.position = 0.0;
    }

    fn discontinuity(&mut self, sample: f64, gain: f64) -> f64 {
        let x = sample * gain;
        self.samples[self.cursor as usize] = x;
        self.position = (self.position * 0.5 + (x * (x * 0.25 - 0.5) * 0.5).abs()).min(1.0);
        let delay = self.position * f64::from(DELAY);
        let offset = delay.floor() as i32;
        let fraction = delay - f64::from(offset);
        let read = self.cursor - offset;
        let first = self.samples[read.rem_euclid(DELAY) as usize];
        let second = self.samples[(read - 1).rem_euclid(DELAY) as usize];
        self.cursor = (self.cursor + 1) % DELAY;
        (first * (1.0 - fraction) + second * fraction) / gain
    }

    #[inline(always)]
    fn process(&mut self, input: f64, cursor: usize, settings: &TapeSettings) -> f64 {
        let dark = self.before.process(input, cursor, settings.spacing);
        let slew = ((self.last - input).abs() * 0.12 * settings.scale).min(1.0);
        // The original expression can exceed unity and intentionally
        // blends past the moving average on large transients.
        let wet = 1.0 - (1.0 - slew - slew);
        self.last = dark;
        let mixed = input * (1.0 - wet) + dark * wet;
        let saturated = clip::soft_saturate(self.discontinuity(mixed, settings.discontinuity));
        let smoothed = self.after.process(saturated, cursor, settings.spacing);
        saturated * (1.0 - wet) + smoothed * wet
    }
}

#[derive(Debug)]
pub struct TapeSettings {
    trim: f64,
    enabled: bool,
    scale: f64,
    spacing: usize,
    discontinuity: f64,
}

impl TapeSettings {
    pub fn new(trim: f64, more: f64, scale: f64) -> Self {
        let gain = match (trim * 4.0) as i32 {
            0 => 0.5,
            2 => 2.0,
            3 => 4.0,
            4 => 8.0,
            _ => 1.0,
        };
        Self {
            trim: (more * 2.0 + 1.0) * gain,
            enabled: more != 0.0,
            scale,
            spacing: ((scale * 2.0).floor() as usize).clamp(2, 32),
            discontinuity: ((more * 0.42).powf(3.0) * scale).max(1e-05),
        }
    }
}

#[derive(Debug, Default)]
pub struct Tape {
    channels: [TapeChannel; 2],
    cursor: usize,
}

impl Tape {
    pub fn reset(&mut self) {
        for channel in &mut self.channels {
            channel.reset();
        }
        self.cursor = 0;
    }

    #[inline(always)]
    pub fn process(&mut self, input: [f64; 2], settings: &TapeSettings) -> [f64; 2] {
        let frame = input.map(|x| x * settings.trim);
        if !settings.enabled {
            return frame;
        }
        let output =
            std::array::from_fn(|i| self.channels[i].process(frame[i], self.cursor, settings));
        self.cursor = (self.cursor + 1) % 32;
        output
    }
}

#[derive(Debug, Default)]
struct Section {
    coefficients: Coefficients,
    channels: [TransposedState; 2],
    cutoff: f64,
    resonance: f64,
}

impl Section {
    fn tune(&mut self, cutoff: f64, resonance: f64) -> bool {
        if self.cutoff == cutoff && self.resonance == resonance {
            return false;
        }
        self.cutoff = cutoff;
        self.resonance = resonance;
        self.coefficients = Coefficients::tune::<Lowpass>(cutoff, resonance);
        true
    }

    fn process<const LIMIT: u16>(&mut self, sample: f64, channel: usize) -> f64 {
        let state = &mut self.channels[channel];
        let output = state.filter(sample, self.coefficients);
        state.bound::<LIMIT>();
        output
    }
}

#[derive(Debug, Default)]
struct Crossover {
    sections: [Section; 3],
    coefficient: f64,
    tail: [f64; 2],
}

impl Crossover {
    fn tune(&mut self, frequency: f64, q: f64, rate: f64, on_retune: fn(&mut Section)) {
        let normalized = frequency.powf(3.0) * 20000.0 / rate;
        // Only the three biquads clamp the cutoff. The one-pole tail
        // always follows the frequency that came from the controls.
        let k = 2.0 - (2.0 * std::f64::consts::PI * normalized).cos();
        self.coefficient = -(k * k - 1.0).sqrt() + k;
        let cutoff = normalized.clamp(0.00025, 0.4999);
        let factors = [2.2469796, 0.80193774, 0.55495813];
        for (section, factor) in self.sections.iter_mut().zip(factors) {
            if section.tune(cutoff, factor * q) {
                on_retune(section);
            }
        }
    }

    fn finish(&mut self, input: f64, channel: usize) -> f64 {
        let state = &mut self.tail[channel];
        *state = *state * self.coefficient + input * (1.0 - self.coefficient);
        *state
    }
}

#[derive(Debug, Default)]
pub struct Equalizer {
    gains: [f64; 4],
    high: Crossover,
    mid: Crossover,
    low: Crossover,
}

impl Equalizer {
    fn set_gains(&mut self, gains: [f64; 4]) {
        self.gains = gains.map(|x| {
            let gain = (x - 0.5) * 2.0;
            1.0 + gain * gain.abs() * gain.abs()
        });
    }
    fn update_sections(&mut self, frequencies: [f64; 4], rate: f64, on_retune: fn(&mut Section)) {
        let [treble, upper, lower, bass] = frequencies.map(|x| x - 0.5);
        let high = 0.75 + (treble + treble + treble + upper) * 0.125;
        let low = 0.25 + (lower + bass + bass + bass) * 0.125;
        let mid = high * 0.5 + low * 0.5 + (upper + lower) * 0.125;
        for (band, frequency, delta) in [
            (&mut self.high, high, upper - treble),
            (&mut self.mid, mid, lower - upper),
            (&mut self.low, low, bass - lower),
        ] {
            band.tune(frequency, (1.0 + delta).clamp(0.125, 4.0), rate, on_retune);
        }
    }

    /// Pre checks stored energy only when coefficients change, leaving
    /// room for four successive 2x boosts when a pole moves near DC.
    pub fn tune_pre(&mut self, gains: [f64; 4], frequencies: [f64; 4], rate: f64) {
        self.set_gains(gains);
        if self.gains != [1.0; 4] {
            self.update_sections(frequencies, rate, |section| {
                biquad::bound_retune::<64, 4>(section.coefficients, &mut section.channels);
            });
        }
    }

    /// Channel and Buss keep the integrators unchanged on a retune.
    pub fn tune(&mut self, gains: [f64; 4], frequencies: [f64; 4], rate: f64) {
        self.set_gains(gains);
        if self.gains != [1.0; 4] {
            self.update_sections(frequencies, rate, |_| {});
        }
    }

    fn mix(&self, input: f64, high: f64, mid: f64, low: f64) -> f64 {
        let [treble, upper, lower, bass] = self.gains;
        low * bass + (mid - low) * lower + (high - mid) * upper + (input - high) * treble
    }

    #[inline]
    pub fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        if self.gains == [1.0; 4] {
            return input;
        }
        self.process_active::<64>(input)
    }

    #[inline]
    fn process_active<const LIMIT: u16>(&mut self, input: [f64; 2]) -> [f64; 2] {
        let mut x = input;
        for stage in 0..3 {
            let high: [f64; 2] =
                std::array::from_fn(|i| self.high.sections[stage].process::<LIMIT>(x[i], i));
            let mid: [f64; 2] =
                std::array::from_fn(|i| self.mid.sections[stage].process::<LIMIT>(high[i], i));
            let low: [f64; 2] =
                std::array::from_fn(|i| self.low.sections[stage].process::<LIMIT>(mid[i], i));
            x = std::array::from_fn(|i| self.mix(x[i], high[i], mid[i], low[i]));
        }
        std::array::from_fn(|i| {
            let high = self.high.finish(x[i], i);
            let mid = self.mid.finish(high, i);
            let low = self.low.finish(mid, i);
            self.mix(x[i], high, mid, low)
        })
    }
}

/// Standalone X2Buss clocks the crossovers even at unity. Its unrestricted
/// input and downstream clipper require more headroom than the strips.
#[derive(Debug, Default)]
pub struct StandaloneEq {
    eq: Equalizer,
    retunes: [super::strip::Retune; 3],
}

impl StandaloneEq {
    pub fn tune(&mut self, gains: [f64; 4], frequencies: [f64; 4], rate: f64) {
        self.eq.set_gains(gains);
        self.eq.update_sections(frequencies, rate, |_| {});
        for (retune, band) in
            self.retunes
                .iter_mut()
                .zip([&mut self.eq.high, &mut self.eq.mid, &mut self.eq.low])
        {
            let gain = retune.gain(band.sections[0].cutoff);
            if gain < 1.0 {
                for section in &mut band.sections {
                    for state in &mut section.channels {
                        state.z1 *= gain;
                        state.z2 *= gain;
                    }
                }
            }
        }
    }

    #[inline]
    pub fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        for retune in &mut self.retunes {
            retune.advance();
        }
        self.eq.process_active::<4096>(input)
    }
}

#[derive(Debug)]
pub struct Dynamics {
    threshold: f64,
    attack: f64,
    release: f64,
    gate: f64,
    hold: f64,
    decay: f64,
}

impl Dynamics {
    pub fn new(threshold: f64, attack: f64, release: f64, gate: f64, scale: f64) -> Self {
        let attack = ((1.0 - attack).powf(4.0) / scale).clamp(0.0001, 1.0);
        let release = ((1.0 - release).powf(4.0) / scale).clamp(0.0001, 1.0);
        let decay = attack.min(release);
        Self {
            threshold: (1.0 - threshold).powf(4.0) * 8.0,
            attack,
            release,
            gate: gate.powf(4.0),
            hold: scale / decay,
            decay,
        }
    }

    #[inline]
    pub fn enabled(&self) -> bool {
        self.threshold > 0.0
    }

    #[inline]
    pub fn boost(&self, sample: f64) -> f64 {
        sample * (self.threshold + 1.0)
    }
}

/// Integrate a fractional window, carrying excess time across boundaries.
#[derive(Debug)]
pub(super) struct Envelope {
    phase: f64,
    sum: f64,
    points: [f64; 3],
}

impl Default for Envelope {
    fn default() -> Self {
        Self {
            phase: 1.0,
            sum: 0.0,
            points: [0.0; 3],
        }
    }
}

impl Envelope {
    #[inline]
    pub(super) fn clear_sum(&mut self) {
        self.sum = 0.0;
    }

    #[inline]
    pub(super) fn sample(&mut self, level: f64, step: f64, gate: f64) -> f64 {
        self.phase += step;
        self.sum += level * step;
        if self.phase > 1.0 {
            if gate < 1.0 {
                self.sum /= gate;
            }
            self.phase -= 1.0;
            self.points = [
                std::mem::take(&mut self.sum),
                self.points[0],
                self.points[1],
            ];
        }
        let [newest, middle, oldest] = self.points;
        let t = self.phase;
        let early = oldest * (1.0 - t) + middle * t;
        let late = middle * (1.0 - t) + newest * t;
        (middle + early * (1.0 - t) + late * t) * 0.5
    }
}

#[derive(Debug)]
pub struct Detector {
    gate: f64,
    peak: f64,
    envelope: Envelope,
}

impl Default for Detector {
    fn default() -> Self {
        Self {
            gate: 2.0,
            peak: 0.0,
            envelope: Envelope::default(),
        }
    }
}

impl Detector {
    #[inline]
    pub fn clear_sum(&mut self) {
        self.envelope.clear_sum();
    }

    #[inline]
    pub fn gain(&mut self, peak: f64, settings: &Dynamics) -> f64 {
        // Gate on the dry peak, then track the boosted peak.
        if peak > settings.gate {
            self.gate = settings.hold;
        } else {
            self.gate = (self.gate - settings.decay).max(1e-06);
        }
        self.peak = (self.peak - settings.release).max(settings.boost(peak));
        let level = self.envelope.sample(self.peak, settings.attack, self.gate);
        1.0 - (level * settings.threshold).min(1.0)
    }
}

#[derive(Debug)]
pub struct Pan(LinearControl);

impl Default for Pan {
    fn default() -> Self {
        Self(LinearControl::new(0.5))
    }
}

impl Pan {
    #[expect(
        clippy::approx_constant,
        reason = "ConsoleH and ConsoleX2 use this rounded angle"
    )]
    const ANGLE: f64 = 1.57079633;

    pub fn set(&mut self, pan: f64) {
        self.0.set(pan * Self::ANGLE);
    }

    #[inline]
    pub fn apply(&self, [left, right]: [f64; 2], gain: f64, ramp: Ramp) -> [f64; 2] {
        let angle = self.0.at(ramp);
        [
            left * (Self::ANGLE - angle).sin() * gain,
            right * angle.sin() * gain,
        ]
    }
}

#[derive(Debug)]
pub struct Output {
    high: [[Pole; 2]; 21],
    low: [[Pole; 2]; 13],
    high_active: bool,
    low_active: bool,
    high_freq: LinearControl,
    low_freq: LinearControl,
    fader: LinearControl,
}

impl Default for Output {
    fn default() -> Self {
        Self {
            high_active: false,
            low_active: false,
            high: Default::default(),
            low: Default::default(),
            high_freq: LinearControl::new(0.0),
            low_freq: LinearControl::new(1.0),
            fader: LinearControl::new(0.5),
        }
    }
}

impl Output {
    pub fn prepare(&mut self, lowpass: f64, highpass: f64, fader: f64, scale: f64) {
        self.low_freq.set(lowpass.max(0.002).powf(scale));
        self.high_freq.set(highpass.powf(scale + 2.0));
        self.fader.set(fader * 2.0);
    }

    #[inline(always)]
    pub fn filter(&mut self, mut frame: [f64; 2], ramp: Ramp) -> [f64; 2] {
        let high = self.high_freq.at(ramp);
        let low = self.low_freq.at(ramp);
        // Advance both channels at each pole. The next pole needs the
        // previous pole's output, but the two channels are independent.
        if high > 0.0 {
            self.high_active = true;
            let mut bass = frame;
            for [left, right] in &mut self.high {
                bass[0] = left.filter(bass[0], high);
                bass[1] = right.filter(bass[1], high);
                frame[0] -= bass[0] * (1.0 / 21.0);
                frame[1] -= bass[1] * (1.0 / 21.0);
            }
        } else if self.high_active {
            self.high = Default::default();
            self.high_active = false;
        }
        if low < 1.0 {
            self.low_active = true;
            for [left, right] in &mut self.low {
                frame[0] = left.filter(frame[0], low);
                frame[1] = right.filter(frame[1], low);
            }
        } else if self.low_active {
            self.low = Default::default();
            self.low_active = false;
        }
        frame
    }

    #[inline]
    pub fn gain(&self, ramp: Ramp) -> f64 {
        self.fader.gain(ramp)
    }
}

#[cfg(test)]
mod tests {
    use super::{Equalizer, Tape, TapeSettings};

    #[test]
    fn switching_to_the_lowest_cutoff_does_not_pump_silent_eq_stages() {
        let mut eq = Equalizer::default();
        let mut tape = Tape::default();
        let settings = TapeSettings::new(1.0, 1.0, 1.0);
        let mut noise = crate::noise::Stereo::default();
        eq.tune_pre([1.0; 4], [1.0; 4], 44100.0);
        for i in 0..256 {
            let sample = (f64::from(i) * 0.37).sin();
            let input = tape.process(noise.input(sample, -sample), &settings);
            eq.process(input);
            noise.advance();
        }
        // Muted bands keep updating histories that become audible when
        // the bands reopen. Bound their energy when moving the cutoff.
        eq.tune_pre([0.0; 4], [0.0; 4], 44100.0);
        for _ in 0..256 {
            eq.process(noise.input(0.0, 0.0));
            noise.advance();
        }
        for crossover in [&eq.mid, &eq.low] {
            for channel in &crossover.sections[2].channels {
                assert!(channel.z1.abs() < 4.0 && channel.z2.abs() < 4.0);
            }
        }
    }

    #[test]
    fn only_pre_limits_stored_energy_on_a_retune() {
        let mut pre = Equalizer::default();
        let mut channel = Equalizer::default();
        for eq in [&mut pre, &mut channel] {
            eq.tune([1.0; 4], [1.0; 4], 44100.0);
            eq.low.sections[0].channels[0].z1 = 16.0;
        }
        pre.tune_pre([1.0; 4], [1.0; 4], 44100.0);
        assert_eq!(pre.low.sections[0].channels[0].z1, 16.0);
        pre.tune_pre([1.0; 4], [0.0; 4], 44100.0);
        channel.tune([1.0; 4], [0.0; 4], 44100.0);
        assert!(pre.low.sections[0].channels[0].z1.abs() < 4.0);
        assert_eq!(channel.low.sections[0].channels[0].z1, 16.0);
    }

    #[test]
    fn tape_bypass_keeps_the_trim_and_freezes_the_history() {
        let mut tape = Tape::default();
        let active = TapeSettings::new(0.5, 0.6, 2.0);
        tape.process([0.2, 0.3], &active);
        let bypass = TapeSettings::new(0.5, 0.0, 2.0);
        assert_eq!(tape.process([0.2, 0.3], &bypass), [0.4, 0.6]);
        assert_eq!(tape.cursor, 1);
        let storage = tape.channels[0].samples.as_ptr();
        tape.reset();
        assert_eq!(storage, tape.channels[0].samples.as_ptr());
        let input = [0.25, -0.5];
        assert_eq!(
            tape.process(input, &active),
            Tape::default().process(input, &active)
        );
    }
}
