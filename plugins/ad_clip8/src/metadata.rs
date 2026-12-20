use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const STAGES: usize = 6;
pub(super) const HALF: usize = 8;
pub(super) const STEPS: usize = 17;

pub(super) const MODES: Menu = Menu::new(&[
    "Normal",
    "Gain Match",
    "Clip Only",
    "Afterburner",
    "Explode",
    "Nuke",
    "Apocalypse",
    "Apotheosis",
]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ADClip8",
    &[
        Parameter::new("Boost", 0.0).linear(0.0, 18.0).unit("dB"),
        Parameter::percent("Ceiling", 0.883),
        Parameter::new("Mode", 0.0).menu(MODES),
    ],
)
.with_rate_dependent_latency(latency, 6);

// Six nonlinear stages magnify the error of a one-frame spacing.
// Approximate one 44.1 kHz tick as p / q host frames. Stop at the
// first ratio within 0.1%, or take the nearest within the work bound.
// Standard rates require 1, 11 or 17 steps per host frame.
pub(super) fn spacing(rate: f64) -> (usize, usize) {
    let ratio = rate.clamp(44100., 192000.) / 44100.;
    let mut best = (1, 1);
    let mut error = f64::MAX;
    for steps in 1..=STEPS {
        let phases = (ratio * steps as f64).round() as usize;
        let delta = (phases as f64 / steps as f64 - ratio).abs();
        if delta < error {
            best = (phases, steps);
            error = delta;
        }
        if delta < 0.001 * ratio {
            break;
        }
    }
    best
}

pub(super) fn latency(rate: f64) -> u32 {
    let (phases, steps) = spacing(rate);
    let interpolation = if steps == 1 { 0 } else { HALF };
    ((phases * STAGES).div_ceil(steps) + interpolation) as u32
}
