//! Track the brightness threshold on the design grid. The audio filter
//! still follows the native signal, in time with the detector.
use super::{Aligned, Dynamics, peak};

/// One gate links both stereo channels. A mono pair shares only the
/// analysis clock and delayed control settings.
pub type SoftGate = GateBank<1>;
pub type SoftGatePair = GateBank<2>;

#[derive(Debug)]
pub struct GateBank<const D: usize> {
    previous: [f64; 2],
    clock: Aligned<3, D, true>,
    memory: [f64; 2],
    gate: [f64; D],
}
const OPEN: f64 = 1.1;

impl<const D: usize> Default for GateBank<D> {
    fn default() -> Self {
        Self {
            previous: [0.0; 2],
            clock: Default::default(),
            memory: [0.; 2],
            gate: [OPEN; D],
        }
    }
}
#[derive(Debug)]
pub struct Settings {
    controls: [f64; 3],
    rate: f64,
}
fn lowpass(previous: &mut f64, x: f64, gate: f64, rate: f64) -> f64 {
    if gate >= 1. {
        *previous = x;
        return x;
    }
    let filtered = if rate == 44100. && gate >= crate::math::NEAR_DC {
        *previous += (x - *previous) * gate;
        *previous
    } else {
        // Near zero the release prevents a closed gate from freezing
        // its last sample. Apply it to both copies of the filter.
        crate::math::Lowpass::new(gate, rate).process(previous, x)
    };
    x * gate + filtered * (1. - gate)
}
impl<const D: usize> Dynamics<3> for GateBank<D> {
    const MONO_PAIR: bool = D == 2;
    fn prepared(c: crate::Preparation) -> Self {
        Self {
            previous: [0.0; 2],
            clock: Aligned::prepared(c),
            memory: [0.; 2],
            gate: [OPEN; D],
        }
    }
    type Settings = Settings;
    fn reset(&mut self) {
        self.clock.reset();
        self.previous = [0.; 2];
        self.memory = [0.; 2];
        self.gate = [OPEN; D];
    }

    fn prepare<const N: usize>(&mut self, sample_rate: f64, params: &[f32; 3]) -> Settings {
        let &[control_thresh, control_darken, control_silence] = params;
        Settings {
            controls: [
                f64::from(control_thresh).powf(6.),
                (f64::from(control_darken) * 0.5).powf(6.),
                f64::from(control_silence).powf(6.),
            ],
            rate: sample_rate,
        }
    }
    fn edit<const N: usize>(
        &mut self,
        rate: f64,
        old: &[f32; 3],
        p: &[f32; 3],
        s: &mut Self::Settings,
    ) {
        if old[1..] == p[1..] {
            s.controls[0] = f64::from(p[0]).powf(6.);
        } else {
            *s = self.prepare::<N>(rate, p);
        }
    }
    fn process<const N: usize>(&mut self, dry: [f64; N], s: &Settings) -> [f64; N] {
        let mut input = [0.; 2];
        input[..N].copy_from_slice(&dry);
        const { assert!(D == 1 || D == N) }
        let gates = &mut self.gate;
        let previous = &mut self.previous;
        let mut result = [0.; N];
        let lane = |ch: usize| if D == 1 { 0 } else { ch };
        let (aligned, levels) = self.clock.frame(
            input,
            s.rate,
            s.controls,
            |frame, [threshold, recovery, baseline]| {
                let diff: [f64; N] = std::array::from_fn(|i| frame[i] - previous[i]);
                let invrec = 1. - recovery;
                for (i, gate) in gates.iter_mut().enumerate() {
                    let change = if D == 1 { peak(diff) } else { peak([diff[i]]) };
                    if *gate > 0. {
                        *gate = (*gate - baseline) * invrec + baseline;
                    }
                    if change > threshold {
                        *gate = OPEN;
                    } else {
                        *gate *= invrec;
                        if threshold > 0. {
                            let linked = if D == 1 { &frame[..N] } else { &frame[i..=i] };
                            for x in linked {
                                *gate += x.abs() / threshold * recovery;
                            }
                        }
                    }
                    *gate = gate.max(0.);
                }
                result = std::array::from_fn(|i| {
                    lowpass(&mut previous[i], frame[i], gates[lane(i)], 44100.)
                });
                gates.map(|value| value.min(1.))
            },
        );
        if s.rate == 44100. {
            return result;
        }
        std::array::from_fn(|i| lowpass(&mut self.memory[i], aligned[i], levels[lane(i)], s.rate))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_decay<const N: usize>(input: [f64; N]) {
        for rate in [44_100., 192_000.] {
            for floor in [0.0_f64, 1e-8] {
                let mut gate = SoftGate::default();
                let settings = gate.prepare::<N>(rate, &[1., 1., 0.]);
                for _ in 0..(4096. * rate / 44100.) as usize {
                    gate.process(input, &settings);
                }
                let quiet = input.map(|x| floor.copysign(x));
                let initial = gate.process(quiet, &settings);
                assert!(initial.iter().all(|x| x.abs() > 0.01));
                for _ in 0..(4096. * rate / 44100.) as usize {
                    gate.process(quiet, &settings);
                }
                let tail = gate.process(quiet, &settings);
                for (sample, previous) in tail.into_iter().zip(gate.previous) {
                    assert!(sample.abs() < 1e-10, "{rate} Hz, floor {floor}, {tail:?}");
                    assert!(previous.abs() < 1e-10);
                }
                // The triggering sample opens the whole gate at the published latency.
                let open = gate.prepare::<N>(rate, &[0.5, 1., 0.]);
                let mut step = quiet;
                step[0] = -0.25;
                let delay = crate::resample::Detector::aligned_latency(rate);
                for _ in 0..delay {
                    gate.process(step, &open);
                }
                assert_eq!(gate.process(step, &open), step);
            }
        }
    }

    #[test]
    fn closed_gate_releases_filtered_audio_in_mono_and_stereo() {
        check_decay([1. / 64.]);
        check_decay([1. / 64., -1. / 64.]);
    }

    #[test]
    fn partial_gate_preserves_the_original_smoothing_and_mix() {
        let mut gate = SoftGate {
            previous: [0.125, -0.25],
            gate: [0.5],
            ..Default::default()
        };
        let settings = gate.prepare::<2>(44_100., &[1., 0., 0.]);
        assert_eq!(gate.process([0.; 2], &settings), [0.03125, -0.0625]);
        assert_eq!(gate.previous, [0.0625, -0.125]);
    }
}
