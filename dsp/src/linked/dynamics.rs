//! Dynamics2 tracks two envelope rates. Dynamics3 and Dynamics4 share a
//! stepped control signal but use different peak detectors and output shaping.
use super::{Dynamics, peak};
use crate::{
    clip,
    console::compressor::{self, Detector, Response},
    math,
};

/// Point's center is an immediate, transparent detector reset. Ease
/// the two ramps toward that exact setting inside the first MIDI step
/// on either side, including when a host lands a float short of center.
#[derive(Debug, Default)]
pub struct PointMotion(crate::ramp::Reversible<7>);

impl crate::ramp::Retarget<3> for PointMotion {
    fn retarget(&mut self, gains: &mut crate::ramp::Gains<3>, old: &[f32; 3], new: &[f32; 3]) {
        if old[1] != new[1] {
            let target = f64::from(new[1]);
            let live = crate::ramp::engagement((target - 0.5).abs());
            if live < 1. {
                gains.remap(1, |value| target + (value - target) * live);
            }
        }
        self.0.retarget(gains, old, new);
    }
}

#[derive(Debug, Default)]
struct History {
    newest: f64,
    middle: f64,
    oldest: f64,
}

impl History {
    fn push(&mut self, value: f64) {
        self.oldest = self.middle;
        self.middle = self.newest;
        self.newest = value;
    }
    fn blend(&self, x: f64) -> f64 {
        let from = self.oldest * (1.0 - x) + self.middle * x;
        let to = self.middle * (1.0 - x) + self.newest * x;
        (self.middle + from * (1.0 - x) + to * x) * 0.5
    }
}

#[derive(Debug)]
struct Window {
    phase: f64,
    sums: [f64; 2],
    history: [History; 2],
}
impl Default for Window {
    fn default() -> Self {
        Self {
            phase: 1.0,
            sums: [0.0; 2],
            history: Default::default(),
        }
    }
}
impl Window {
    fn advance<const N: usize>(
        &mut self,
        frame: [f64; N],
        step: f64,
        gate: f64,
        peak: Option<&mut f64>,
    ) {
        self.phase += step;
        for (sum, sample) in self.sums.iter_mut().zip(frame) {
            *sum += sample.abs() * step;
        }
        if self.phase > 1.0 {
            self.phase -= 1.0;
            // Only the fast window tracks the linked maximum between updates.
            if let Some(maximum) = peak {
                if *maximum < gate {
                    self.sums.fill(*maximum / gate);
                }
                *maximum = 0.0;
            }
            for (history, sum) in self.history.iter_mut().zip(self.sums) {
                history.push(if sum < gate { 0.0 } else { sum });
            }
            self.sums.fill(0.0);
        }
    }
    fn level(&self, i: usize) -> f64 {
        self.history[i].blend(self.phase)
    }
}

#[derive(Debug)]
pub struct Dynamics2 {
    fast: Window,
    slow: Window,
    gate: f64,
    maximum: f64,
}
impl Default for Dynamics2 {
    fn default() -> Self {
        Self {
            fast: Window::default(),
            slow: Window::default(),
            gate: 2.0,
            maximum: 0.0,
        }
    }
}

#[derive(Debug)]
pub struct GateSettings {
    gate_attack: f64,
    gate_release: f64,
    threshold: f64,
    fast: f64,
    slow: f64,
    gate: f64,
}
impl Dynamics2 {
    fn gate_gain(&mut self, level: f64, s: &GateSettings) -> f64 {
        // A threshold that rises as the gate opens makes a steady
        // above-threshold input repeatedly close and reopen the gate.
        if level > s.gate {
            self.gate += (3.0 - self.gate) * s.gate_attack;
        } else {
            self.gate = (self.gate - s.gate_release).max(0.0);
        }
        if self.gate < 1.0 && s.gate > 0.0 {
            self.gate
        } else {
            1.0
        }
    }
    fn gain(&self, i: usize, threshold: f64) -> f64 {
        let fast = self.fast.level(i);
        let slow = self.slow.level(i);
        let maximum = slow.max(fast);
        let scale = if maximum > 0.0 {
            1.0 / maximum
        } else {
            maximum
        };
        let fade = (slow * -scale + fast * scale + 1.0) * 0.5;
        1.0 - ((slow * (1.0 - fade) + fast * fade) * threshold).min(1.0)
    }
}

impl GateSettings {
    fn rates(scale: f64, attack: f32, release: f32) -> (f64, f64, f64) {
        let fast = (1.0 - f64::from(attack)).powf(8.0);
        let slow = ((1.0 - f64::from(release)).powf(12.0) - fast * 0.5).clamp(1e-5, 1.0);
        // Squaring the slow detector's minimum would take hours to close.
        (
            fast.clamp(0.0001, 1.) / scale,
            slow / scale,
            (slow * slow).max(1e-5) / scale,
        )
    }
    fn levels(threshold: f32, gate: f32) -> (f64, f64) {
        let threshold = (1.0 - f64::from(threshold)).powf(6.0) * 8.0;
        (
            threshold,
            f64::from(gate).powf(4.0).powf((threshold + 1.0).sqrt()),
        )
    }
}
impl Dynamics<4> for Dynamics2 {
    type Settings = GateSettings;
    fn prepare<const N: usize>(
        &mut self,
        rate: f64,
        &[threshold, attack, release, gate]: &[f32; 4],
    ) -> GateSettings {
        let scale = math::scale(rate);
        let (fast, slow, gate_release) = GateSettings::rates(scale, attack, release);
        let (threshold, gate) = GateSettings::levels(threshold, gate);
        GateSettings {
            // Scale the opening speed while keeping the 44.1 kHz target.
            gate_attack: 1. - 0.75_f64.powf(1. / scale),
            gate_release,
            threshold,
            fast,
            slow,
            gate,
        }
    }
    fn edit<const N: usize>(
        &mut self,
        rate: f64,
        old: &[f32; 4],
        p: &[f32; 4],
        s: &mut Self::Settings,
    ) {
        if old[1..3] != p[1..3] {
            (s.fast, s.slow, s.gate_release) = GateSettings::rates(math::scale(rate), p[1], p[2]);
        }
        if old[0] != p[0] || old[3] != p[3] {
            (s.threshold, s.gate) = GateSettings::levels(p[0], p[3]);
        }
    }

    fn process<const N: usize>(&mut self, dry: [f64; N], s: &GateSettings) -> [f64; N] {
        let gate = self.gate_gain(peak(dry), s);
        let driven = dry.map(|x| x * (s.threshold * 0.5 + 1.0));
        self.maximum = self.maximum.max(peak(driven));
        self.fast
            .advance(driven, s.fast, s.gate, Some(&mut self.maximum));
        self.slow.advance(driven, s.slow, s.gate, None);
        std::array::from_fn(|i| driven[i] * self.gain(i, s.threshold) * gate)
    }
}

#[derive(Debug, Default)]
pub struct Dynamics3(Detector);
#[derive(Debug)]
pub struct Blend {
    response: Response,
    threshold: f64,
    dry: f64,
    compress: bool,
}
impl Dynamics<4> for Dynamics3 {
    type Settings = Blend;
    // Inverse compression can amplify the input guard by 80 dB.
    const HIGH_GAIN: bool = true;
    const DECORRELATE: bool = true;
    fn prepare<const N: usize>(
        &mut self,
        rate: f64,
        &[threshold, attack, release, wet]: &[f32; 4],
    ) -> Blend {
        Blend {
            response: Response::host(rate, attack.into(), release.into()),
            threshold: compressor::threshold(threshold.into()),
            dry: compressor::dry_mix(wet.into()),
            compress: f64::from(wet) > 0.499999,
        }
    }
    fn process<const N: usize>(&mut self, input: [f64; N], s: &Blend) -> [f64; N] {
        self.0.process_frame_peak(
            input,
            &s.response,
            s.threshold,
            s.dry,
            s.compress,
            s.threshold > 4.236,
        )
    }
}

#[derive(Debug, Default)]
pub struct Dynamics4 {
    detector: Detector,
    shapers: [clip::TimedCompensation; 2],
}
#[derive(Debug)]
pub struct Drive {
    response: Response,
    threshold: f64,
    ratio: f64,
    drive: f64,
    output: f64,
}
impl super::PairSettings for Dynamics4 {
    fn prepare_partner(&mut self, rate: f64) {
        self.shapers[0].prepare(rate, 44100.);
    }
}

impl Dynamics<4> for Dynamics4 {
    const HIGH_GAIN: bool = true;

    type Settings = Drive;
    const DECORRELATE: bool = true;
    fn prepare<const N: usize>(
        &mut self,
        rate: f64,
        &[drive, amount, attack, release]: &[f32; 4],
    ) -> Drive {
        let drive = f64::from(drive) * 10.0;
        for lane in &mut self.shapers[..N] {
            lane.prepare(rate, 44100.);
        }
        Drive {
            response: Response::host(rate, attack.into(), release.into()),
            threshold: compressor::threshold(amount.into()),
            ratio: compressor::ratio(amount.into()),
            drive,
            output: if drive == 0.0 {
                1.0
            } else {
                1.0 / drive.sqrt()
            },
        }
    }
    fn process<const N: usize>(&mut self, dry: [f64; N], s: &Drive) -> [f64; N] {
        let mixed = self.detector.process_block_peak(
            dry,
            &s.response,
            peak(dry),
            s.drive,
            s.threshold,
            s.ratio,
        );
        std::array::from_fn(|i| {
            let driven = mixed[i] * s.drive;
            let shaped = clip::soft_saturate(driven);
            self.shapers[i].apply(driven, shaped) * s.output
        })
    }
}

#[cfg(test)]
mod gate_tests {
    use super::*;

    #[test]
    fn steady_magnitude_above_threshold_holds_the_gate_open() {
        for rate in [44_100., 192_000.] {
            let mut processor = Dynamics2::default();
            let settings = processor.prepare::<2>(rate, &[1., 0., 0., 0.5]);
            let input = [0.125, -0.03125];
            for _ in 0..256 {
                assert_eq!(processor.process(input, &settings), input);
            }
        }
    }

    #[test]
    fn default_release_closes_the_gate_and_a_louder_signal_reopens_it() {
        let mut processor = Dynamics2::default();
        let settings = processor.prepare::<1>(44_100., &[1., 0.5, 0.5, 0.5]);
        for _ in 0..64 {
            processor.process([0.125], &settings);
        }
        for _ in 0..310_000 {
            processor.process([0.], &settings);
        }
        assert_eq!(processor.process([0.03125], &settings), [0.]);
        processor.process([0.125], &settings);
        assert_eq!(processor.process([0.125], &settings), [0.125]);
    }
}
