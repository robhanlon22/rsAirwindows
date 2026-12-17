//! ConsoleX2 and ConsoleH share tape, level detection and output filtering.
//! Each kernel chooses the sidechain signal, stereo linking and bypass timing.
use super::strip::LinearControl;
use crate::{
    biquad::TransposedState,
    clip,
    filters::{Coefficients, Lowpass, angle},
    propagation::Discontinuity,
    ramp::Ramp,
    stages::{DampedIdle, Resume, TapIdle, release_gain},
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

#[derive(Debug, Default)]
struct TapeChannel {
    before: Averages,
    after: Averages,
    last: f64,
    delay: Box<Discontinuity<256>>,
}

impl TapeChannel {
    fn reset(&mut self) {
        self.before = Averages::default();
        self.after = Averages::default();
        self.last = 0.0;
        self.delay.reset();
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
        let drive = settings.discontinuity;
        let delayed = self.delay.process_scaled(mixed * drive, drive) / drive;
        let saturated = clip::soft_saturate(delayed);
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
    fn new(trim: f64, more: f64, scale: f64) -> Self {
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
    idle: TapIdle,
    channels: [TapeChannel; 2],
    cursor: usize,
}

impl Tape {
    pub fn reset(&mut self) {
        self.idle = TapIdle::default();
        for channel in &mut self.channels {
            channel.reset();
        }
        self.cursor = 0;
    }

    /// More is fixed for this render call. Advance the bypass timer
    /// once and retire just the expired channel's averages and delay.
    pub fn prepare(
        &mut self,
        trim: f64,
        more: f64,
        scale: f64,
        frames: usize,
        quiet: [usize; 2],
    ) -> TapeSettings {
        let settings = TapeSettings::new(trim, more, scale);
        let expired = self.idle.retire(settings.enabled, frames, quiet);
        // Each quiet side can expire in a different host block.
        // Only the shared return from sustained bypass restarts the clock.
        if settings.enabled && expired == [true; 2] {
            self.cursor = 0;
        }
        for (channel, clear) in self.channels.iter_mut().zip(expired) {
            if clear {
                channel.reset();
            }
        }
        settings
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
    k: f64,
    resonance: f64,
    norm: f64,
}

impl Section {
    fn tune(&mut self, k: f64, resonance: f64) {
        if self.k == k && self.resonance == resonance {
            return;
        }
        let norm = 1.0 / (1.0 + k / resonance + k * k);
        if self.k > 0.0 {
            // A transposed low-pass stores scaled sums of the trapezoidal
            // band and low integrator states. Carry those states across a
            // retune. Reusing z1 and z2 directly can pump a silent cascade.
            let inv = 0.5 / self.norm;
            for state in &mut self.channels {
                let low = (state.z1 - state.z2) * inv;
                let band = (state.z1 + state.z2) * inv / self.k - low / self.resonance;
                let common = k * norm * (band + low / resonance);
                state.z1 = common + norm * low;
                state.z2 = common - norm * low;
            }
        }
        self.k = k;
        self.resonance = resonance;
        self.norm = norm;
        self.coefficients = Coefficients::from_warped::<Lowpass>(k, resonance);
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
    cutoff: f64,
    coefficient: f64,
    tail: [f64; 2],
}

impl Crossover {
    fn tune(&mut self, frequency: f64, q: f64, rate: f64) {
        let normalized = frequency.powf(3.0) * 20000.0 / rate;
        // Only the three biquads clamp the cutoff. The one-pole tail
        // always follows the frequency that came from the controls.
        let k = 2.0 - (2.0 * std::f64::consts::PI * normalized).cos();
        self.coefficient = -(k * k - 1.0).sqrt() + k;
        let cutoff = normalized.clamp(0.00025, 0.4999);
        let warped = if self.cutoff == cutoff {
            self.sections[0].k
        } else {
            self.cutoff = cutoff;
            (std::f64::consts::PI * cutoff).tan()
        };
        let factors = [2.2469796, 0.80193774, 0.55495813];
        for (section, factor) in self.sections.iter_mut().zip(factors) {
            section.tune(warped, factor * q);
        }
    }

    fn finish(&mut self, input: f64, channel: usize) -> f64 {
        let state = &mut self.tail[channel];
        let amount = 1.0 - self.coefficient;
        let previous = crate::math::release_near_dc(*state, amount);
        *state = previous * self.coefficient + input * amount;
        *state
    }
}

#[derive(Debug, Default)]
pub struct Equalizer {
    idle: DampedIdle,
    gains: [f64; 4],
    high: Crossover,
    mid: Crossover,
    low: Crossover,
}

// All four X2 effects keep the same ordering in saved host state.
fn split_controls(controls: [f64; 8]) -> ([f64; 4], [f64; 4]) {
    let [high, upper, lower, bass, high_f, upper_f, lower_f, bass_f] = controls;
    (
        [high, upper, lower, bass],
        [high_f, upper_f, lower_f, bass_f],
    )
}

impl Equalizer {
    fn set_gains(&mut self, gains: [f64; 4]) {
        self.gains = gains.map(|x| {
            let gain = (x - 0.5) * 2.0;
            1.0 + gain * gain.abs() * gain.abs()
        });
    }
    fn update_sections(&mut self, frequencies: [f64; 4], rate: f64) {
        let [treble, upper, lower, bass] = frequencies.map(|x| x - 0.5);
        let high = 0.75 + (treble + treble + treble + upper) * 0.125;
        let low = 0.25 + (lower + bass + bass + bass) * 0.125;
        let mid = high * 0.5 + low * 0.5 + (upper + lower) * 0.125;
        for (band, frequency, delta) in [
            (&mut self.high, high, upper - treble),
            (&mut self.mid, mid, lower - upper),
            (&mut self.low, low, bass - lower),
        ] {
            band.tune(frequency, (1.0 + delta).clamp(0.125, 4.0), rate);
        }
    }

    fn active(&mut self, gains: [f64; 4], frames: usize, quiet: [usize; 2]) -> bool {
        self.set_gains(gains);
        let active = self.gains != [1.0; 4];
        match self.idle.advance(active, frames, quiet) {
            Resume::Reset => {
                self.high = Crossover::default();
                self.mid = Crossover::default();
                self.low = Crossover::default();
            }
            Resume::Release(missed) => {
                for (ch, frames) in missed.into_iter().enumerate() {
                    if frames > 0 {
                        let gain = release_gain(frames);
                        for band in [&mut self.high, &mut self.mid, &mut self.low] {
                            for section in &mut band.sections {
                                section.channels[ch].decay(gain);
                            }
                            band.tail[ch] = crate::noise::flush_tiny(band.tail[ch] * gain);
                        }
                    }
                }
            }
            Resume::Hold => {}
        }
        active
    }

    pub fn prepare(&mut self, controls: [f64; 8], rate: f64, frames: usize, quiet: [usize; 2]) {
        let (gains, frequencies) = split_controls(controls);
        if self.active(gains, frames, quiet) {
            self.update_sections(frequencies, rate);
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
}

impl StandaloneEq {
    pub fn prepare(&mut self, controls: [f64; 8], rate: f64) {
        let (gains, frequencies) = split_controls(controls);
        self.eq.set_gains(gains);
        self.eq.update_sections(frequencies, rate);
    }

    #[inline]
    pub fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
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

#[derive(Debug, Default)]
pub struct Output {
    cuts: angle::StereoCuts,
    high_freq: LinearControl,
    low_freq: LinearControl,
    fader: LinearControl,
}

impl Output {
    pub fn prepare(&mut self, lowpass: f64, highpass: f64, fader: f64, scale: f64) {
        let [low, high] = angle::cutoffs(lowpass, highpass, scale);
        self.low_freq.set(low);
        self.high_freq.set(high);
        self.fader.set(fader * 2.0);
    }

    #[inline]
    pub fn filter(&mut self, frame: [f64; 2], ramp: Ramp) -> [f64; 2] {
        self.cuts
            .process(frame, [self.low_freq.at(ramp), self.high_freq.at(ramp)])
    }

    /// Standalone preamps keep up to 8x clean trim. Several EQ boosts,
    /// compressor make-up and the fader can stack before the first attack.
    // The filter and fader share the caller's ramp in this per-frame path.
    #[inline(always)]
    pub fn preamp(&mut self, frame: [f64; 2], ramp: Ramp) -> [f64; 2] {
        let filtered = self.filter(frame, ramp);
        let gain = self.gain(ramp);
        filtered.map(|x| clip::soft_limit(x * gain, 8.0))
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
        eq.prepare([1.0; 8], 44100.0, 1, [0; 2]);
        for i in 0..256 {
            let sample = (f64::from(i) * 0.37).sin();
            let input = tape.process(noise.input(sample, -sample), &settings);
            eq.process(input);
            noise.advance();
        }
        // Muted bands keep updating histories that become audible when
        // the bands reopen. Bound their energy when moving the cutoff.
        eq.prepare([0.0; 8], 44100.0, 1, [0; 2]);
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
    fn low_pass_retunes_match_independent_integrators() {
        // Compare with the trapezoidal state-variable recurrence from
        // https://cytomic.com/files/dsp/SvfLinearTrapezoidalSin.pdf.
        let mut section = super::Section::default();
        let (mut band, mut low) = (0., 0.);
        for i in 0..12_000 {
            let cutoff = [0.00025, 0.08, 0.4999, 0.02][(i / 32) % 4];
            let q = [0.07, 1., 4.5][(i / 13) % 3];
            let k = (std::f64::consts::PI * cutoff).tan();
            let input = (i as f64 * 0.193).sin() * 0.25;
            let bp = (band + k * (input - low)) / (1. + k * (k + 1. / q));
            let lp = low + k * bp;
            band = 2. * bp - band;
            low = 2. * lp - low;
            section.tune(k, q);
            let actual = section.process::<64>(input, 0);
            // At 0.4999 of the rate, norm is about 1e-7. Recovering
            // low from nearly equal delays loses up to seven digits.
            assert!((lp - actual).abs() < 1e-8, "frame {i}: {actual} vs {lp}");
            assert_eq!(section.process::<64>(0., 1), 0.);
        }
    }

    #[test]
    fn the_lowest_one_pole_setting_releases_previous_audio() {
        let mut crossover = super::Crossover::default();
        crossover.tune(0.25, 1., 192_000.);
        assert!(crossover.finish(1., 0) > 0.001);
        crossover.tune(0., 1., 192_000.);
        for _ in 0..8192 {
            crossover.finish(0., 0);
        }
        assert!(crossover.tail[0].abs() < 1e-24);
    }

    #[test]
    fn a_short_tape_bypass_keeps_the_trim_and_freezes_the_history() {
        let mut tape = Tape::default();
        let active = tape.prepare(0.5, 0.6, 2.0, 1, [0; 2]);
        tape.process([0.2, 0.3], &active);
        let bypass = tape.prepare(0.5, 0.0, 2.0, 1, [0; 2]);
        assert_eq!(tape.process([0.2, 0.3], &bypass), [0.4, 0.6]);
        assert_eq!(tape.cursor, 1);
        let storage = std::ptr::from_ref(tape.channels[0].delay.as_ref());
        tape.reset();
        assert_eq!(storage, std::ptr::from_ref(tape.channels[0].delay.as_ref()));
        let input = [0.25, -0.5];
        assert_eq!(
            tape.process(input, &active),
            Tape::default().process(input, &active)
        );
    }

    #[test]
    fn tape_delay_discards_stale_samples_on_the_quiet_channel() {
        let mut tape = Tape::default();
        let mut reference = Tape::default();
        let mut silence = crate::stages::StereoSilence::default();
        let mut block = |more, frames, left| {
            let in_progress = [left; 1024];
            let active_right = [-0.125; 1024];
            let quiet = silence.count_block([&in_progress[..frames], &active_right[..frames]]);
            let scale = 96_000. / 44_100.;
            let settings = tape.prepare(1., more, scale, frames, quiet);
            let live = reference.prepare(1., more, scale, frames, [0; 2]);
            let mut result = 0.;
            for _ in 0..frames {
                let [l, r] = tape.process([left, -0.125], &settings);
                let [_, expected] = reference.process([0.125, -0.125], &live);
                assert_eq!(r, expected);
                result = l;
            }
            result
        };
        block(1., 1024, 0.125);
        for i in 0..64 {
            block(0., 1024, 0.);
            let sample = block(1., 1, 0.);
            if i == 0 {
                assert!(sample.abs() > 0.1);
            }
        }
        assert_eq!(block(1., 1, 0.5), 0.);
    }

    #[test]
    fn separate_tape_expirations_do_not_restart_the_shared_cursor() {
        fn render(split: bool) -> [f64; 3] {
            let mut tape = Tape::default();
            let mut silence = crate::stages::StereoSilence::default();
            let mut block = |more: f64, left: &[f64], right: &[f64]| {
                let quiet = silence.count_block([left, right]);
                let settings = tape.prepare(1., more, 2., left.len(), quiet);
                let mut last = 0.;
                for (&l, &r) in left.iter().zip(right) {
                    last = tape.process([l, r], &settings)[0];
                }
                last
            };
            let on = 1. / 64.;
            block(on, &[0.125], &[0.125]);
            let mut right = [0.; 1024];
            right[0] = 0.125;
            block(0., &[0.; 1024], &right);
            block(on, &[0.], &[0.]);
            block(0., &[0.; 1023], &[0.; 1023]);
            // The two holds now have 2,048 and 2,047 silent frames.
            let n = if split { 1 } else { 2 };
            for gap in [0.; 2].chunks(n) {
                block(0., gap, gap);
            }
            [0.4, 0.2, 0.75].map(|x| block(on, &[x], &[x]))
        }
        assert_eq!(render(false), render(true));
    }
}
