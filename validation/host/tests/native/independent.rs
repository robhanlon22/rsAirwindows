//! Check independent channels through the public host API.
use super::{find, load};
use airwindows_host::Vst3;

use airwindows_catalog::CATALOG;

#[test]
fn independent_channels_ignore_the_other_input_and_its_history() {
    for d in CATALOG.iter().filter(|d| {
        d.mono
            || matches!(
                d.name,
                "SampleUndelay" | "XBandpass" | "XLowpass" | "Distance2" | "Creature"
            )
    }) {
        for single in [false, true] {
            let mut reference = load(d);
            let mut left_changed = load(d);
            let mut right_changed = load(d);
            let mut controls: Vec<_> = d.params.iter().map(|p| p.default).collect();
            for block in 0..48 {
                // Excite long histories, then listen after the other input is muted.
                if block == 24 {
                    controls.fill(0.75);
                }
                let dry: [f64; 257] =
                    std::array::from_fn(|i| ((block * 257 + i) as f64 * 0.01).sin() * 0.25);
                let other = if block < 24 { [-0.75; 257] } else { [0.0; 257] };
                let render =
                    |effect: &mut Vst3<'_>, mut left: [f64; 257], mut right: [f64; 257]| {
                        if single {
                            effect.process_f32(96000.0, &controls, &mut left, &mut right);
                        } else {
                            effect.process(96000.0, &controls, &mut left, &mut right);
                        }
                        (left.map(f64::to_bits), right.map(f64::to_bits))
                    };
                let (expected_l, expected_r) = render(&mut reference, dry, dry);
                let (_, r) = render(&mut left_changed, other, dry);
                let (l, _) = render(&mut right_changed, dry, other);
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
    let d = find("SampleUndelay");
    let controls: Vec<_> = d.params.iter().map(|p| p.default).collect();
    for rate in [
        44100.,
        47952.048,
        48000_f64.next_down(),
        48000.,
        48000_f64.next_up(),
        48001.,
        69999.5,
        70000.5,
        96000.,
        132300.,
        191999.999,
        192000.,
    ] {
        let latency = d.configured_latency(rate, |i| controls[i]) as usize;
        for single in [false, true] {
            let mut processor = load(d);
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
                for (i, x) in channel.iter().enumerate() {
                    let expected = if i == latency + offset { 0.5 } else { 0. };
                    assert!(
                        (x.abs() - expected).abs() < 1e-6,
                        "{rate} Hz f32={single} index {i}"
                    );
                }
            }
        }
    }
}
