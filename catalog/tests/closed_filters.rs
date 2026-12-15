//! Closing a filter must not turn its last sample into a permanent tone.
#![forbid(unsafe_code)]
use airwindows_catalog::CATALOG;

#[test]
fn closing_a_filter_releases_both_channels_on_silence() {
    // Exercise both interleaved histories with different final values.
    // Check peak, not just the mean: alternating held values can cancel.
    let cases = [
        ("Air4", 2),
        ("AngleEQ", 3),
        ("AngleEQ", 6),
        ("BigAmp", 1),
        ("ChimeyGuitar", 6),
        ("ChimeyGuitar", 7),
        ("ChimeyGuitar2", 6),
        ("ChimeyGuitar2", 7),
        ("Density", 1),
        ("Density2", 1),
        ("Dirt", 2),
        ("Drive", 1),
        ("Edge", 2),
        ("Elliptical", 0),
        ("FireAmp", 0),
        ("FireAmp", 1),
        ("Floor", 0),
        ("Hermepass", 0),
        ("Highpass", 0),
        ("Highpass2", 0),
        ("Highpass2", 1),
        ("Kalman", 0),
        ("LeadAmp", 0),
        ("LeadAmp", 1),
        ("LilAmp", 1),
        ("Lowpass", 0),
        ("Lowpass2", 0),
        ("Lowpass2", 1),
        ("Mastering2", 0),
        ("MidAmp", 1),
        ("Noise", 0),
        ("Noise", 3),
        ("PointyGuitar", 6),
        ("PointyGuitar", 7),
        ("PunchyGuitar", 6),
        ("PunchyGuitar", 7),
        ("RetroBass", 0),
        ("SideDull", 0),
        ("Sidepass", 0),
        ("Spiral2", 1),
        ("StereoFX", 1),
        ("XLowpass", 0),
    ];
    let mut failures = Vec::new();
    for (name, control) in cases {
        let desc = CATALOG
            .iter()
            .find(|d| d.name == name)
            .expect("catalog entry");
        for single in [false, true] {
            for rate in [44_100.0, 192_000.0] {
                let mut effect = (desc.create)();
                let mut params: Vec<_> = desc.params.iter().map(|p| p.default).collect();
                if name == "Air4" {
                    params[3] = 1.0;
                }
                if matches!(name, "AngleEQ" | "XLowpass")
                    || (control == 1 && matches!(name, "Lowpass2" | "Highpass2"))
                {
                    params.fill(1.0);
                }
                let mut peak = 0.0_f64;
                for block in 0..66 {
                    let mut left = [0.0; 256];
                    let mut right = left;
                    params[control] = if block < 2 { 1.0 } else { 0.0 };
                    if block < 2 {
                        for (i, (l, r)) in left.iter_mut().zip(&mut right).enumerate() {
                            *l = 0.5 * (i as f64 * 0.024).sin();
                            *r = -0.75 * *l;
                        }
                    }
                    if single {
                        effect.process_f32(rate, &params, &mut left, &mut right);
                    } else {
                        effect.process(rate, &params, &mut left, &mut right);
                    }
                    for &x in left.iter().chain(&right) {
                        assert!(x.is_finite(), "{name}");
                        if block >= 64 {
                            peak = peak.max(x.abs());
                        }
                    }
                }
                if peak > 2e-4 {
                    failures.push((name, control, rate, single, peak));
                }
            }
        }
    }
    assert!(failures.is_empty(), "held filter output {failures:?}");
}
