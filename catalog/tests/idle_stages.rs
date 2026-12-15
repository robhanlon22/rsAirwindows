//! A momentary change in the number of poles must preserve the filter
//! history, while a stage that has been idle through silence must stay quiet.
#![forbid(unsafe_code)]

use airwindows_catalog::CATALOG;

#[test]
fn restoring_filter_depth_does_not_replay_idle_stages() {
    let mut failures = Vec::new();
    for (name, indices) in [
        ("AngleEQ", &[3, 4, 5, 6][..]),
        ("ChimeyGuitar", &[0, 6, 7]),
        ("ChimeyGuitar2", &[0, 6, 7]),
        ("PointyGuitar", &[6, 7]),
        ("PunchyGuitar", &[6, 7]),
        ("PointyDeluxe", &[0]),
        ("PunchyDeluxe", &[0]),
    ] {
        let desc = CATALOG
            .iter()
            .find(|d| d.name == name)
            .expect("catalog entry");
        for &id in indices {
            for single in [false, true] {
                // Raise the reduced speaker cutoff at 192 kHz. These controls
                // scale exponentially with rate, so the same knob position
                // would otherwise give a tail longer than the silent interval.
                for (rate, reduced) in [(44_100.0, 0.25), (192_000.0, 0.65)] {
                    let mut processor = (desc.create)();
                    let mut params: Vec<_> = desc.params.iter().map(|p| p.default).collect();
                    if name == "AngleEQ" {
                        params.fill(1.0);
                        if id == 4 {
                            // The upper mid filter needs a nonzero lower residual.
                            params[5] = 0.6;
                        }
                    } else if name.ends_with("Guitar") || name.ends_with("Guitar2") {
                        params[7] = 0.6;
                    }
                    let mut peak = 0.0_f64;
                    // Feed two blocks with many stages active. Retire the outer
                    // stages for 16,384 silent samples, then reopen on silence.
                    for block in 0..69 {
                        params[id] = if (2..66).contains(&block) {
                            reduced
                        } else {
                            0.95
                        };
                        let mut left = [0.0; 256];
                        if block < 2 {
                            for (i, sample) in left.iter_mut().enumerate() {
                                *sample = 0.5 * (i as f64 * 0.024).sin();
                            }
                        }
                        let mut right = left.map(|x| -0.75 * x);
                        if single {
                            processor.process_f32(rate, &params, &mut left, &mut right);
                        } else {
                            processor.process(rate, &params, &mut left, &mut right);
                        }
                        for &sample in left.iter().chain(&right) {
                            assert!(sample.is_finite(), "{name}");
                            if block >= 65 {
                                peak = peak.max(sample.abs());
                            }
                        }
                    }
                    if peak > 2e-4 {
                        failures.push((name, id, single, rate, peak));
                    }
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "stale audio after reopening {failures:?}"
    );
}
