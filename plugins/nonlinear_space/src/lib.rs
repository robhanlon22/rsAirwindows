//! NonlinearSpace · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, math, noise,
    ramp::Control,
    resample::WetClock,
    reverb::{STAGE_DELAYS, reverse_index},
};
use metadata::MODES;
use std::array;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

// Only SmpRate changes the delay lengths. Reserve enough for its
// largest setting, regardless of the host's processing rate.
const MAX_SCALE: f64 = 96.0 / 44.1;
const DIFFUSERS: [usize; 2] = [2346, 1332];

const fn predelay(scale: f64) -> usize {
    (STAGE_DELAYS[0] as f64 * (0.222 * scale)) as usize
}

fn room_length(nominal: usize, scale: f64) -> usize {
    (nominal as f64 * (0.203 * scale)) as usize
}

// Keep this span of writes and the previous one. Even the longest
// line has completed a full pass by the time its oldest samples expire.
const SPAN: usize = predelay(MAX_SCALE) + 1;

// Only the word being written advances. Neither a room edit nor
// crossing a span needs to walk the rest of the line.
#[derive(Default, Clone, Copy)]
struct Writes {
    span: u64,
    previous: u64,
    current: u64,
}

impl Writes {
    #[inline]
    fn record(&mut self, slot: usize, span: u64) {
        if self.span != span {
            self.previous = if self.span.wrapping_add(1) == span {
                self.current
            } else {
                0
            };
            self.current = 0;
            self.span = span;
        }
        self.current |= 1 << (slot % 64);
    }

    #[inline]
    fn contains(&self, slot: usize, span: u64) -> bool {
        let valid = match span.wrapping_sub(self.span) {
            0 => self.current | self.previous,
            1 => self.current,
            _ => 0,
        };
        valid & (1 << (slot % 64)) != 0
    }
}

struct Delay {
    line: Box<[f64]>,
    written: Box<[Writes]>,
    cursor: usize,
    end: usize,
}

impl Delay {
    fn new(max: usize, cursor: usize) -> Self {
        Self {
            line: vec![0.; max + 1].into_boxed_slice(),
            written: vec![Writes::default(); max / 64 + 1].into_boxed_slice(),
            cursor,
            end: max,
        }
    }

    #[inline]
    fn read<const TRACK: bool>(&self, tap: usize, span: u64) -> f64 {
        if !TRACK || self.written[tap / 64].contains(tap, span) {
            self.line[tap]
        } else {
            0.0
        }
    }

    #[inline]
    fn write<const TRACK: bool>(&mut self, input: f64, span: u64) {
        self.line[self.cursor] = noise::flush_tiny(input);
        if TRACK {
            self.written[self.cursor / 64].record(self.cursor, span);
        }
        self.cursor = reverse_index(self.cursor, self.end);
    }

    // The incoming comb tap is normally three slots behind
    // the write in the same word. Its span is already current.
    #[inline]
    fn follow(&self, head: usize, span: u64) -> f64 {
        let tap = head - 3;
        if head % 64 < 3 {
            self.read::<true>(tap, span)
        } else {
            let word = self.written[head / 64];
            if (word.current | word.previous) & (1 << (tap % 64)) != 0 {
                self.line[tap]
            } else {
                0.0
            }
        }
    }

    fn push<const TRACK: bool>(&mut self, input: f64, span: u64) -> f64 {
        self.write::<TRACK>(input, span);
        self.read::<TRACK>(self.cursor, span)
    }

    fn allpass<const TRACK: bool>(&mut self, input: f64, span: u64) -> f64 {
        const GAIN: f64 = 0.6180339887498949;
        let next = reverse_index(self.cursor, self.end);
        let delayed = self.read::<TRACK>(next, span);
        let send = input - delayed * GAIN;
        self.write::<TRACK>(send, span);
        send * GAIN + delayed
    }
}

struct Comb {
    delay: Delay,
    taps: [f64; 3],
    phase: f64,
    speed: f64,
}

impl Comb {
    fn new(nominal: usize) -> Self {
        Self {
            delay: Delay::new(room_length(nominal, MAX_SCALE), 3),
            taps: [0.; 3],
            phase: 0.,
            speed: 1. / nominal as f64,
        }
    }

    fn reset(&mut self) {
        self.delay.cursor = 3;
        self.taps = [0.; 3];
        self.phase = 0.;
        self.speed = self.speed.abs();
    }

    fn interpolate(&self) -> f64 {
        self.taps[0] * self.phase + self.taps[2] * (1. - self.phase)
    }

    fn process<const TRACK: bool>(
        &mut self,
        input: f64,
        feedback: f64,
        span: u64,
        refresh: bool,
    ) -> f64 {
        self.phase += self.speed * 0.145;
        if self.phase > 1. || self.phase < 0. {
            self.speed = -self.speed;
            self.phase += self.speed * 0.145;
        }
        // The last return still feeds this write when SmpRate changes.
        // Bound only the send, before the two nonlinear gain stages.
        let combined = self.interpolate() + self.taps[1];
        let old_head = self.delay.cursor;
        self.delay
            .write::<TRACK>((combined * feedback + input).clamp(-8., 8.), span);

        // Derive the adjacent taps from one head. Wrapping three
        // independent indices can collapse them all onto the new end.
        let c = self.delay.cursor;
        let b = reverse_index(c, self.delay.end);
        let a = reverse_index(b, self.delay.end);
        // A fixed room needs only one read. During an edit the
        // other two taps can also change at wraps and span boundaries.
        self.taps = if !TRACK {
            [self.delay.line[a], self.taps[0], self.taps[1]]
        } else if !refresh && old_head >= 3 && old_head <= self.delay.end + 1 {
            [
                self.delay.follow(old_head, span),
                self.taps[0],
                self.taps[1],
            ]
        } else {
            [a, b, c].map(|i| self.delay.read::<TRACK>(i, span))
        };
        self.interpolate() * (0.875 + 0.125 * self.taps[1].abs())
    }
}

#[derive(Default)]
struct Tone {
    bass: f64,
    treble: [[f64; 5]; 2],
    final_low: f64,
}

impl Tone {
    fn process(&mut self, sum: f64, bank: usize, bass: f64, treble: f64) -> f64 {
        let mut sample = sum / 8.0;
        self.bass = noise::flush_tiny(self.bass * (1.0 - bass) + sample * bass);
        sample -= self.bass;
        sample *= 0.875 + 0.125 * sample.abs();
        for filter in &mut self.treble[bank] {
            *filter = noise::flush_tiny(math::one_pole(*filter, sample, treble));
            sample = *filter;
        }
        self.final_low = noise::flush_tiny(math::one_pole(self.final_low, sample, treble));
        self.final_low * (1.0 - treble) + sample * treble
    }
}

/// The original scaled the sum of the previous host buffer. Measure a
/// fixed number of frames so decay is independent of the host buffer size.
/// A 256-frame host retains its original feedback curve and update timing.
#[derive(Default)]
struct Detector {
    energy: f64,
    frames: usize,
    drive: f64,
}

impl Detector {
    fn observe(&mut self, [mid, side]: [f64; 2], [left, right]: [f64; 2]) {
        // Preserve the summation order of the two allpasses and returns.
        for tap in [mid, side, left, right] {
            self.energy += tap.abs();
        }
        self.frames += 1;
        if self.frames == 256 {
            self.drive = std::mem::take(&mut self.energy) * 0.001;
            self.frames = 0;
        }
    }

    fn feedback(&self, nonlinearity: f64, liveness: f64) -> f64 {
        let base = 0.45 + self.drive * nonlinearity;
        (base + liveness).clamp(0.4, 0.5)
    }
}

struct State {
    predelay: [Delay; 2],
    diffusion: [Delay; 2],
    combs: [Comb; STAGE_DELAYS.len()],
    tone: [Tone; 2],
    feedback: [f64; 2],
    detector: Detector,
    bank: usize,
    clock: usize,
    span: u64,
    last_scale: Option<f64>,
    remaining: usize,
    monitor: WetClock,
    mix: Control,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            predelay: array::from_fn(|_| Delay::new(predelay(MAX_SCALE), 1)),
            diffusion: DIFFUSERS.map(|n| Delay::new(room_length(n, MAX_SCALE), 1)),
            combs: STAGE_DELAYS.map(Comb::new),
            tone: Default::default(),
            feedback: [0.0; 2],
            detector: Detector::default(),
            bank: 0,
            clock: 0,
            span: 2,
            last_scale: None,
            remaining: SPAN,
            monitor: Default::default(),
            mix: Default::default(),
            noise: Default::default(),
        }
    }
}

impl State {
    fn tune(&mut self, scale: f64) {
        for delay in &mut self.predelay {
            delay.end = predelay(scale);
        }
        for (delay, length) in self.diffusion.iter_mut().zip(DIFFUSERS) {
            delay.end = room_length(length, scale);
        }
        for (comb, length) in self.combs.iter_mut().zip(STAGE_DELAYS) {
            comb.delay.end = room_length(length, scale);
        }
    }

    fn diffuse<const TRACK: bool>(&mut self, input: [f64; 2]) -> [f64; 2] {
        let [l, r] = array::from_fn(|ch| {
            self.predelay[ch].push::<TRACK>(input[ch], self.span)
                + self.feedback[1 - ch].clamp(-1.0, 1.0)
        });
        let [mid, side] = &mut self.diffusion;
        let mid = mid.allpass::<TRACK>(l + r, self.span);
        let side = side.allpass::<TRACK>(l - r, self.span);
        // The original L/R delay lines are fed the cleared feedback buffers.
        // Their only contribution is the direct allpass gain.
        [
            l * 0.6180339887498949 + (mid + side) / 2.0,
            r * 0.6180339887498949 + (mid - side) / 2.0,
        ]
    }

    fn process_room<const TRACK: bool>(
        &mut self,
        precision: Precision,
        params: &[f32; 6],
        scale: f64,
        rate: f64,
        [left, right]: [&mut [f64]; 2],
    ) {
        let &[_, liveness, treble, bass, nonlinear, mix] = params;
        let nonlinearity = (f64::from(nonlinear) * 2.0 - 1.0).powf(3.0);
        let liveness = f64::from(liveness).powf(2.0) * 0.05;
        let treble = 1.0 - (1.0 - f64::from(treble)).powf(2.0);
        let treble = ((treble + treble / scale) / 2.0).min(1.1);
        let bass = ((1.0 - f64::from(bass).powf(2.0)) * 0.09 / scale + 0.001).clamp(0.001, 1.0);
        let target = f64::from(mix);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let wet = self.mix.at_rate(target, rate);
            if let Some(input) = self.monitor.input([*l, *r].map(noise::flush_tiny), rate) {
                if TRACK && self.last_scale != Some(scale) {
                    if self.last_scale.is_some() {
                        // Finish this span and a complete lap at the new size.
                        // Once stable, freeze the clock at a boundary. Every
                        // active slot belongs to the preceding span and every
                        // inactive slot is older, even if the next edit is years away.
                        self.remaining = 2 * SPAN - self.clock;
                    }
                    self.last_scale = Some(scale);
                    self.tune(scale);
                }
                let feedback = self.detector.feedback(nonlinearity, liveness);

                // At unity regeneration the combs retain even a small
                // positive DC input. Keep the dry path's noise outside.
                let input = self.diffuse::<TRACK>(input);
                let mut sum = [0.0; 2];
                let refresh = self.clock == 0;
                // A/C/E feed the left sum, B/D/F the right. Preserve the
                // addition order on each channel as the two advance together.
                for pair in self.combs.as_chunks_mut::<2>().0 {
                    for ch in 0..2 {
                        sum[ch] +=
                            pair[ch].process::<TRACK>(input[ch], feedback, self.span, refresh);
                    }
                }
                let frame = array::from_fn(|ch| {
                    let output = self.tone[ch].process(sum[ch], self.bank, bass, treble);
                    self.feedback[ch] = output * (0.5 - feedback);
                    output
                });
                self.detector.observe(
                    self.diffusion
                        .each_ref()
                        .map(|line| line.read::<TRACK>(line.cursor, self.span)),
                    self.feedback,
                );
                self.bank ^= 1;
                self.monitor.push(frame);
                if TRACK && self.remaining > 0 {
                    self.remaining -= 1;
                    self.clock += 1;
                    if self.clock == SPAN {
                        self.clock = 0;
                        self.span = self.span.wrapping_add(1);
                    }
                }
            }
            [*l, *r] = self
                .noise
                .output(math::mix(dry, self.monitor.smooth(), wet), precision);
        }
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.clock = 0;
        // All slots are logically empty. One pass at the next size
        // will have overwritten the full active part of every line.
        self.span = self.span.wrapping_add(2);
        self.remaining = SPAN;
        self.last_scale = None;
        for line in self.predelay.iter_mut().chain(&mut self.diffusion) {
            line.cursor = 1;
        }
        self.combs.iter_mut().for_each(Comb::reset);
        self.tone = Default::default();
        self.feedback = [0.0; 2];
        self.detector = Detector::default();
        self.bank = 0;
        self.monitor = Default::default();
        self.mix = Default::default();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        if left.is_empty() {
            return;
        }
        let mode = params[0];
        let scale = [
            16.0 / 44.1,
            32.0 / 44.1,
            1.0,
            48.0 / 44.1,
            64.0 / 44.1,
            2.0,
            MAX_SCALE,
        ][MODES.index(mode)];
        if self.remaining > 0 || self.last_scale != Some(scale) {
            self.process_room::<true>(precision, params, scale, sample_rate, [left, right]);
        } else {
            self.process_room::<false>(precision, params, scale, sample_rate, [left, right]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comb_taps_match_individual_sample_ages_across_wraps_and_shrinks() {
        let mut comb = Comb::new(STAGE_DELAYS[0]);
        let mut written = vec![None; comb.delay.line.len()];
        // Keep individual timestamps to check the packed span masks.
        let mut seed = 17_u32;
        for frame in 0..24 * SPAN {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let length = match seed % 9 {
                0 => 609,
                1 => 64,
                2 => 127,
                3 => 128,
                4 => comb.delay.line.len() - 1,
                _ => comb.delay.end,
            };
            comb.delay.end = length;
            let span = 2 + (frame / SPAN) as u64;
            let head = comb.delay.cursor;
            let input = f64::from(seed) / f64::from(u32::MAX) - 0.5;
            comb.process::<true>(input, 0.48, span, frame % SPAN == 0);
            written[head] = Some((span, comb.delay.line[head]));
            let mut cursor = head;
            for tap in comb.taps.into_iter().rev() {
                cursor = if cursor == 0 || cursor > length + 1 {
                    length
                } else {
                    cursor - 1
                };
                let expected = match written[cursor] {
                    Some((when, sample)) if when + 1 >= span => sample,
                    _ => 0.,
                };
                assert_eq!(tap, expected, "frame {frame}, slot {cursor}");
            }
            assert_eq!(
                comb.delay.cursor,
                if head == 0 || head > length + 1 {
                    length
                } else {
                    head - 1
                }
            );
        }
    }

    #[test]
    fn stable_and_moving_rooms_ignore_host_splits_and_empty_edits() {
        let mut whole = State::default();
        let mut split = State::default();
        for _ in 0..2 {
            for (mode, n) in [
                (1., 3 * SPAN + 15),
                (0., 7),
                (0.5, 2 * SPAN),
                (0., SPAN + 20),
                (1., 4 * SPAN),
            ] {
                let controls = [mode, 0.62, 0.9, 0.7, 0.8, 1.];
                let mut l: Vec<_> = (0..n).map(|i| ((i as f64) * 0.041).sin() * 0.25).collect();
                let mut r = l.iter().map(|x| -x).collect::<Vec<_>>();
                let (mut a, mut b) = (l.clone(), r.clone());
                whole.render(Precision::Double, 44_100., &controls, &mut l, &mut r);
                for (x, y) in a.chunks_mut(37).zip(b.chunks_mut(37)) {
                    split.render(Precision::Double, 44_100., &[0.; 6], &mut [], &mut []);
                    split.render(Precision::Double, 44_100., &controls, x, y);
                }
                assert_eq!(whole.remaining, split.remaining);
                assert_eq!(whole.clock, split.clock);
                assert!(l == a && r == b);
            }
            assert_eq!(whole.remaining, 0);
            whole.reset();
            split = State::default();
        }
    }

    #[test]
    fn a_sustaining_comb_cannot_charge_on_silence() {
        let mut room = State::default();
        let mut l = vec![0.; 8192];
        let mut r = vec![0.; 8192];
        room.render(
            Precision::Double,
            44_100.,
            &[0., 1., 1., 1., 0.5, 1.],
            &mut l,
            &mut r,
        );
        assert!(l.into_iter().chain(r).all(|x| x == 0.));
    }

    #[test]
    fn closed_treble_releases_both_filter_banks_and_the_output() {
        for cutoff in [0., 1e-8] {
            let mut tone = Tone::default();
            for bank in [0, 1] {
                assert!(tone.process(8., bank, 0.001, 1.) > 0.9);
            }
            for i in 0..8192 {
                tone.process(0., i % 2, 0.001, cutoff);
            }
            assert!(tone.final_low.abs() < 1e-8);
            assert!(
                tone.treble
                    .iter()
                    .flatten()
                    .all(|sample| sample.abs() < 1e-8)
            );
        }
    }

    #[test]
    fn decay_uses_the_last_complete_window_of_taps_and_returns() {
        let mut detector = Detector::default();
        for _ in 0..255 {
            detector.observe([0.; 2], [0.; 2]);
        }
        assert_eq!(detector.feedback(1.0, 0.0), 0.45);
        detector.observe([-1., 2.], [3., -4.]);
        assert_eq!(detector.feedback(1.0, 0.0), 0.45 + 0.01);
        for _ in 0..255 {
            detector.observe([0.; 2], [0.; 2]);
        }
        assert_eq!(detector.feedback(-1.0, 0.0), 0.45 - 0.01);
        detector.observe([0.; 2], [0.; 2]);
        assert_eq!(detector.feedback(1.0, 0.0), 0.45);
    }

    #[test]
    fn the_longest_room_fits_and_keeps_nominal_modulation_speeds() {
        let mut state = State::default();
        state.tune(MAX_SCALE);
        for delay in state.predelay.iter().chain(&state.diffusion) {
            assert_eq!(delay.end + 1, delay.line.len());
        }
        for (comb, length) in state.combs.iter().zip(STAGE_DELAYS) {
            assert_eq!(comb.delay.end + 1, comb.delay.line.len());
            assert_eq!(comb.speed, 1. / length as f64);
        }
    }

    #[test]
    fn a_short_change_preserves_the_previous_lap() {
        let mut line = Delay::new(5, 1);
        let storage = line.line.as_ptr();
        assert_eq!(line.push::<true>(1.0, 1), 0.0);
        assert_eq!(line.push::<true>(2.0, 1), 0.0);
        line.end = 2;
        assert_eq!(line.push::<true>(3.0, 1), 0.0);
        assert_eq!(line.push::<true>(4.0, 1), 1.0);
        line.end = 5;
        assert_eq!(line.push::<true>(5.0, 1), 2.0);
        assert_eq!(line.push::<true>(6.0, 1), 3.0);
        line.cursor = 1;
        assert_eq!(storage, line.line.as_ptr());
        assert_eq!(line.push::<true>(1.0, 3), 0.0);
        for _ in 0..4 {
            assert_eq!(line.push::<true>(0.0, 3), 0.0);
        }
        assert_eq!(line.push::<true>(0.0, 3), 1.0);
    }

    #[test]
    fn the_tail_stays_bounded_after_sustained_overload() {
        let controls: Vec<_> = DESCRIPTOR.params.iter().map(|p| p.default).collect();
        for single in [false, true] {
            let mut processor = (DESCRIPTOR.create)();
            for block in 0..210 {
                let input = if block < 90 { 4096.0 } else { 0.0 };
                let mut left = [input; 251];
                let mut right = [-0.75 * input; 251];
                if single {
                    processor.process_f32(44_100.0, &controls, &mut left, &mut right);
                } else {
                    processor.process(44_100.0, &controls, &mut left, &mut right);
                }
                // The old tail was still above 1e11 after 20,000 silent frames.
                let limit = if block > 170 { 1024.0 } else { 65_536.0 };
                assert!(
                    left.iter().chain(&right).all(|x| x.abs() < limit),
                    "block={block} single={single}"
                );
            }
        }
    }
}
