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
            let mut play = |previous| {
                effect.reset();
                let mut start = controls.to_vec();
                start[1] = previous;
                render(&mut effect, 44_100., &start, &mut [0.], &mut [0.]);
                let mut left = [0.; 2884];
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
            let fresh = play(0.);
            let changed = play(0.125);
            assert!(fresh == changed, "{name}");
        }
    }
}
