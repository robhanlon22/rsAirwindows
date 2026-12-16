//! NonlinearSpace · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, noise,
    reverb::{STAGE_DELAYS, reverse_index},
};
use metadata::MODES;
use std::array;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

// Only SmpRate changes the delay lengths. Reserve enough for its
// largest setting, regardless of the host's processing rate.
const MAX_SCALE: f64 = 96.0 / 44.1;
const DIFFUSERS: [usize; 2] = [2346, 1332];

fn predelay(scale: f64) -> usize {
    (STAGE_DELAYS[0] as f64 * (0.222 * scale)) as usize
}

fn room_length(nominal: usize, scale: f64) -> usize {
    (nominal as f64 * (0.203 * scale)) as usize
}

/// Backward mono delay. Like the allpass cascade, it wraps from zero to
/// the active end. Retuning keeps all history for later length changes.
struct Delay {
    line: Box<[f64]>,
    cursor: usize,
    end: usize,
}

impl Delay {
    fn new(max: usize) -> Self {
        Self {
            line: vec![0.0; max + 1].into_boxed_slice(),
            cursor: 1,
            end: max,
        }
    }

    fn reset(&mut self) {
        self.line.fill(0.0);
        self.cursor = 1;
    }

    fn push(&mut self, input: f64) -> f64 {
        self.line[self.cursor] = input;
        self.cursor = reverse_index(self.cursor, self.end);
        self.tap()
    }

    fn tap(&self) -> f64 {
        self.line[self.cursor]
    }

    fn allpass(&mut self, input: f64) -> f64 {
        const GAIN: f64 = 0.6180339887498949;
        let send = input - self.line[reverse_index(self.cursor, self.end)] * GAIN;
        let delayed = self.push(send);
        send * GAIN + delayed
    }
}

struct Comb {
    line: Box<[f64]>,
    taps: [usize; 3],
    end: usize,
    phase: f64,
    speed: f64,
}

impl Comb {
    fn new(nominal: usize) -> Self {
        let max = room_length(nominal, MAX_SCALE);
        Self {
            line: vec![0.0; max + 1].into_boxed_slice(),
            taps: [1, 2, 3],
            end: max,
            phase: 0.0,
            // Modulation follows the original unscaled line length.
            speed: 1.0 / nominal as f64,
        }
    }

    fn reset(&mut self) {
        self.line.fill(0.0);
        self.taps = [1, 2, 3];
        self.phase = 0.0;
        self.speed = self.speed.abs();
    }

    fn interpolate(&self) -> f64 {
        self.line[self.taps[0]] * self.phase + self.line[self.taps[2]] * (1.0 - self.phase)
    }

    fn process(&mut self, input: f64, feedback: f64) -> f64 {
        self.phase += self.speed * 0.145;
        if self.phase > 1.0 || self.phase < 0.0 {
            self.speed = -self.speed;
            self.phase += self.speed * 0.145;
        }
        let combined = self.interpolate() + self.line[self.taps[1]];
        // At unity regeneration the two taps can restore the whole
        // previous value. Bound the stored send before the two nonlinear
        // gain stages can turn a sustained overload into a much louder tail.
        self.line[self.taps[2]] = (combined * feedback + input).clamp(-8.0, 8.0);
        self.taps = self.taps.map(|tap| reverse_index(tap, self.end));
        self.interpolate() * (0.875 + 0.125 * self.line[self.taps[1]].abs())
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
        self.bass = self.bass * (1.0 - bass) + sample * bass;
        sample -= self.bass;
        sample *= 0.875 + 0.125 * sample.abs();
        for filter in &mut self.treble[bank] {
            *filter = *filter * (1.0 - treble) + sample * treble;
            sample = *filter;
        }
        self.final_low = self.final_low * (1.0 - treble) + sample * treble;
        self.final_low * (1.0 - treble) + sample * treble
    }
}

/// The original scaled the sum of the previous host buffer. Measure a
/// fixed number of frames so the same note always drives the same decay.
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
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            predelay: array::from_fn(|_| Delay::new(predelay(MAX_SCALE))),
            diffusion: DIFFUSERS.map(|n| Delay::new(room_length(n, MAX_SCALE))),
            combs: STAGE_DELAYS.map(Comb::new),
            tone: Default::default(),
            feedback: [0.0; 2],
            detector: Detector::default(),
            bank: 0,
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
            comb.end = room_length(length, scale);
        }
    }

    fn diffuse(&mut self, input: [f64; 2]) -> [f64; 2] {
        let [l, r] = array::from_fn(|ch| {
            self.predelay[ch].push(input[ch]) + self.feedback[1 - ch].clamp(-1.0, 1.0)
        });
        let [mid, side] = &mut self.diffusion;
        let mid = mid.allpass(l + r);
        let side = side.allpass(l - r);
        // The original L/R delay lines are fed the cleared feedback buffers.
        // Their only contribution is the direct allpass gain.
        [
            l * 0.6180339887498949 + (mid + side) / 2.0,
            r * 0.6180339887498949 + (mid - side) / 2.0,
        ]
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.predelay.iter_mut().for_each(Delay::reset);
        self.diffusion.iter_mut().for_each(Delay::reset);
        self.combs.iter_mut().for_each(Comb::reset);
        self.tone = Default::default();
        self.feedback = [0.0; 2];
        self.detector = Detector::default();
        self.bank = 0;
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[mode, liveness, treble, bass, nonlinear, mix] = params;
        let scale = [
            16.0 / 44.1,
            32.0 / 44.1,
            1.0,
            48.0 / 44.1,
            64.0 / 44.1,
            2.0,
            MAX_SCALE,
        ][MODES.index(mode)];
        self.tune(scale);
        let nonlinearity = (f64::from(nonlinear) * 2.0 - 1.0).powf(3.0);
        let liveness = f64::from(liveness).powf(2.0) * 0.05;
        let treble = 1.0 - (1.0 - f64::from(treble)).powf(2.0);
        let treble = ((treble + treble / scale) / 2.0).min(1.1);
        let bass = ((1.0 - f64::from(bass).powf(2.0)) * 0.09 / scale + 0.001).clamp(0.001, 1.0);
        let wet = f64::from(mix);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let feedback = self.detector.feedback(nonlinearity, liveness);
            let input = self.diffuse(dry);
            let frame = array::from_fn(|ch| {
                let mut sum = 0.0;
                for comb in self.combs[ch..].iter_mut().step_by(2) {
                    sum += comb.process(input[ch], feedback);
                }
                let output = self.tone[ch].process(sum, self.bank, bass, treble);
                self.feedback[ch] = output * (0.5 - feedback);
                output * wet + dry[ch] * (1.0 - wet)
            });
            self.detector
                .observe(self.diffusion.each_ref().map(Delay::tap), self.feedback);
            self.bank ^= 1;
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{DESCRIPTOR, Delay, Detector, MAX_SCALE, STAGE_DELAYS, State};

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
            assert_eq!(comb.end + 1, comb.line.len());
            assert_eq!(comb.speed, 1. / length as f64);
        }
    }

    #[test]
    fn retuning_a_reverse_delay_preserves_the_inactive_history() {
        let mut line = Delay::new(5);
        let storage = line.line.as_ptr();
        assert_eq!(line.push(1.0), 0.0);
        assert_eq!(line.push(2.0), 0.0);
        line.end = 2;
        assert_eq!(line.push(3.0), 0.0);
        assert_eq!(line.push(4.0), 1.0);
        line.end = 5;
        assert_eq!(line.push(5.0), 2.0);
        assert_eq!(line.push(6.0), 3.0);
        line.reset();
        assert_eq!(storage, line.line.as_ptr());
        assert_eq!(line.push(1.0), 0.0);
        for _ in 0..4 {
            assert_eq!(line.push(0.0), 0.0);
        }
        assert_eq!(line.push(0.0), 1.0);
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
