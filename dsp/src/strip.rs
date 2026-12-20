//! Common channel strip circuitry. The host effect chooses where to take
//! the EQ reference sample and which clocks keep running during bypass.
use crate::{
    clip::SINE_LIMIT,
    math,
    noise::flush_tiny,
    stages::{DampedIdle, HISTORY_FRAMES, Resume, release_gain},
};

fn integrate(state: &mut f64, input: f64, amount: f64) -> f64 {
    *state = *state * (1.0 - amount) + input * amount;
    *state
}

#[derive(Debug)]
pub struct Tone {
    density: [f64; 3],
    treble: f64,
    bass: f64,
}

fn treble_khz(control: f32) -> f64 {
    f64::from(control * control) * 15.0 + 1.0
}
fn bass_hz(control: f32) -> f64 {
    f64::from(control * control) * 1570.0 + 30.0
}

impl Tone {
    pub fn new(rate: f64, levels: [f32; 3], high: f32, low: f32) -> Self {
        Self {
            density: levels
                .map(|level| 10.0_f64.powf((f64::from(level) * 12.0 - 6.0) / 20.0) - 1.0),
            treble: treble_khz(high) * 1000.0 / rate,
            bass: bass_hz(low) * 10.0 / rate,
        }
    }
    pub fn active(&self) -> bool {
        self.density != [0.0; 3]
    }
}

/// Frames since each phase last processed a sample. A repeated
/// one-frame bypass can skip the same phase indefinitely.
#[derive(Debug)]
struct Phases<const N: usize> {
    age: [usize; N],
    running: bool,
}

impl<const N: usize> Default for Phases<N> {
    fn default() -> Self {
        Self {
            age: [0; N],
            running: false,
        }
    }
}

impl<const N: usize> Phases<N> {
    fn skip(&mut self, frames: usize) {
        self.running = false;
        for age in &mut self.age {
            *age = age.saturating_add(frames);
        }
    }

    fn most_recent(&self) -> usize {
        let mut live = 0;
        for i in 1..N {
            if self.age[i] < self.age[live] {
                live = i;
            }
        }
        live
    }

    fn advance(
        &mut self,
        enabled: bool,
        first: usize,
        frames: usize,
        mut restore: impl FnMut(usize, usize),
    ) {
        if frames == 0 {
            return;
        }
        if !enabled {
            self.skip(frames);
            return;
        }
        if !self.running {
            self.running = true;
            let live = self.most_recent();
            // Prepare the first cycle together, even if the host splits it.
            // A complete bypass already cleared the entire bank.
            if self.age[live] < HISTORY_FRAMES {
                for offset in 0..N {
                    let i = (first + offset) % N;
                    if self.age[i] >= HISTORY_FRAMES - offset && i != live {
                        restore(i, live);
                    }
                }
            }
        }
        // Count the trailing frames after each phase's last turn.
        // A block shorter than one cycle can miss a phase entirely.
        let last = (first + (frames - 1) % N) % N;
        for (i, age) in self.age.iter_mut().enumerate() {
            let tail = (last + N - i) % N;
            *age = if tail < frames {
                tail
            } else {
                age.saturating_add(frames)
            };
        }
    }
}

/// A strip alternates either the detector or the EQ independently
/// of the control that turns that section on.
#[derive(Debug, Default)]
pub struct Alternation(Phases<2>);

impl Alternation {
    /// CStrip keeps alternating even while compression is off.
    pub fn prepare_gain(
        &mut self,
        compressor: &mut Compressor,
        settings: &Compression,
        bank: usize,
        frames: usize,
    ) {
        self.0
            .advance(settings.active(), bank ^ 1, frames, |i, live| {
                for pair in &mut compressor.channels {
                    pair.positive.gain[i] = pair.positive.gain[live];
                    pair.negative.gain[i] = pair.negative.gain[live];
                }
            });
    }

    /// CStrip2 holds one bank when compression stops. With the EQ
    /// switched out neither bank sees the signal, even if the clock runs.
    pub fn prepare_eq(
        &mut self,
        eq: &mut [Equalizer; 2],
        tone: &Tone,
        compression: &Compression,
        bank: usize,
        frames: usize,
    ) {
        let phases = &mut self.0;
        if frames > 0 && tone.active() && !compression.active() {
            if phases.age[bank] >= HISTORY_FRAMES && phases.age[bank ^ 1] < HISTORY_FRAMES {
                for channel in eq {
                    channel.resume_alternation(bank ^ 1);
                }
            }
            phases.skip(frames);
            phases.age[bank] = 0;
        } else {
            // A short compressor pulse can revisit one parked bank
            // forever without reaching HISTORY_FRAMES between visits.
            // If the other bank alone kept running, resume from that
            // bank. Preserve the usual one-frame difference between
            // neighbors when compression was already alternating.
            if frames > 0 && tone.active() && phases.age[bank] == 0 && phases.age[bank ^ 1] > 1 {
                for channel in eq.iter_mut() {
                    channel.resume_alternation(bank);
                }
            }
            phases.advance(tone.active(), bank ^ 1, frames, |_, live| {
                for channel in eq.iter_mut() {
                    channel.resume_alternation(live);
                }
            });
        }
    }
}

#[derive(Debug, Default)]
pub struct Equalizer {
    last: f64,
    phase: usize,
    triplet: [f64; 3],
    high: [f64; 6],
    low: [f64; 6],
}

impl Equalizer {
    pub fn advance(&mut self, input: f64) -> f64 {
        self.phase = (self.phase + 1) % 3;
        std::mem::replace(&mut self.last, input)
    }

    // The half-rate pair occupies indices 3 and 4 in each band.
    fn resume_alternation(&mut self, live: usize) {
        self.high[3 + (live ^ 1)] = self.high[3 + live];
        self.low[3 + (live ^ 1)] = self.low[3 + live];
    }

    fn release_bands(&mut self, gain: f64) {
        for sample in self
            .high
            .iter_mut()
            .chain(&mut self.low)
            .chain(&mut self.triplet)
        {
            *sample = flush_tiny(*sample * gain);
        }
    }

    /// CStrip2 freezes the reference sample along with the bands.
    pub fn release(&mut self, missed: usize) {
        if missed > 0 {
            let gain = release_gain(missed);
            self.last = flush_tiny(self.last * gain);
            self.release_bands(gain);
        }
    }

    fn excite_treble(&mut self, difference: f64, intensity: f64) -> f64 {
        self.triplet[self.phase] += difference;
        self.triplet[(self.phase + 2) % 3] -= difference;
        let correction = self.triplet[self.phase] * intensity;
        for cell in &mut self.triplet {
            *cell /= 2.0;
        }
        correction
    }

    fn shape_band(sample: f64, density: f64) -> f64 {
        let x = sample * (density + 1.0);
        let angle = (x.abs() * SINE_LIMIT).min(SINE_LIMIT);
        let shaped = if density > 0.0 {
            angle.sin()
        } else {
            1.0 - angle.cos()
        };
        let mix = density.abs();
        if x > 0.0 {
            x * (1.0 - mix) + shaped * mix
        } else {
            x * (1.0 - mix) - shaped * mix
        }
    }

    pub fn process(&mut self, signal: f64, previous: f64, bank: usize, tone: &Tone) -> f64 {
        let [treble, mid, bass] = tone.density;
        let mut high = signal - integrate(&mut self.high[self.phase], signal, tone.treble);
        let mut low = integrate(&mut self.low[self.phase], signal, tone.bass);
        high += self.excite_treble(previous - signal, -treble);
        // Follow the three-phase crossover with a half-rate pair and a
        // full-rate section. The mid band is what the two paths leave behind.
        for i in [3 + bank, 5] {
            high -= integrate(&mut self.high[i], high, tone.treble);
            low = integrate(&mut self.low[i], low, tone.bass);
        }
        Self::shape_band(signal - low - high, mid)
            + Self::shape_band(high, treble)
            + Self::shape_band(low, bass)
    }
}

#[derive(Debug)]
pub struct Cuts {
    rate: f64,
    high: f64,
    low: f64,
    high_mix: f64,
    low_mix: f64,
    pub output: f64,
}

impl Cuts {
    pub fn new(rate: f64, lowpass: f32, highpass: f32, output: f32) -> Self {
        let high = bass_hz(highpass);
        let low = treble_khz(lowpass);
        Self {
            rate,
            high: high / 44100.,
            low: (low * 0.0188 + 0.7).min(1.0),
            // A hard decision at 30.01 Hz or 15.99 kHz can leave the
            // previous cutoff audible on just one side of a tiny edit.
            high_mix: crate::ramp::engagement(f64::from(highpass)),
            low_mix: crate::ramp::engagement(1. - f64::from(lowpass)),
            output: 10.0_f64.powf((f64::from(output) * 36.0 - 18.0) / 20.0),
        }
    }
}

#[derive(Debug, Default)]
pub struct Filters {
    channels: [Channel; 2],
    eq_idle: DampedIdle,
    high_idle: DampedIdle,
    low_idle: DampedIdle,
    high_banks: Phases<2>,
    low_banks: Phases<2>,
    eq_banks: Phases<2>,
    crossovers: Phases<3>,
}

impl Filters {
    /// Account for a closed gate after it has processed the block.
    pub fn record_quiet(&mut self, cuts: &Cuts, tone: &Tone, quiet: [usize; 2]) {
        if cuts.high_mix == 0. {
            self.high_idle.record_quiet(quiet);
        }
        if cuts.low_mix == 0. {
            self.low_idle.record_quiet(quiet);
        }
        if !tone.active() {
            self.eq_idle.record_quiet(quiet);
        }
    }

    /// Both channels share the bypass switches. Only a quiet channel
    /// releases during a series of short gaps.
    pub fn prepare(
        &mut self,
        cuts: &Cuts,
        tone: &Tone,
        bank: usize,
        frames: usize,
        quiet: [usize; 2],
    ) -> &mut [Channel; 2] {
        let high = self.high_idle.advance(cuts.high_mix > 0., frames, quiet);
        let low = self.low_idle.advance(cuts.low_mix > 0., frames, quiet);
        let eq = self.eq_idle.advance(tone.active(), frames, quiet);
        for (ch, state) in self.channels.iter_mut().enumerate() {
            if let Some(gain) = high.gain(ch) {
                for sample in state
                    .highpass
                    .iter_mut()
                    .flatten()
                    .chain(&mut state.high_tail)
                {
                    *sample = flush_tiny(*sample * gain);
                }
            }
            if let Some(gain) = low.gain(ch) {
                for sample in state.lowpass.iter_mut().flatten() {
                    *sample = flush_tiny(*sample * gain);
                }
                state.low_tail = flush_tiny(state.low_tail * gain);
            }
            if let Some(gain) = eq.gain(ch) {
                // EQ and CStrip keep advancing the reference and phase.
                state.eq.release_bands(gain);
            }
        }
        let first = bank ^ 1;
        self.high_banks
            .advance(cuts.high_mix > 0., first, frames, |i, live| {
                for ch in &mut self.channels {
                    ch.highpass[i] = ch.highpass[live];
                }
            });
        self.low_banks
            .advance(cuts.low_mix > 0., first, frames, |i, live| {
                for ch in &mut self.channels {
                    ch.lowpass[i] = ch.lowpass[live];
                }
            });
        self.eq_banks
            .advance(tone.active(), first, frames, |_, live| {
                for ch in &mut self.channels {
                    ch.eq.resume_alternation(live);
                }
            });
        self.crossovers.advance(
            tone.active(),
            (self.channels[0].eq.phase + 1) % 3,
            frames,
            |i, live| {
                for ch in &mut self.channels {
                    ch.eq.high[i] = ch.eq.high[live];
                    ch.eq.low[i] = ch.eq.low[live];
                }
            },
        );
        &mut self.channels
    }
}

#[derive(Debug, Default)]
pub struct Channel {
    pub eq: Equalizer,
    high_control: crate::ramp::Switched<1>,
    low_control: crate::ramp::Switched<1>,
    highpass: [[f64; 4]; 2],
    high_tail: [f64; 2],
    lowpass: [[f64; 5]; 2],
    low_tail: f64,
}

impl Channel {
    pub fn highpass(&mut self, mut sample: f64, bank: usize, cuts: &Cuts) -> f64 {
        let dry = sample;
        if let Some(([amount], wet)) =
            self.high_control
                .engage([cuts.high], cuts.high_mix, cuts.rate)
        {
            let filter = math::Lowpass::new(amount, cuts.rate);
            for stage in self.highpass[bank].iter_mut().chain(&mut self.high_tail) {
                sample -= filter.process(stage, sample);
            }
            sample = sample * wet + dry * (1. - wet);
        }
        sample
    }

    pub fn lowpass(&mut self, mut sample: f64, bank: usize, cuts: &Cuts) -> f64 {
        let dry = sample;
        if let Some(([amount], wet)) = self.low_control.engage([cuts.low], cuts.low_mix, cuts.rate)
        {
            let filter = math::Lowpass::new(amount, cuts.rate);
            for stage in &mut self.lowpass[bank] {
                sample = filter.process(stage, sample);
            }
            // Only the first of the two final blends is retained as history.
            let tail = filter.process(&mut self.low_tail, sample);
            sample = tail * (1.0 - amount) + sample * amount;
            sample = sample * wet + dry * (1. - wet);
        }
        sample * cuts.output
    }
}

#[derive(Debug)]
pub struct Compression {
    gain: f64,
    makeup: f64,
    speed: f64,
}

impl Compression {
    pub fn new(rate: f64, amount: f32, speed: f32) -> Self {
        let gain = f64::from(amount).powf(4.0) * 35.0 + 1.0;
        Self {
            gain,
            makeup: (gain - 1.0) / 1.2 + 1.0,
            speed: (0.008 * f64::from(speed).powf(2.0) + 0.0004) / math::scale(rate),
        }
    }
    pub fn active(&self) -> bool {
        self.gain > 1.0
    }
}

#[derive(Debug)]
struct Detector {
    last: f64,
    target: f64,
    gain: [f64; 2],
}

impl Default for Detector {
    fn default() -> Self {
        Self {
            last: 0.0,
            target: 1.0,
            gain: [1.0; 2],
        }
    }
}

impl Detector {
    fn release(&mut self, retained: f64) {
        self.last = flush_tiny(self.last * retained);
        self.target = 1.0 + (self.target - 1.0) * retained;
        for gain in &mut self.gain {
            *gain = 1.0 + (*gain - 1.0) * retained;
        }
    }

    fn weight(&mut self, sample: f64, speed: f64) -> f64 {
        const WEIGHT: f64 = 0.6180339887498949;
        let level = (sample * WEIGHT + self.last * (1.0 - WEIGHT) + 1.0).max(0.0);
        self.last = sample;
        self.target = crate::linked::butter::detector_target(self.target, level, speed);
        (level / 2.0).min(1.0)
    }

    fn track(&mut self, sample: f64, bank: usize, update: bool, speed: f64) -> f64 {
        let weight = self.weight(sample, speed);
        if update {
            integrate(&mut self.gain[bank], (1.0 / self.target).powf(2.0), speed);
        }
        self.gain[bank] * weight
    }

    fn update_during_silence(&mut self, sample: f64, bank: usize, speed: f64) -> f64 {
        let weight = self.weight(sample, speed);
        let gain = crate::linked::butter::release_target_gain(self.target);
        integrate(&mut self.gain[bank], gain, speed) * weight
    }
}

#[derive(Debug, Default)]
struct PolarityPair {
    silence: crate::stages::SilentFrames,
    positive: Detector,
    negative: Detector,
}

#[derive(Debug, Default)]
pub struct Compressor {
    channels: [PolarityPair; 2],
    idle: DampedIdle,
}

impl Compressor {
    /// Only a bypassed detector needs the deferred silence count.
    pub fn record_quiet(&mut self, settings: &Compression, quiet: [usize; 2]) {
        if !settings.active() {
            self.idle.record_quiet(quiet);
        }
    }

    /// Reset expired banks or release gain for skipped quiet frames.
    pub fn prepare(&mut self, settings: &Compression, frames: usize, quiet: [usize; 2]) {
        match self.idle.advance(settings.active(), frames, quiet) {
            Resume::Reset => {
                self.channels = Default::default();
            }
            Resume::Release(missed) => {
                for (pair, elapsed) in self.channels.iter_mut().zip(missed) {
                    if elapsed > 0 {
                        let retained = release_gain(elapsed);
                        pair.positive.release(retained);
                        pair.negative.release(retained);
                    }
                }
            }
            Resume::Hold => {}
        }
    }
    /// Observe the source before noise injection and the filtered
    /// input at the compressor. A closed gate supplies zero as the source.
    pub fn compress(
        &mut self,
        channel: usize,
        source: f64,
        input: f64,
        bank: usize,
        settings: &Compression,
    ) -> f64 {
        let pair = &mut self.channels[channel];
        let x = input * settings.gain;
        // A closed gate can silence a live source. Conversely, either
        // strip's filters can still be ringing after the source stops.
        // Start the hold only when both the source and detector are quiet.
        // Allow both the guard sample and its high-pass reference.
        let guard = crate::noise::high_gain_denormal(0., u32::MAX);
        let observed = if input.abs() > 2.0 * guard {
            input
        } else {
            source
        };
        if pair.silence.advance(observed) > 0 {
            let positive = pair.positive.update_during_silence(x, bank, settings.speed);
            let negative = pair
                .negative
                .update_during_silence(-x, bank, settings.speed);
            return x * (positive + negative) / settings.makeup;
        }
        let positive = pair.positive.track(x, bank, x > 0.0, settings.speed);
        let negative = pair.negative.track(-x, bank, x <= 0.0, settings.speed);
        x * (positive + negative) / settings.makeup
    }
}

#[test]
fn only_expired_crossover_phases_resume_from_the_live_phase() {
    // The last cycle ended on 2. Phase 0 is two frames older
    // and phase 1 is one frame older. Reopen in order 1, 2, 0.
    for (gap, expected) in [
        (HISTORY_FRAMES - 5, [1, 2, 3]),
        (HISTORY_FRAMES - 4, [3, 2, 3]),
        (HISTORY_FRAMES - 1, [3, 3, 3]),
    ] {
        for split in [false, true] {
            let mut phases = Phases::<3>::default();
            let mut state = [1, 2, 3];
            phases.advance(true, 0, 3, |_, _| panic!("initial cycle"));
            phases.advance(false, 0, gap, |_, _| panic!("bypass"));
            let mut restore = |i, live| state[i] = state[live];
            phases.advance(true, 1, 0, &mut restore);
            if split {
                for i in [1, 2, 0] {
                    phases.advance(true, i, 1, &mut restore);
                }
            } else {
                phases.advance(true, 1, 3, &mut restore);
            }
            assert_eq!(state, expected, "{gap} skipped frames, split {split}");
            assert_eq!(phases.age, [0, 2, 1]);
        }
    }
}
