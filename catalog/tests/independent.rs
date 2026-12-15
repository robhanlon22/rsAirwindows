//! Check independent channels through the public host API.
#![forbid(unsafe_code)]

use airwindows_catalog::CATALOG;

#[test]
fn independent_channels_ignore_the_other_input_and_its_history() {
    for d in CATALOG.iter().filter(|d| {
        d.mono
            || matches!(
                d.name,
                "SampleUndelay" | "XLowpass" | "Distance2" | "Creature"
            )
    }) {
        for single in [false, true] {
            let mut reference = (d.create)();
            let mut left_changed = (d.create)();
            let mut right_changed = (d.create)();
            let mut controls: Vec<_> = d.params.iter().map(|p| p.default).collect();
            for block in 0..48 {
                // Excite long histories, then listen after the other input is muted.
                if block == 24 {
                    controls.fill(0.75);
                }
                let dry: [f64; 257] =
                    std::array::from_fn(|i| ((block * 257 + i) as f64 * 0.01).sin() * 0.25);
                let other = if block < 24 { [-0.75; 257] } else { [0.0; 257] };
                let render = |effect: &mut dyn airwindows_dsp::Effect,
                              mut left: [f64; 257],
                              mut right: [f64; 257]| {
                    if single {
                        effect.process_f32(96000.0, &controls, &mut left, &mut right);
                    } else {
                        effect.process(96000.0, &controls, &mut left, &mut right);
                    }
                    (left.map(f64::to_bits), right.map(f64::to_bits))
                };
                let (expected_l, expected_r) = render(&mut *reference, dry, dry);
                let (_, r) = render(&mut *left_changed, other, dry);
                let (l, _) = render(&mut *right_changed, dry, other);
                assert!(
                    l == expected_l && r == expected_r,
                    "{} block {block} f32={single}",
                    d.name
                );
            }
        }
    }
}

#[test]
fn sample_undelay_impulse_matches_host_compensation_across_blocks() {
    let d = &rs_sample_undelay::DESCRIPTOR;
    let controls: Vec<_> = d.params.iter().map(|p| p.default).collect();
    for rate in [44100., 48000., 96000., 132300., 192000.] {
        let latency = d.configured_latency(rate, |i| controls[i]) as usize;
        for single in [false, true] {
            let mut processor = (d.create)();
            let mut left = vec![0.; latency + 257];
            let mut right = left.clone();
            left[17] = 0.5;
            right[73] = -0.5;
            for (l, r) in left.chunks_mut(257).zip(right.chunks_mut(257)) {
                if single {
                    processor.process_f32(rate, &controls, l, r);
                } else {
                    processor.process(rate, &controls, l, r);
                }
            }
            for (offset, channel) in [(17, left), (73, right)] {
                assert_eq!(
                    channel.iter().position(|x| x.abs() > 0.1),
                    Some(latency + offset),
                    "{rate} Hz f32={single}"
                );
            }
        }
    }
}
