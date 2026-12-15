//! Filter poles can be stable at either endpoint and unstable when switched.
#![forbid(unsafe_code)]
use airwindows_catalog::CATALOG;

#[test]
fn rapid_retuning_cannot_poison_filter_feedback() {
    // Half-scale input. The slowest runaway in the original filters
    // first returned a nonfinite sample after 2,911 blocks.
    let cases = [
        "Baxandall",
        "BigAmp",
        "Biquad",
        "BiquadDouble",
        "BiquadOneHalf",
        "BiquadPlus",
        "BiquadStereo",
        "BiquadTriple",
        "FireAmp",
        "HipCrush",
        "Isolator",
        "Isolator3",
        "LeadAmp",
        "LilAmp",
        "MidAmp",
        "NonlinearSpace",
        "SlewSonic",
        "X2Buss",
        "XNotch",
        "XRegion",
        "YBandpass",
        "YHighpass",
        "YLowpass",
        "YNotBandpass",
        "YNotHighpass",
        "YNotLowpass",
        "YNotNotch",
        "YNotch",
        "ZRegion",
    ];
    for name in cases {
        let desc = CATALOG
            .iter()
            .find(|d| d.name == name)
            .expect("registered filter");
        for rate in [44_100., 192_000.] {
            for single in [false, true] {
                for first_pair in [false, true] {
                    let mut controls = vec![1.0; desc.params.len()];
                    let mut processor = (desc.create)();
                    let last = controls.len() - 1;
                    let moving = if first_pair { last.min(2) } else { last };
                    for block in 0..3100 {
                        let input = if block >= 3000 {
                            for (x, p) in controls.iter_mut().zip(desc.params) {
                                *x = p.default;
                            }
                            0.0
                        } else {
                            controls[..moving].fill((block % 2) as f32);
                            if block % 2 == 0 { 0.5 } else { -0.5 }
                        };
                        let mut left = [input; 11];
                        let mut right = [input * (-0.75); 11];
                        if single {
                            processor.process_f32(rate, &controls, &mut left, &mut right);
                        } else {
                            processor.process(rate, &controls, &mut left, &mut right);
                        }
                        assert!(
                            left.iter().chain(&right).all(|x| x.abs() < 1024.0),
                            "{name} rate={rate} block={block} single={single} first_pair={first_pair}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn asymmetric_block_lengths_do_not_pump_feedback() {
    // Three frames at minimum, one at maximum is enough to drive an
    // unstable pole even with the other controls left at their defaults.
    for (name, control, low_frames, blocks, limit) in [
        ("Infinity", 0, 3, 2600, 32.0),
        ("Infinity2", 0, 3, 2600, 32.0),
        ("MatrixVerb", 0, 3, 2600, 32.0),
        ("ZRegion2", 1, 3, 2600, 32.0),
        // The longer interval also exercises ringing in the output
        // filter after the cutoff falls from 10 kHz to 100 Hz.
        ("Infinity", 0, 128, 256, 16.0),
        ("Infinity2", 0, 128, 256, 16.0),
    ] {
        let desc = CATALOG
            .iter()
            .find(|d| d.name == name)
            .expect("registered processor");
        for single in [false, true] {
            let mut controls: Vec<_> = desc.params.iter().map(|p| p.default).collect();
            let mut processor = (desc.create)();
            for block in 0..blocks {
                let (value, x, count) = if block % 2 == 0 {
                    (1.0, 0.125, 1)
                } else {
                    (0.0, -0.25, low_frames)
                };
                controls[control] = value;
                let mut left = [x; 128];
                let mut right = [-0.75 * x; 128];
                let l = &mut left[..count];
                let r = &mut right[..count];
                if single {
                    processor.process_f32(44_100.0, &controls, l, r);
                } else {
                    processor.process(44_100.0, &controls, l, r);
                }
                assert!(
                    l.iter().chain(r.iter()).all(|x| x.abs() < limit),
                    "{name} low={low_frames} block={block} single={single} {l:?} {r:?}"
                );
            }
        }
    }
}
