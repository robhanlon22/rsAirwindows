use airwindows_dsp::{
    Menu, Metadata, Parameter, console::mackity::INPUT_TRIM, oversampling::drive_latency,
};

pub(super) const QUALITY: Menu = Menu::indexed(&["1×", "2×", "4×", "8×"]);
pub(super) const INPUT: Menu = Menu::indexed(&["Mackity", "1202"]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Madoggy",
    &[
        INPUT_TRIM,
        Parameter::new("Output Pad", 1.0).decibels(),
        Parameter::new("Oversampling", 2.0 / 3.0).menu(QUALITY),
        Parameter::new("Input Circuit", 1.0).menu(INPUT),
    ],
)
.with_setup_latency(2, latency, drive_latency(2) as u32)
.variant_of("Mackity");

fn latency(value: f32) -> u32 {
    drive_latency(QUALITY.index(value)) as u32
}
