//! Madoggy · Mackity drive with a selectable MS1202 line input.
//! Only the nonlinear transfer runs at the higher sample rate. The input
//! and output filters match Mackity's 44.1 kHz response at native rate.
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    console::{mackity::Bandwidth, mackity_gain, mackity_saturate},
    math,
    oversampling::{Oversampler, drive_latency},
    ramp::Smoother,
    stages::{Hold, SilentFrames},
};
use metadata::{INPUT, QUALITY};

const MAX_DELAY: usize = drive_latency(3);

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

// One leg of the balanced line input, MS1202 Rev K sheet 7-1. R107 sees
// the unconnected mic input through R103 and its phantom feed, R101.
const fn parallel(a: f64, b: f64) -> f64 {
    a * b / (a + b)
}
const LEG: f64 = parallel(3920.0, 4.7 + 6810.0);
const LINE: f64 = 4700.0 + LEG;
// C115 feeds R142 and R120 in parallel with the insert. The send sees a
// 10 kΩ recorder and the 55 kΩ return through the 120 Ω series resistor.
const INSERT: f64 = parallel(
    parallel(20000.0, 100000.0),
    120.0 + parallel(10000.0, 55000.0),
);

/// Bilinear transform of an RC low-pass. Subtract it to remove DC, or a
/// fraction of it to leave the fixed-gain path around the trim capacitor.
#[derive(Default)]
struct Capacitor(f64);

impl Capacitor {
    fn low(&mut self, x: f64, coefficient: f64) -> f64 {
        let delta = coefficient * (x - self.0);
        let filtered = self.0 + delta;
        self.0 = filtered + delta;
        if self.0.abs() < 1e-37 {
            self.0 = 0.0;
        }
        filtered
    }
}

struct TrimBranch {
    coefficient: f64,
    depth: f64,
}

impl TrimBranch {
    fn new(rate: f64, gain: f64) -> Self {
        // The midband gain is k/R111 + 2k/(R112 + R114). Solve for the
        // conductance of the variable branch, with R112 bounded to 0–5 kΩ.
        const K: f64 = 3920.0 * LEG / LINE;
        const FIXED: f64 = K / 2490.0;
        let conductance = ((gain - FIXED) / (2.0 * K)).clamp(1.0 / 5022.0, 1.0 / 22.0);
        let variable = 2.0 * K * conductance;
        Self {
            coefficient: conductance / (conductance + 2.0 * rate * 470e-6),
            // Keep the requested drive even outside the physical trim range.
            depth: variable / (variable + FIXED),
        }
    }
}

struct Coupling {
    bass: f64,
    capacitor: Capacitor,
    original: math::Lowpass,
    desk: f64,
}

impl Default for Coupling {
    fn default() -> Self {
        Self {
            bass: 0.,
            capacitor: Capacitor::default(),
            original: math::Lowpass::new(0., 44100.),
            desk: 0.,
        }
    }
}
impl Coupling {
    fn tune(&mut self, rate: f64, amount: f64, resistance: f64) {
        self.original = math::Lowpass::new(amount, rate);
        self.desk = 1.0 / (1.0 + 2.0 * rate * resistance * 22e-6);
    }

    // Keep both histories current across input selection changes.
    fn split(&mut self, x: f64) -> (f64, f64) {
        if self.bass.abs() < 1e-37 {
            self.bass = 0.0;
        }
        let original = x - self.original.process(&mut self.bass, x);
        let desk = x - self.capacitor.low(x, self.desk);
        (original, desk)
    }
}

#[derive(Default)]
struct Channel {
    line: Coupling,
    trim: Capacitor,
    muted: SilentFrames,
    quiet: SilentFrames,
    drive: Oversampler,
    insert: Coupling,
}

impl Channel {
    fn input(&mut self, x: f64, branch: &TrimBranch, blend: f64, bleed: f64, hold: Hold) -> f64 {
        // Leave short trim rides and the circuit under signal alone. Once
        // the digital mute has settled in silence, drain the hidden charge
        // over 10 ms. Otherwise a later 40 dB boost amplifies the old bias.
        let age = self
            .quiet
            .advance_at(x.abs() < airwindows_dsp::noise::DENORMAL_THRESHOLD, hold);
        let desk_bleed = if self.muted.advance_at(bleed != 1. && x.abs() < 1e-12, hold) > 0 {
            self.line.bass *= bleed;
            bleed
        } else if age > 0 {
            // The line input and 470 µF trim also carry voltage when
            // Mackity is selected. Retire the hidden desk path after the
            // normal quiet hold. In 1202 mode allow two more line RCs,
            // then ease in the discharge over the following time constant.
            let dt = hold.step() / 44_100.;
            let cycles = age as f64 * dt / (LINE * 22e-6);
            let amount = 1. - blend * (1. - math::smoothstep(cycles - 2.));
            1. - amount * 100. * dt
        } else {
            1.
        };
        if desk_bleed != 1. {
            self.line.capacitor.0 *= desk_bleed;
            self.trim.0 *= desk_bleed;
        }
        // Bound the voltage admitted to the model before the slow capacitors.
        let (original, line) = self.line.split(x.clamp(-32., 32.));
        let desk = line - branch.depth * self.trim.low(line, branch.coefficient);
        original * (1.0 - blend) + desk * blend
    }

    fn output(&mut self, x: f64, controls: Output) -> f64 {
        let (original, desk) = self.insert.split(x);
        (original * (1.0 - controls.blend) + desk * controls.blend) * controls.pad
    }
}

#[derive(Clone, Copy, Default)]
struct Output {
    pad: f64,
    blend: f64,
}

struct Automation {
    trim: Smoother,
    pad: Smoother,
    blend: Smoother,
    delayed: [Output; MAX_DELAY],
    cursor: usize,
}

impl Default for Automation {
    fn default() -> Self {
        Self {
            trim: Smoother::default(),
            pad: Smoother::default(),
            blend: Smoother::default(),
            delayed: [Output::default(); MAX_DELAY],
            cursor: 0,
        }
    }
}

impl Automation {
    fn update(&mut self, rate: f64, trim: f32, pad: f32, input: f32, first: bool) {
        let controls = Output {
            pad: f64::from(pad),
            blend: INPUT.index(input) as f64,
        };
        if first {
            self.delayed.fill(controls);
        }
        let ramp = if first {
            0
        } else {
            (rate / 750.0).round() as usize
        };
        let fade = if first {
            0
        } else {
            (rate * 0.005).round() as usize
        };
        self.trim.set(f64::from(trim), ramp);
        self.pad.set(controls.pad, ramp);
        self.blend.set(controls.blend, fade);
    }

    fn advance(&mut self, delay: usize) -> (f64, f64, Output) {
        let gain = mackity_gain(self.trim.advance());
        let blend = self.blend.advance();
        let output = Output {
            pad: self.pad.advance(),
            blend,
        };
        if delay == 0 {
            return (gain, blend, output);
        }
        // Align the output blend and pad with the input frame that
        // entered the oversampler, including during a mode crossfade.
        let delayed = std::mem::replace(&mut self.delayed[self.cursor], output);
        self.cursor = (self.cursor + 1) % delay;
        (gain, blend, delayed)
    }
}

#[derive(Default)]
struct State {
    automation: Automation,
    channels: [Channel; 2],
    pre: Bandwidth,
    post: Bandwidth,
    rate: f64,
    stages: usize,
}

impl State {
    fn prepare(&mut self, rate: f64, [trim, pad, quality, input]: [f32; 4]) {
        let stages = QUALITY.index(quality);
        let changed = self.rate != rate || self.stages != stages;
        if changed {
            self.reset();
            self.rate = rate;
            self.stages = stages;
            [self.pre, self.post] = Bandwidth::pair(rate);
            for channel in &mut self.channels {
                channel.line.tune(rate, 0.001860867, LINE);
                channel.insert.tune(rate, 0.000287496, INSERT);
            }
        }
        self.automation.update(rate, trim, pad, input, changed);
    }

    fn process(&mut self, input: [f64; 2], delay: usize, hold: Hold) -> [f64; 2] {
        let (gain, blend, output) = self.automation.advance(delay);
        let branch = TrimBranch::new(self.rate, gain);
        let bleed = if gain == 0. {
            1. - 100. / self.rate
        } else {
            1.
        };
        let driven = self.pre.filter(std::array::from_fn(|i| {
            self.channels[i].input(input[i], &branch, blend, bleed, hold) * gain
        }));
        let shaped = std::array::from_fn(|i| {
            self.channels[i]
                .drive
                .process(self.stages, driven[i], |_, x| mackity_saturate(x))
        });
        let shaped = self.post.filter(shaped);
        std::array::from_fn(|i| self.channels[i].output(shaped[i], output))
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.prepare(rate, *params);
        let delay = drive_latency(self.stages);
        let hold = Hold::new(rate, 44_100.);
        for (l, r) in left.iter_mut().zip(right) {
            [*l, *r] = self.process([*l, *r], delay, hold);
        }
    }
}

#[test]
fn a_loud_burst_does_not_suppress_the_next_phrase() {
    airwindows_validation::checks::recovery::assert_return(&DESCRIPTOR, f64::from(f32::MAX), None);
}

#[cfg(test)]
mod tests {
    use super::DESCRIPTOR;
    use std::f64::consts::TAU;

    const RATE: f64 = 48_000.0;

    #[test]
    fn reopening_a_quiet_trim_does_not_amplify_the_previous_phrase() {
        for stage in 0..4 {
            for circuit in [0., 1.] {
                let mut effect = (DESCRIPTOR.create)();
                let mut params = [1., 1., stage as f32 / 3., circuit];
                let mut l =
                    std::array::from_fn::<_, 1024, _>(|i| (TAU * i as f64 / 128.).sin() * 0.25);
                let mut r = l.map(|x| -x);
                effect.process(RATE, &params, &mut l, &mut r);
                params[0] = 0.;
                for _ in 0..72 {
                    effect.process(RATE, &params, &mut [0.; 1024], &mut [0.; 1024]);
                }
                params[0] = 1.;
                l.fill(0.);
                r.fill(0.);
                effect.process(RATE, &params, &mut l, &mut r);
                let peak = l.into_iter().chain(r).map(f64::abs).fold(0., f64::max);
                assert!(peak < 1e-5, "{stage}, circuit {circuit}, peak {peak}");
            }
        }
    }

    #[test]
    fn a_late_boost_cannot_recover_charge_from_a_silent_input() {
        for rate in [44_100., 192_000.] {
            for circuit in [0., 1.] {
                let mut effect = (DESCRIPTOR.create)();
                let mut p = [0.1, 1., 2. / 3., circuit];
                let n = (0.025 * rate) as usize;
                let mut l: Vec<_> = (0..n)
                    .map(|i| 0.25 * (TAU * i as f64 * 97. / rate).sin())
                    .collect();
                let mut r = l.clone();
                effect.process(rate, &p, &mut l, &mut r);
                // Leave the trim open and keep the right input live.
                let live: [f64; 256] =
                    std::array::from_fn(|i| if i % 32 < 16 { 0.01 } else { -0.01 });
                for _ in 0..(rate * 2.) as usize / 256 {
                    let mut other = live;
                    effect.process(rate, &p, &mut [0.; 256], &mut other);
                }
                p[0] = 1.;
                p[3] = 1.;
                for _ in 0..n.div_ceil(256) {
                    let mut quiet = [0.; 256];
                    let mut other = live;
                    effect.process(rate, &p, &mut quiet, &mut other);
                    assert!(quiet.iter().all(|v| v.abs() < 1e-7), "{rate}, {circuit}");
                    assert!(other.iter().any(|v| v.abs() > 0.001));
                }
            }
        }
    }

    #[test]
    fn defaults_to_1202_at_four_times_with_unity_gain() {
        let descriptor = DESCRIPTOR;
        let defaults: Vec<_> = descriptor.params.iter().map(|p| p.default).collect();
        assert_eq!(defaults, [0.1, 1.0, 2.0 / 3.0, 1.0]);
        assert_eq!(descriptor.display(2, f64::from(defaults[2])), "4×");
        assert_eq!(descriptor.display(3, f64::from(defaults[3])), "1202");
        assert_eq!(descriptor.configured_latency(RATE, |i| defaults[i]), 80);
        assert_eq!(descriptor.parse_display(0, "0 dB"), Some(0.1));
        assert_eq!(descriptor.parse_display(0, "40 dB"), Some(1.0));
        assert_eq!(descriptor.parse_display(0, "40.1 dB"), None);
        assert_eq!(descriptor.parse_display(0, "-inf"), Some(0.0));
        assert_eq!(descriptor.display(0, 0.25), "15.9176");
    }

    #[test]
    fn changing_quality_resets_both_channels_and_reports_the_impulse_delay() {
        let mut effect = (DESCRIPTOR.create)();
        for (stage, delay) in [0, 64, 80, 84].into_iter().enumerate() {
            let params = [0.1, 1.0, stage as f32 / 3.0, 1.0];
            let mut left = [0.0; 256];
            let mut right = [0.0; 256];
            left[0] = 0.1;
            effect.process(RATE, &params, &mut left, &mut right);
            assert_eq!(
                DESCRIPTOR.configured_latency(RATE, |i| params[i]) as usize,
                delay
            );
            let peak = left.iter().map(|x| x.abs()).fold(0.0, f64::max);
            assert!(peak > 0.01 && left[delay..=delay + 3].iter().any(|x| x.abs() == peak));
            assert_eq!(right, [0.0; 256]);
            // Leave both signal paths in motion for the next setup change.
            left.fill(0.25);
            right.fill(-0.25);
            effect.process(RATE, &params, &mut left, &mut right);
        }
    }

    #[test]
    fn pad_ramps_across_blocks_aligned_with_the_delayed_signal() {
        let mut effect = (DESCRIPTOR.create)();
        let mut steady = (DESCRIPTOR.create)();
        let mut left = [0.2; 256];
        let mut right = [0.0; 256];
        let mut reference = left;
        let mut params = [0.1, 1.0, 2.0 / 3.0, 1.0];
        steady.process(RATE, &params, &mut reference, &mut right);
        effect.process(RATE, &params, &mut left[..64], &mut right[..64]);
        params[1] = 0.0;
        for (l, r) in left[64..].chunks_mut(7).zip(right[64..].chunks_mut(7)) {
            effect.process(RATE, &params, l, r);
        }
        for (i, (&out, full)) in left.iter().zip(reference).enumerate() {
            let steps = (i + 1).saturating_sub(64 + 80).min(64);
            assert!((out - full * (1.0 - steps as f64 / 64.0)).abs() < 1e-12);
        }
    }

    fn tone(hz: f64, amplitude: f64) -> Vec<f64> {
        (0..48_000)
            .map(|n| amplitude * (TAU * hz * f64::from(n) / RATE).sin())
            .collect()
    }

    // Project the final 100 ms onto whole cycles after the capacitors settle.
    fn magnitude(signal: &[f64], hz: f64) -> f64 {
        let mut real = 0.0;
        let mut imag = 0.0;
        for (i, x) in signal[signal.len() - 4_800..].iter().enumerate() {
            let (s, c) = (TAU * hz * i as f64 / RATE).sin_cos();
            real += x * c;
            imag += x * s;
        }
        real.hypot(imag)
    }

    #[test]
    fn bass_tracks_the_1202_trim_capacitor_only_in_desk_mode() {
        // Low-level response at 20 Hz relative to 1 kHz in the AU reference.
        for (mode, trim, db) in [
            (0.0, 0.1, -1.584),
            (0.0, 1.0, -1.584),
            (1.0, 0.1, -0.025),
            (1.0, 1.0, -1.438),
        ] {
            let mut low = tone(20.0, 0.0001);
            let mut mid = tone(1_000.0, 0.0001);
            let params = [trim, 1.0, 2.0 / 3.0, mode];
            (DESCRIPTOR.create)().process(RATE, &params, &mut low, &mut mid);
            let ratio = magnitude(&low, 20.0) / magnitude(&mid, 1_000.0);
            let measured = 20.0 * ratio.log10();
            assert!((measured - db).abs() < 0.01, "{mode} at {trim}: {measured}");
        }
    }

    #[test]
    fn both_input_circuits_hold_the_driven_high_band_at_each_quality() {
        const HZ: f64 = 19_650.;
        for stage in 0..4 {
            for input in [0., 1.] {
                let measure = |rate: f64| {
                    // The final 20 ms spans 393 cycles at every rate.
                    let len = rate as usize / 50;
                    let phase = TAU * HZ / rate;
                    let mut l: Vec<_> = (0..3 * len)
                        .map(|i| 0.5 * (phase * i as f64).sin())
                        .collect();
                    let mut r = l.clone();
                    let params = [0.27, 1., stage as f32 / 3., input];
                    (DESCRIPTOR.create)().process(rate, &params, &mut l, &mut r);
                    let (mut real, mut imag) = (0., 0.);
                    for (i, sample) in l[2 * len..].iter().enumerate() {
                        let (s, c) = (phase * i as f64).sin_cos();
                        real += sample * c;
                        imag += sample * s;
                    }
                    real.hypot(imag) / len as f64
                };
                let reference = measure(44100.);
                for rate in [48000., 88200., 96000., 176400., 192000.] {
                    let db = 20. * (measure(rate) / reference).log10();
                    assert!(
                        db.abs() < 0.12,
                        "stage {stage} input {input} rate {rate} {db}"
                    );
                }
            }
        }
    }

    #[test]
    fn oversampling_rejects_the_folded_fifth_and_seventh_harmonics() {
        // Measured with the native pre/post pair. A changed drive phase
        // changes alias levels even at the same fundamental gain.
        for (quality, expected) in [(0.0, [-32.52, -35.23]), (2.0 / 3.0, [-89.28, -84.64])] {
            let mut signal = tone(7_000.0, 0.25);
            let mut silent = vec![0.0; signal.len()];
            (DESCRIPTOR.create)().process(
                RATE,
                &[0.25, 1.0, quality, 0.0],
                &mut signal,
                &mut silent,
            );
            let carrier = magnitude(&signal, 7_000.0);
            for (hz, db) in [13_000.0, 1_000.0].into_iter().zip(expected) {
                let measured = 20.0 * (magnitude(&signal, hz) / carrier).log10();
                assert!(
                    (measured - db).abs() < 0.25,
                    "{quality} at {hz}: {measured}"
                );
            }
        }
    }
}
