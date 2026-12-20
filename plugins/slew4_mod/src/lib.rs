//! Keep the dry path at host rate. Only the difference produced by Slew4
//! passes through the anti-aliasing and ultrasonic filters.
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    oversampling::{Oversampler, slew_latency},
    slew::{self, Curvature, MAX_DEPTH},
};
use metadata::{Bandwidth, MAX_RADIUS};
use std::f64::consts::PI;

// A change of window depth can affect the delayed signal even when
// the new input is silent. Retrace isolated edits on a four ms ramp.
type Smoothed =
    airwindows_dsp::ramp::Continuous<State, 1, 1, airwindows_dsp::ramp::Reversible<1, 2000>>;
airwindows_dsp::plugin!(stereo, Smoothed, metadata::METADATA);

const MAX_TAPS: usize = 2 * MAX_RADIUS + 1;
// The largest supported host rate needs nine lookahead frames.
const MAX_DELAY: usize = 9 + slew_latency(2) + MAX_RADIUS;

impl Bandwidth {
    // A Blackman-windowed sinc. Generate only the center and one wing,
    // then normalize both sides of the symmetric impulse response together.
    fn lowpass(&self, cutoff: f64) -> [f64; MAX_RADIUS + 1] {
        let mut taps = [0.0; MAX_RADIUS + 1];
        taps[0] = 2.0 * cutoff;
        let mut gain = taps[0];
        for (i, tap) in taps[..=self.radius].iter_mut().enumerate().skip(1) {
            let angle = PI * i as f64;
            let phase = angle / self.radius as f64;
            let window = 0.42 + 0.50 * phase.cos() + 0.08 * (2.0 * phase).cos();
            *tap = window * (2.0 * cutoff * angle).sin() / angle;
            gain += 2.0 * *tap;
        }
        for tap in &mut taps {
            *tap /= gain;
        }
        taps
    }
}

struct Tuning {
    timing: slew::Timing,
    stages: usize,
    delay: usize,
    radius: usize,
    taps: [f64; MAX_RADIUS + 1],
}

impl Default for Tuning {
    fn default() -> Self {
        Self {
            timing: Default::default(),
            stages: 0,
            delay: 0,
            radius: 0,
            taps: [0.; MAX_RADIUS + 1],
        }
    }
}

impl Tuning {
    fn prepare(&mut self, rate: f64) {
        let (band, cutoff) = Bandwidth::design(rate);
        self.timing.prepare(rate);
        self.stages = band.stages;
        self.delay = band.delay();
        self.radius = band.radius;
        self.taps = band.lowpass(cutoff);
    }
}

#[derive(Default)]
struct Phase {
    detector: Curvature,
    windows: slew::Windows,
}

impl Phase {
    // Unlike Slew4, every window receives the preceding window's output.
    fn residual(&mut self, input: f64, scale: f64, timing: &slew::Timing) -> f64 {
        let (dry, depth) = self.detector.push(input, scale, timing);
        let mut levels = [dry; MAX_DEPTH + 1];
        for stage in 0..MAX_DEPTH {
            let width = 2 * (stage + 1);
            levels[stage + 1] = self.windows.sum(stage, levels[stage], timing) / width as f64;
        }
        let lower = (depth as usize).min(MAX_DEPTH - 1);
        let mix = depth - lower as f64;
        levels[lower] * (1.0 - mix) + levels[lower + 1] * mix - dry
    }
}

struct Channel {
    up_down: Oversampler,
    phases: [Box<Phase>; 4],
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
    fn reset(&mut self) {
        self.up_down.reset();
        // Reuse the four long window banks on reset and a live rate change.
        for phase in &mut self.phases {
            phase.detector = Default::default();
            phase.windows.reset();
        }
        self.dry.fill(0.);
        self.residual.fill(0.);
    }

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
            self.phases[index].residual(x, scale, &tuning.timing)
        });
        dry + self.filtered_change(change, position.residual, tuning)
    }
}

#[derive(Default)]
struct Position {
    dry: usize,
    residual: usize,
}

impl Position {
    fn advance(&mut self, delay: usize) {
        self.dry += 1;
        if self.dry == delay {
            self.dry = 0;
        }
        self.residual = self.residual.checked_sub(1).unwrap_or(MAX_TAPS - 1);
    }
}

#[derive(Default)]
struct State {
    tuning: Tuning,
    position: Position,
    channels: [Channel; 2],
}

impl Kernel<1> for State {
    fn reset(&mut self) {
        self.position = Position::default();
        self.channels.iter_mut().for_each(Channel::reset);
    }

    fn render(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        if self.tuning.timing.rate != rate {
            if self.tuning.timing.rate != 0. {
                self.reset();
            }
            self.tuning.prepare(rate);
        }
        let tuning = &self.tuning;
        let scale = slew::depth_scale(params[0]);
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
            (48_000.0, 94),
            (64_000.0, 105),
            (88_199.0, 121),
            (88_200.0, 110),
            (96_000.0, 116),
            (192_000.0, 182),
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
        let mut phases = [Box::<Phase>::default(), Box::<Phase>::default()];
        let timing = slew::Timing::new(44_100.);
        for i in 0..300 {
            let input = (f64::from(i) * 0.47).sin();
            let idle = phases[0].residual(input, 0.0, &timing);
            phases[1].residual(input, 10.0, &timing);
            assert_eq!(idle, 0.0);
        }
        let [a, b] = phases
            .each_mut()
            .map(|phase| phase.residual(-1.0, 10.0, &timing));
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
            // At .06 the restored 44.1 kHz window widths give deep
            // cancellation of this tone, including at high host rates.
            (44_100, 0.06, 8061., -78.21),
            // The 48 kHz third folds just 52 Hz below this tone.
            // The calibrated second difference brings both 96 kHz
            // levels closer to the corresponding 44.1 kHz notches.
            (48_000, 0.02, 11_961., -41.81),
            (48_000, 0.06, 11_961., -75.01),
            (96_000, 0.02, 36_039., -41.74),
            (96_000, 0.06, 36_039., -76.61),
        ] {
            let step = 2.0 * PI * 12_013.0 / f64::from(rate);
            let mut left: Vec<_> = (0..rate + 1024)
                .map(|i| peak * ((f64::from(i) * step).sin() + 1e-6))
                .collect();
            let mut right = vec![0.0; left.len()];
            let mut effect = (DESCRIPTOR.create)();
            effect.process_f32(f64::from(rate), &[0.87], &mut left, &mut right);
            let steady = &left[1024..];
            let actual = peak_db(steady, 12_013.);
            assert!(
                (actual - fundamental_db).abs() < 0.05,
                "{rate} Hz fundamental {actual}, artifact {}",
                peak_db(steady, artifact)
            );
            assert!(peak_db(steady, artifact) < -130.0);
            assert!(right.iter().all(|&x| x == 0.0));
        }
    }
}
