//! Check the displayed menu choices against the actual sound.
use super::{find, load};

#[test]
fn mastering_dither_quantizes_both_channels_except_in_bypass() {
    for name in ["Mastering", "Mastering2", "MasteringMono"] {
        let d = find(name);
        let mut params: Vec<_> = d.params.iter().map(|p| p.default).collect();
        let dither = d
            .params
            .iter()
            .position(|p| p.name == "Dither")
            .expect("Dither control");
        assert_eq!(d.display(dither, f64::from(params[dither])), "Bypass");
        for mode in 0..=5 {
            let value = f64::from(mode) / 5.0;
            let label = d.display(dither, value);
            params[dither] = value as f32;
            for single in [false, true] {
                let mut left = [0.123456; 32];
                let mut right = [-0.04321; 32];
                let mut processor = load(d);
                if single {
                    processor.process_f32(48000.0, &params, &mut left, &mut right);
                } else {
                    processor.process(48000.0, &params, &mut left, &mut right);
                }
                for samples in [left, right] {
                    let quantized = samples.iter().all(|x| (x * 8388608.0).fract() == 0.0);
                    assert_eq!(
                        quantized,
                        label != "Bypass",
                        "{name} {label} single={single}"
                    );
                }
            }
        }
    }
}

#[test]
fn triplet_text_edits_match_the_clock_that_actually_plays() {
    let clock = find("SoftClock3");
    let render = |triplet| {
        let mut left = vec![0.0; 8192];
        let mut right = vec![0.0; left.len()];
        load(clock).process(
            44100.0,
            &[1.0, 0.2, 1.0, triplet, 0.0],
            &mut left,
            &mut right,
        );
        left
    };
    let straight = render(0.0);
    let swung = render(1.0);
    assert!(straight != swung, "fixture must reach a swung beat");
    let edge = (0.5 / 1.99) as f32;
    for x in [0.0, edge.next_down(), edge, edge.next_up(), 0.4, 1.0] {
        let audio = render(x);
        let label = clock.display(3, f64::from(x));
        assert_eq!(label, if audio == swung { "1" } else { "0" });
        let restored = clock.parse_display(3, &label).unwrap() as f32;
        assert!(
            audio == render(restored),
            "Triplet {x} changed after editing {label}"
        );
    }
}
