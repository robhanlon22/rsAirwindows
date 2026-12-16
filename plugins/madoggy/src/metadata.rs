use airwindows_dsp::{
    Menu, Metadata, Parameter, console::mackity_gain, oversampling::drive_latency,
};

pub(super) const QUALITY: Menu = Menu::indexed(&["1x", "2x", "4x", "8x"]);
pub(super) const INPUT: Menu = Menu::indexed(&["Original", "1202"]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Madoggy",
    "rsMdog",
    &[
        Parameter::new("In Trim", 0.1)
            .custom(|x| 20.0 * mackity_gain(x).log10(), parse_trim)
            .unit("dB"),
        Parameter::new("Out Pad", 1.0).decibels(),
        Parameter::new("Oversampling", 2.0 / 3.0).menu(QUALITY),
        Parameter::new("Input", 1.0).menu(INPUT),
    ],
)
.with_setup_latency(2, latency, drive_latency(2) as u32)
.variant_of("Mackity");

fn parse_trim(text: &str) -> Option<f64> {
    if text.eq_ignore_ascii_case("-inf") {
        return Some(0.0);
    }
    let db = text.parse::<f64>().ok()?;
    (db.is_finite() && db <= 40.0).then(|| 10.0_f64.powf(db / 40.0) / 10.0)
}

fn latency(value: f32) -> u32 {
    drive_latency(QUALITY.index(value)) as u32
}
