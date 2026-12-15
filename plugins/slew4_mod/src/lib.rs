//! Keep the dry path at host rate. Only the difference produced by Slew4
//! passes through the anti-aliasing and ultrasonic filters.
#![forbid(unsafe_code)]

use airwindows_dsp::oversampling::{Oversampler, slew_latency};
use airwindows_dsp::slew::{self, Curvature, MAX_DEPTH};
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision};
use std::f64::consts::PI;

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Slew4Mod", "rsS4md", &[Parameter::new("Compres", 0.5)])
        .variant_of("Slew4")
        .with_rate_dependent_latency(latency, 91);

const LOOKAHEAD: usize = 2;
// At 192 kHz the 10 kHz transition needs a 107-tap linear-phase filter.
const MAX_RADIUS: usize = 53;
const MAX_TAPS: usize = 2 * MAX_RADIUS + 1;
const MAX_DELAY: usize = LOOKAHEAD + slew_latency(2) + MAX_RADIUS;

struct Bandwidth {
    stages: usize,
    radius: usize,
    cutoff: f64,
}

impl Bandwidth {
    fn new(rate: f64) -> Self {
        let pass = 18_000.0_f64.min(rate * 0.397);
        let stop = 28_000.0_f64.min(rate * 0.494);
        Self {
            stages: if rate < 88_200.0 { 2 } else { 1 },
            radius: (2.75 * rate / (stop - pass)).ceil().min(MAX_RADIUS as f64) as usize,
            cutoff: (pass + stop) / (2.0 * rate),
        }
    }

    fn delay(&self) -> usize {
        LOOKAHEAD + slew_latency(self.stages) + self.radius
    }

    // A Blackman-windowed sinc. Generate only the center and one wing,
    // then normalize both sides of the symmetric impulse response together.
    fn lowpass(&self) -> [f64; MAX_RADIUS + 1] {
        let mut taps = [0.0; MAX_RADIUS + 1];
        taps[0] = 2.0 * self.cutoff;
        let mut gain = taps[0];
        for (i, tap) in taps[..=self.radius].iter_mut().enumerate().skip(1) {
            let angle = PI * i as f64;
            let phase = angle / self.radius as f64;
            let window = 0.42 + 0.50 * phase.cos() + 0.08 * (2.0 * phase).cos();
            *tap = window * (2.0 * self.cutoff * angle).sin() / angle;
            gain += 2.0 * *tap;
        }
        taps.map(|tap| tap / gain)
    }
}

fn latency(rate: f64) -> u32 {
    Bandwidth::new(rate).delay() as u32
}

struct Tuning {
    rate: f64,
    stages: usize,
    delay: usize,
    radius: usize,
    taps: [f64; MAX_RADIUS + 1],
}

impl Tuning {
    fn new(rate: f64) -> Self {
        let band = Bandwidth::new(rate);
        Self {
            rate,
            stages: band.stages,
            delay: band.delay(),
            radius: band.radius,
            taps: band.lowpass(),
        }
    }
}

const WINDOW_STORAGE: usize = MAX_DEPTH * (MAX_DEPTH + 1);

struct Phase {
    detector: Curvature,
    history: [f64; WINDOW_STORAGE],
}

impl Default for Phase {
    fn default() -> Self {
        Self {
            detector: Curvature::default(),
            history: [0.0; WINDOW_STORAGE],
        }
    }
}

impl Phase {
    // Each 2, 4, ... 18 sample window always receives the preceding window's
    // output. A sudden jump in depth can immediately use any stage.
    fn residual(&mut self, input: f64, scale: f64, cursors: &[usize; MAX_DEPTH]) -> f64 {
        let (dry, depth) = self.detector.push(input, scale);
        let mut levels = [dry; MAX_DEPTH + 1];
        let mut history = self.history.as_mut_slice();
        for (stage, &cursor) in cursors.iter().enumerate() {
            let width = 2 * (stage + 1);
            let (window, tail) = history.split_at_mut(width);
            history = tail;
            window[cursor] = levels[stage];
            levels[stage + 1] = window.iter().sum::<f64>() / width as f64;
        }
        let lower = (depth as usize).min(MAX_DEPTH - 1);
        let mix = depth - lower as f64;
        levels[lower] * (1.0 - mix) + levels[lower + 1] * mix - dry
    }
}

struct Channel {
    up_down: Oversampler,
    phases: [Phase; 4],
    dry: [f64; MAX_DELAY],
    // Duplicate the ring to keep each FIR window contiguous across a wrap.
    residual: [f64; 2 * MAX_TAPS],
}

impl Default for Channel {
    fn default() -> Self {
        Self {
            up_down: Oversampler::slew(),
            phases: Default::default(),
            dry: [0.0; MAX_DELAY],
            residual: [0.0; 2 * MAX_TAPS],
        }
    }
}

impl Channel {
    fn filtered_change(&mut self, change: f64, cursor: usize, tuning: &Tuning) -> f64 {
        self.residual[cursor] = change;
        self.residual[cursor + MAX_TAPS] = change;
        let history = &self.residual[cursor..=cursor + 2 * tuning.radius];
        let mut filtered = history[tuning.radius] * tuning.taps[0];
        for distance in 1..=tuning.radius {
            let pair = history[tuning.radius - distance] + history[tuning.radius + distance];
            filtered += pair * tuning.taps[distance];
        }
        filtered
    }

    fn process(&mut self, input: f64, scale: f64, tuning: &Tuning, position: &Position) -> f64 {
        let dry = std::mem::replace(&mut self.dry[position.dry], input);
        let change = self.up_down.process(tuning.stages, input, |index, x| {
            self.phases[index].residual(x, scale, &position.windows)
        });
        dry + self.filtered_change(change, position.residual, tuning)
    }
}

// Every oversampling phase advances once per host frame. Share the indices
// across channels and phases but keep their signal histories independent.
#[derive(Default)]
struct Position {
    windows: [usize; MAX_DEPTH],
    dry: usize,
    residual: usize,
}

impl Position {
    fn advance(&mut self, delay: usize) {
        for (stage, cursor) in self.windows.iter_mut().enumerate() {
            *cursor += 1;
            if *cursor == 2 * (stage + 1) {
                *cursor = 0;
            }
        }
        self.dry += 1;
        if self.dry == delay {
            self.dry = 0;
        }
        self.residual = self.residual.checked_sub(1).unwrap_or(MAX_TAPS - 1);
    }
}

#[derive(Default)]
struct State {
    tuning: Option<Tuning>,
    position: Position,
    channels: [Channel; 2],
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        if self
            .tuning
            .as_ref()
            .is_some_and(|tuning| tuning.rate != rate)
        {
            self.reset();
        }
        let tuning = self.tuning.get_or_insert_with(|| Tuning::new(rate));
        let scale = slew::depth_scale(params[0], rate);
        for (l, r) in left.iter_mut().zip(right) {
            *l = self.channels[0].process(*l, scale, tuning, &self.position);
            *r = self.channels[1].process(*r, scale, tuning, &self.position);
            self.position.advance(tuning.delay);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_compres_keeps_the_dry_path_aligned_across_blocks_and_rate_changes() {
        let mut effect = (DESCRIPTOR.create)();
        for (rate, delay) in [
            (44_100.0, 91),
            (48_000.0, 86),
            (64_000.0, 80),
            (88_199.0, 87),
            (88_200.0, 76),
            (96_000.0, 78),
            (192_000.0, 104),
        ] {
            assert_eq!(DESCRIPTOR.latency_at(rate), delay as u32);
            let input: [f64; 303] = std::array::from_fn(|i| if i % 2 == 0 { 0.75 } else { -0.5 });
            let mut left = input;
            let mut right = [0.0; 303];
            for (l, r) in left.chunks_mut(19).zip(right.chunks_mut(19)) {
                effect.process_f32(rate, &[0.0], l, r);
            }
            assert!(left[..delay].iter().all(|&x| x == 0.0));
            assert_eq!(left[delay..], input[..input.len() - delay]);
            assert_eq!(right, [0.0; 303]);
        }
    }

    #[test]
    fn changing_depth_does_not_contaminate_the_next_stage() {
        let mut phases = [Phase::default(), Phase::default()];
        let mut position = Position::default();
        for i in 0..300 {
            let input = (f64::from(i) * 0.47).sin();
            let idle = phases[0].residual(input, 0.0, &position.windows);
            phases[1].residual(input, 10.0, &position.windows);
            assert_eq!(idle, 0.0);
            position.advance(91);
        }
        let [a, b] = phases
            .each_mut()
            .map(|phase| phase.residual(-1.0, 10.0, &position.windows));
        assert_eq!(a, b);
        assert_ne!(a, 0.0);
    }

    fn peak_db(samples: &[f64], frequency: f64) -> f64 {
        let step = 2.0 * PI * frequency / samples.len() as f64;
        let mut re = 0.0;
        let mut im = 0.0;
        for (i, &sample) in samples.iter().enumerate() {
            let (sine, cosine) = (step * i as f64).sin_cos();
            re += sample * cosine;
            im += sample * sine;
        }
        (2.0 * re.hypot(im) / samples.len() as f64).log10() * 20.0
    }

    #[test]
    fn rejects_foldback_and_ultrasonics_without_weakening_the_detector() {
        // Measure a full second after warm-up so the sine, alias and third
        // harmonic land on exact bins.
        for (rate, peak, artifact, fundamental_db) in [
            (44_100, 0.02, 8_061.0, -41.96),
            (96_000, 0.06, 36_039.0, -32.84),
        ] {
            let step = 2.0 * PI * 12_013.0 / f64::from(rate);
            let mut left: Vec<_> = (0..rate + 1024)
                .map(|i| peak * ((f64::from(i) * step).sin() + 1e-6))
                .collect();
            let mut right = vec![0.0; left.len()];
            let mut effect = (DESCRIPTOR.create)();
            effect.process_f32(f64::from(rate), &[0.87], &mut left, &mut right);
            let steady = &left[1024..];
            assert!((peak_db(steady, 12_013.0) - fundamental_db).abs() < 0.05);
            assert!(peak_db(steady, artifact) < -130.0);
            assert!(right.iter().all(|&x| x == 0.0));
        }
    }
}
