use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const STAGES: usize = 6;
pub(super) const HALF: usize = 8;
pub(super) const STEPS: usize = 34;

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

// The six stages accumulate small timing errors. The tighter ratio
// shares the single-stage phase bound and keeps the existing latency.
pub(super) fn spacing(rate: f64) -> (usize, usize) {
    use airwindows_dsp::clip::clock::{PHASES, spacing};
    let old = spacing::<PHASES>(rate, 17, 0.001);
    let new = spacing::<PHASES>(rate, STEPS, 0.0002);
    if lag(new) == lag(old) { new } else { old }
}

pub(super) fn latency(rate: f64) -> u32 {
    lag(spacing(rate))
}

pub(super) fn lag((phases, steps): (usize, usize)) -> u32 {
    let interpolation = if steps == 1 { 0 } else { HALF };
    ((phases * STAGES).div_ceil(steps) + interpolation) as u32
}
