//! Test the clocks from a common reset point, without host transport.
use super::{find, load_small};
use airwindows_host::Vst3;

#[test]
fn zero_count_does_not_recall_the_previous_downbeat() {
    for (name, controls) in [
        ("SoftClock", &[1., 0., 1., 1., 0., 1., 1., 1.][..]),
        ("SoftClock2", &[1., 0., 1., 1., 0., 0., 1., 1., 1.]),
        ("SoftClock3", &[1., 0., 1., 1., 1.]),
    ] {
        let mut effect = load_small(find(name));
        for render in [Vst3::process, Vst3::process_f32] {
            let mut render_after_count = |previous| {
                effect.reset();
                let mut start = controls.to_vec();
                start[1] = previous;
                render(&mut effect, 44_100., &start, &mut [0.], &mut [0.]);
                // At 240 BPM with Tuple 16, the first beat ends after
                // 2,756.25 frames. Include the start of the next pulse.
                let mut left = vec![0.; 2884];
                for chunk in left.chunks_mut(1024) {
                    render(
                        &mut effect,
                        44_100.,
                        controls,
                        chunk,
                        &mut [0.; 1024][..chunk.len()],
                    );
                }
                left
            };
            let fresh = render_after_count(0.);
            let changed = render_after_count(0.125);
            assert!(fresh == changed, "{name}");
        }
    }
}

#[test]
fn subdivisions_reach_the_same_downbeat_after_two_seconds() {
    for (name, params, pulse) in [
        ("SoftClock", &[0.4, 0.03125, 0., 0., 0., 1., 0., 1.][..], 6),
        ("SoftClock2", &[0.4, 0.03125, 0., 0., 0., 0., 1., 0., 1.], 7),
        ("SoftClock3", &[0.4, 0., 0., 0., 1.], 1),
    ] {
        let mut effect = load_small(find(name));
        for rate in [44_100_usize, 48_000] {
            for tuple in [4, 7, 11, 13] {
                for render in [Vst3::process, Vst3::process_f32] {
                    effect.reset();
                    let mut left = [0.; 1024];
                    let mut right = left;
                    let mut controls = params.to_vec();
                    controls[2] = tuple as f32 / 16.;
                    // Hold the tone off until one frame before the two-second mark.
                    let mut remaining = 2 * rate - 1;
                    while remaining != 0 {
                        let count = remaining.min(1024);
                        render(
                            &mut effect,
                            rate as f64,
                            &controls,
                            &mut left[..count],
                            &mut right[..count],
                        );
                        remaining -= count;
                    }
                    controls[pulse] = if name == "SoftClock3" { 0.03125 } else { 1. };
                    render(
                        &mut effect,
                        rate as f64,
                        &controls,
                        &mut left[..16],
                        &mut right[..16],
                    );
                    let threshold = if name == "SoftClock3" { 1e-9 } else { 1e-7 };
                    let attack = left[..16].iter().position(|x| x.abs() > threshold);
                    assert_eq!(attack, Some(1), "{name} at {rate} Hz with Tuple {tuple}");
                }
            }
        }
    }
}
