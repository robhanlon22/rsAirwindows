//! ConsoleX2 and ConsoleH share tape, level detection and output filtering.
//! Each kernel chooses the sidechain signal, stereo linking and bypass timing.
use super::{
    curve,
    strip::{LinearControl, Pan},
};
use crate::{
    biquad::TransposedState,
    clip,
    filters::{Coefficients, Lowpass, angle},
    propagation::{Discontinuity, Drive},
    ramp::{Controls, Ramp},
    stages::{DampedIdle, Resume, release_gain},
    tape::TapeHack,
};

#[derive(Debug, Default)]
struct TapeChannel {
    contour: TapeHack,
    // The strip already runs at its design rate. The moving tape head
    // spans ages 0 through 255 and its drive always has unit time scale.
    delay: Box<Discontinuity<256, 1>>,
}

impl TapeChannel {
    fn reset(&mut self) {
        self.contour = TapeHack::default();
        self.delay.reset();
    }

    #[inline]
    fn process(&mut self, input: f64, scale: f64, drive: Drive) -> f64 {
        self.contour.process(input, scale, |mixed| {
            self.delay.process_scaled(mixed * drive.gain, drive) / drive.gain
        })
    }
}

/// The final step is reached only at full clockwise travel.
pub const INPUT_TRIM: crate::Menu =
    crate::Menu::with_selector(&["0.5×", "1×", "2×", "4×", "8×"], |x, _| trim_index(x));

fn trim_index(trim: f64) -> usize {
    (trim * 4.0) as usize
}

#[derive(Debug)]
pub struct TapeSettings {
    trim: f64,
    wet: f64,
    gain: f64,
    scale: f64,
}

impl TapeSettings {
    #[inline]
    pub fn new(trim: f64, more: f64, scale: f64) -> Self {
        let gain = match trim_index(trim) {
            0 => 0.5,
            2 => 2.0,
            3 => 4.0,
            4 => 8.0,
            _ => 1.0,
        };
        Self {
            trim: (more * 2.0 + 1.0) * gain,
            wet: super::engagement(more),
            gain: ((more * 0.42).powf(3.) * scale).max(1e-05),
            scale,
        }
    }
}

#[derive(Debug, Default)]
pub struct Tape {
    trim: crate::ramp::Level,
    controls: Controls<2>,
    channels: [TapeChannel; 2],
}

impl Tape {
    pub fn reset(&mut self) {
        self.trim = crate::ramp::Level::default();
        self.controls = Controls::default();
        for channel in &mut self.channels {
            channel.reset();
        }
    }

    /// The dry gain includes Trim. Keep the heads moving through a
    /// bypass so that returning to tape cannot replay an old transient.
    #[inline(always)]
    pub fn process(&mut self, input: [f64; 2], settings: &TapeSettings) -> [f64; 2] {
        let rate = settings.scale * 44100.;
        let trim = self.trim.follow(settings.trim, rate);
        let [wet, gain] = self.controls.follow([settings.wet, settings.gain], rate);
        // The design clock is fixed. Keep the unit scale visible at the
        // moving head so it can read its two integer taps directly.
        let drive = Drive::new(gain, 1.);
        let frame = input.map(|x| x * trim);
        let [left, right] = &mut self.channels;
        let tape = [
            left.process(frame[0], settings.scale, drive),
            right.process(frame[1], settings.scale, drive),
        ];
        crate::math::mix(frame, tape, wet)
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
    tuning: [f64; 3],
    sections: [Section; 3],
    cutoff: f64,
    coefficient: f64,
    tail: [f64; 2],
}

impl Crossover {
    fn tune(&mut self, frequency: f64, q: f64, rate: f64) {
        let tuning = [frequency, q, rate];
        if self.tuning == tuning {
            return;
        }
        self.tuning = tuning;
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
        self.gains = gains.map(super::strip::tone_gain);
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
    #[cfg(feature = "meters")]
    pub(super) fn periods_ms(&self, rate: f64) -> [f64; 2] {
        [self.attack, self.release].map(|step| 1000. / (rate * step))
    }

    pub fn new(threshold: f64, attack: f64, release: f64, gate: f64, scale: f64) -> Self {
        // Linked edits share the same control law before the clock and
        // threshold scales diverge.
        let speed = (1.0 - attack).powf(4.0);
        let curve = |x: f64| {
            if x == attack {
                speed
            } else {
                (1.0 - x).powf(4.0)
            }
        };
        let attack = (speed / scale).clamp(0.0001, 1.0);
        let release = (curve(release) / scale).clamp(0.0001, 1.0);
        let decay = attack.min(release);
        Self {
            threshold: curve(threshold) * 8.0,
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
    fn next_gate(&self, previous: f64, peak: f64) -> f64 {
        if peak > self.gate {
            self.hold
        } else {
            (previous - self.decay).max(1e-06)
        }
    }

    /// Advance the stereo indicator once, before either detector applies
    /// gain. Only X2Channel pauses the audio detector on bypass.
    #[inline]
    pub fn observe_stereo(&self, frame: [f64; 2], paused: bool) {
        #[cfg(not(feature = "meters"))]
        let _ = (frame, paused);
        #[cfg(feature = "meters")]
        {
            let peak = crate::math::peak(frame);
            super::meter::dynamics(peak, self.threshold, self.attack, self.release);
            if paused {
                super::meter::bypass_gate(|previous| self.next_gate(previous, peak));
            }
        }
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
        self.gate = settings.next_gate(self.gate, peak);
        self.peak = (self.peak - settings.release).max(settings.boost(peak));
        let level = self.envelope.sample(self.peak, settings.attack, self.gate);
        #[cfg(feature = "meters")]
        super::meter::detector(self.gate, level, settings.enabled());
        1.0 - (level * settings.threshold).min(1.0)
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct Endpoint {
    cuts: [f64; 2],
    mix: [f64; 2],
    gain: f64,
    angle: f64,
}

/// An immediate host render or the front half of a batch of design ticks.
#[derive(Debug)]
pub struct Render<'a> {
    precision: crate::Precision,
    changed: bool,
    pending: Option<&'a mut [Endpoint]>,
}

impl Render<'_> {
    pub fn new(precision: crate::Precision, changed: bool) -> Self {
        Self {
            precision,
            changed,
            pending: None,
        }
    }
}

/// Bounded storage for the filter targets of adjacent control runs.
#[derive(Debug)]
pub struct Batch([Endpoint; 8]);

impl Batch {
    /// Save the per-tick filter and fader targets after each control update.
    /// Short, held and oversized spans use the ordinary path.
    ///
    /// # Panics
    /// Requires the channel length to equal the total design ticks, as in
    /// [`crate::Kernel::render_runs`].
    pub fn collect<const N: usize>(
        runs: &[crate::TickRun<N>],
        left: &mut [f64],
        right: &mut [f64],
        mut process: impl FnMut(Render<'_>, &[f32; N], &mut [f64], &mut [f64]),
    ) -> Option<Self> {
        let mut batch = Self([Endpoint::default(); 8]);
        let defer = runs.len() > 1 && (4..=batch.0.len()).contains(&left.len());
        let mut start = 0;
        for run in runs {
            let end = start + run.len;
            let pass = Render {
                precision: crate::Precision::Double,
                changed: run.changed,
                pending: if defer {
                    Some(&mut batch.0[start..end])
                } else {
                    None
                },
            };
            process(
                pass,
                &run.controls,
                &mut left[start..end],
                &mut right[start..end],
            );
            start = end;
        }
        defer.then_some(batch)
    }
}

#[derive(Debug, Default)]
pub struct Output {
    cuts: angle::StereoCuts,
    mix: [f64; 2],
    tuning: [u64; 3],
    rate: f64,
    high_freq: LinearControl,
    low_freq: LinearControl,
    fader: LinearControl,
}

impl Output {
    pub fn prepare(&mut self, lowpass: f64, highpass: f64, fader: f64, scale: f64) {
        let tuning = [lowpass, highpass, scale].map(f64::to_bits);
        if tuning == self.tuning {
            self.low_freq.hold();
            self.high_freq.hold();
        } else {
            self.tuning = tuning;
            self.rate = scale * 44100.;
            let [low, high] = angle::cutoffs(lowpass, highpass, scale);
            self.mix = [super::engagement(1. - lowpass), super::engagement(highpass)];
            self.low_freq.set(low);
            self.high_freq.set(high);
        }
        self.fader.set(fader * 2.0);
    }

    #[inline]
    pub fn filter(&mut self, frame: [f64; 2], ramp: Ramp) -> [f64; 2] {
        self.cuts.console(
            frame,
            [self.low_freq.at(ramp), self.high_freq.at(ramp)],
            self.mix,
            self.rate,
        )
    }

    /// Render immediately or defer only the final cuts, fader and pan.
    /// Deferred runs always use double precision. Advancing the generator
    /// here keeps each guarded input paired with its original noise draw.
    #[inline]
    pub fn strip<'a>(
        &mut self,
        frames: impl Iterator<Item = (&'a mut f64, &'a mut f64, Ramp)>,
        pass: Render<'_>,
        noise: &mut crate::noise::Stereo,
        mut pan: Option<&mut Pan>,
        mut enter: impl FnMut([f64; 2], [f64; 2]) -> [f64; 2],
    ) {
        if let Some(pending) = pass.pending {
            for ((l, r, step), target) in frames.zip(pending) {
                let step = if pass.changed { Ramp::END } else { step };
                [*l, *r] = enter(noise.high_gain_input(*l, *r), [*l, *r]);
                noise.advance();
                *target = Endpoint {
                    cuts: [self.low_freq.at(step), self.high_freq.at(step)],
                    mix: self.mix,
                    gain: self.gain(step),
                    angle: pan.as_mut().map_or(0., |p| p.angle(step)),
                };
            }
        } else {
            self.render(
                frames,
                pass.changed,
                pass.precision,
                noise,
                enter,
                |frame, gain, step| {
                    if let Some(pan) = pan.as_mut() {
                        super::meter::sample(pan.apply(frame, gain, step).map(curve::power_encode))
                    } else {
                        Self::finish_preamp(frame, gain, step)
                    }
                },
            );
        }
    }

    /// Complete the output section after the last run at a fixed design rate.
    ///
    /// # Panics
    /// Requires the same channel lengths passed to [`Batch::collect`].
    pub fn finish_batch<const CHANNEL: bool>(
        &mut self,
        batch: &Batch,
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let finish = |frame, e: Endpoint| {
            if CHANNEL {
                super::meter::sample(Pan::scale(frame, e.gain, e.angle).map(curve::power_encode))
            } else {
                Self::finish_preamp(frame, e.gain, Ramp::END)
            }
        };
        let mut start = 0;
        while start + 4 <= left.len() {
            let input: [_; 4] = std::array::from_fn(|i| [left[start + i], right[start + i]]);
            let endpoints: [_; 4] = std::array::from_fn(|i| batch.0[start + i]);
            let wet = self.cuts.group(
                input,
                endpoints.map(|e| e.cuts),
                endpoints.map(|e| e.mix),
                self.rate,
            );
            for i in 0..4 {
                [left[start + i], right[start + i]] = finish(wet[i], endpoints[i]);
            }
            start += 4;
        }
        for i in start..left.len() {
            let e = batch.0[i];
            let filtered = self
                .cuts
                .console([left[i], right[i]], e.cuts, e.mix, self.rate);
            [left[i], right[i]] = finish(filtered, e);
        }
    }

    /// Drive adjacent design ticks through the same cut bank.
    /// The dry input and output retain the same dither draw per tick.
    ///
    /// # Panics
    /// If the iterator violates its lower size bound.
    pub fn render<'a>(
        &mut self,
        mut frames: impl Iterator<Item = (&'a mut f64, &'a mut f64, Ramp)>,
        changed: bool,
        precision: crate::Precision,
        noise: &mut crate::noise::Stereo,
        mut enter: impl FnMut([f64; 2], [f64; 2]) -> [f64; 2],
        mut finish: impl FnMut([f64; 2], f64, Ramp) -> [f64; 2],
    ) {
        const B: usize = 4;
        let ramp = |r| if changed { Ramp::END } else { r };
        while frames.size_hint().0 >= B {
            let mut preview = noise.clone();
            let mut input = [[0.; 2]; B];
            let mut cuts = [[0.; 2]; B];
            let ticks: [_; B] = std::array::from_fn(|i| {
                let (l, r, t) = frames
                    .next()
                    .expect("iterator yielded fewer frames than its lower bound");
                let step = ramp(t);
                input[i] = enter(preview.high_gain_input(*l, *r), [*l, *r]);
                preview.advance();
                cuts[i] = [self.low_freq.at(step), self.high_freq.at(step)];
                (l, r, step)
            });
            let outputs = self.cuts.group(input, cuts, [self.mix; B], self.rate);
            for ((l, r, step), out) in ticks.into_iter().zip(outputs) {
                [*l, *r] = noise.output(finish(out, self.gain(step), step), precision);
            }
        }
        while let Some((l, r, first)) = frames.next() {
            let first = ramp(first);
            let a = enter(noise.high_gain_input(*l, *r), [*l, *r]);
            let Some((x, y, second)) = frames.next() else {
                let output = finish(self.filter(a, first), self.gain(first), first);
                [*l, *r] = noise.output(output, precision);
                break;
            };
            let second = ramp(second);
            let mut previous = noise.clone();
            noise.advance();
            let b = enter(noise.high_gain_input(*x, *y), [*x, *y]);
            let cuts = [first, second].map(|r| [self.low_freq.at(r), self.high_freq.at(r)]);
            let [a, b] = self.cuts.group([a, b], cuts, [self.mix; 2], self.rate);
            [*l, *r] = previous.output(finish(a, self.gain(first), first), precision);
            [*x, *y] = noise.output(finish(b, self.gain(second), second), precision);
        }
    }
    /// Standalone preamps keep up to 8x clean trim. Several EQ boosts,
    /// compressor make-up and the fader can stack before the first attack.
    #[inline]
    pub fn preamp(&mut self, frame: [f64; 2], ramp: Ramp) -> [f64; 2] {
        Self::finish_preamp(self.filter(frame, ramp), self.gain(ramp), ramp)
    }

    #[inline]
    pub fn finish_preamp(frame: [f64; 2], gain: f64, _: Ramp) -> [f64; 2] {
        super::meter::sample(frame.map(|x| clip::soft_limit(x * gain, 8.)))
    }

    #[inline]
    pub fn gain(&mut self, ramp: Ramp) -> f64 {
        self.fader.gain(ramp)
    }
}

#[cfg(test)]
mod tests {
    use super::{Equalizer, Tape, TapeSettings};

    #[test]
    fn adjacent_strip_edits_preserve_ramp_boundaries_and_noise() {
        use super::{Batch, Output, Pan, curve};
        use crate::{Precision, TickRun, noise::Stereo, ramp::Span};

        let mut grouped = Output::default();
        let mut reference = Output::default();
        let mut grouped_pan = Pan::default();
        let mut reference_pan = Pan::default();
        let mut noise = Stereo::default();
        let mut reference_noise = Stereo::default();
        for pass in 0..80 {
            let lengths = [[1, 2, 2, 2], [2; 4], [1, 1, 1, 2], [4, 4, 1, 3]][pass % 4];
            let runs: [_; 4] = std::array::from_fn(|i| TickRun {
                controls: [
                    [0., 0., 1., 0.5],
                    [0.6, 0.1, 0.1, 0.7],
                    [0.6, 0.1, 0.1, 0.7],
                    [1., 0., 0.9, 0.2],
                ][i],
                len: lengths[i],
                changed: i != 2 && pass % 2 == 0,
            });
            let len = lengths.iter().sum();
            let mut left = [0., -0., 0.3, -0.2, 0., 0.5, 0.3, 0.1, -0.2, 0., 0., -0.];
            let mut right = left.map(|x| -x);
            let (mut want_l, mut want_r) = (left, right);
            let mut start = 0;
            for run in &runs {
                let end = start + run.len;
                let [low, high, pan, gain] = run.controls.map(f64::from);
                reference.prepare(low, high, gain, 96_000. / 44_100.);
                reference_pan.set(pan);
                let span = Span::take(&mut (pass % 4), run.len);
                for (l, r, step) in span.frames(&mut want_l[start..end], &mut want_r[start..end]) {
                    let step = if run.changed {
                        crate::ramp::Ramp::END
                    } else {
                        step
                    };
                    let wet = reference.filter(reference_noise.high_gain_input(*l, *r), step);
                    let output = reference_pan.apply(wet, reference.gain(step), step);
                    [*l, *r] =
                        reference_noise.output(output.map(curve::power_encode), Precision::Double);
                }
                start = end;
            }
            let batch = Batch::collect(
                &runs,
                &mut left[..len],
                &mut right[..len],
                |render, p, l, r| {
                    let [low, high, pan, gain] = p.map(f64::from);
                    grouped.prepare(low, high, gain, 96_000. / 44_100.);
                    grouped_pan.set(pan);
                    grouped.strip(
                        Span::take(&mut (pass % 4), l.len()).frames(l, r),
                        render,
                        &mut noise,
                        Some(&mut grouped_pan),
                        |input, _| input,
                    );
                },
            );
            if let Some(batch) = batch {
                grouped.finish_batch::<true>(&batch, &mut left[..len], &mut right[..len]);
            }
            assert_eq!(left.map(f64::to_bits), want_l.map(f64::to_bits));
            assert_eq!(right.map(f64::to_bits), want_r.map(f64::to_bits));
            assert_eq!(
                [noise.left, noise.right],
                [reference_noise.left, reference_noise.right]
            );
        }
    }

    #[test]
    fn tape_history_covers_the_full_driven_head_and_reset() {
        use crate::propagation::{Discontinuity, Drive};

        let mut short = Discontinuity::<256, 1>::default();
        let mut reference = Discontinuity::<256>::default();
        for pass in 0..2 {
            for tick in 0..4096 {
                let control = f64::from((tick * 7 + 3) % 241) / 240.;
                let drive = Drive::new(control * 0.17 + 1e-5, 1.);
                let sample = match tick % 500 {
                    0..=150 => -5.,
                    151..=200 => 0.,
                    201..=250 => -0.,
                    _ => (f64::from(pass + tick) * 0.007).sin() * drive.gain,
                };
                assert_eq!(
                    short.process_scaled(sample, drive).to_bits(),
                    reference.process_scaled(sample, drive).to_bits()
                );
            }
            short.reset();
            reference.reset();
        }
    }

    #[test]
    fn switching_to_the_lowest_cutoff_does_not_pump_silent_eq_stages() {
        for rate in [44100., 96000.] {
            let mut eq = Equalizer::default();
            let mut tape = Tape::default();
            // The four-then-two tape cascade and its drive are calibrated together.
            let settings = TapeSettings::new(1.0, 1.0, 96000. / 44100.);
            let mut noise = crate::noise::Stereo::default();
            eq.prepare([1.0; 8], rate, 1, [0; 2]);
            for i in 0..256 {
                let sample = (f64::from(i) * 0.37).sin();
                let input = tape.process(noise.input(sample, -sample), &settings);
                eq.process(input);
                noise.advance();
            }
            // Muted bands keep updating histories that become audible when
            // the bands reopen. Bound their energy when moving the cutoff.
            eq.prepare([0.0; 8], rate, 1, [0; 2]);
            for _ in 0..256 {
                eq.process(noise.input(0.0, 0.0));
                noise.advance();
            }
            for crossover in [&eq.mid, &eq.low] {
                for channel in &crossover.sections[2].channels {
                    assert!(
                        channel.z1.abs() < 4.0 && channel.z2.abs() < 4.0,
                        "z1={} z2={}",
                        channel.z1,
                        channel.z2
                    );
                }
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
    fn tape_bypass_reaches_exact_trim_and_reset_reuses_storage() {
        let mut tape = Tape::default();
        let active = TapeSettings::new(0.5, 0.6, 2.);
        let bypass = TapeSettings::new(0.5, 0., 2.);
        tape.process([0.2, 0.3], &active);
        let first = tape.process([0.2, 0.3], &bypass);
        assert_ne!(first, [0.4, 0.6]);
        for _ in 0..175 {
            tape.process([0.2, 0.3], &bypass);
        }
        assert_eq!(tape.process([0.2, 0.3], &bypass), [0.4, 0.6]);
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
        let mut block = |more, frames, left| {
            let settings = TapeSettings::new(1., more, 96_000. / 44_100.);
            let mut result = 0.;
            for _ in 0..frames {
                let [l, r] = tape.process([left, -0.125], &settings);
                let [_, expected] = reference.process([0.125, -0.125], &settings);
                assert_eq!(r, expected);
                result = l;
            }
            result
        };
        block(1., 1024, 0.125);
        for _ in 0..64 {
            block(0., 1024, 0.);
            assert_eq!(block(1., 1, 0.), 0.);
        }
        assert!(block(1., 1, 0.5) > 0.);
    }

    #[test]
    fn tape_history_is_independent_of_bypass_partition() {
        fn render(split: bool) -> [f64; 3] {
            let mut tape = Tape::default();
            let mut block = |more: f64, left: &[f64], right: &[f64]| {
                let settings = TapeSettings::new(1., more, 2.);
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
            // The two channels last received audio one frame apart.
            let n = if split { 1 } else { 2 };
            for gap in [0.; 2].chunks(n) {
                block(0., gap, gap);
            }
            [0.4, 0.2, 0.75].map(|x| block(on, &[x], &[x]))
        }
        assert_eq!(render(false), render(true));
    }
}
