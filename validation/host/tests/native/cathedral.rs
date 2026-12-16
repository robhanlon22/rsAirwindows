//! Exercise the nonlinear sub-bass histories through the public processor APIs.
use super::{find, load};

#[test]
fn hall_sub_bass_stays_finite_through_overload_and_silence() {
    for (desc, params) in [
        (find("kCathedral"), &[1.0][..]),
        (find("kCathedral2"), &[1.0][..]),
        (find("kGuitarHall"), &[0.5, 0.5, 1.0, 0.0, 1.0][..]),
    ] {
        for single in [false, true] {
            let mut effect = load(desc);
            let mut left = vec![4096.0; 8192];
            let mut right = vec![-4096.0; 8192];
            // The burst crosses the predelay. Leave the tank running for the
            // entire tail so a poisoned sub-bass history cannot hide behind reset.
            for block in 0..7 {
                if single {
                    effect.process_f32(44100.0, params, &mut left, &mut right);
                } else {
                    effect.process(44100.0, params, &mut left, &mut right);
                }
                assert!(
                    left.iter().chain(&right).all(|sample| sample.is_finite()),
                    "{} single={single} block={block}",
                    desc.name
                );
                left.fill(0.0);
                right.fill(0.0);
            }
        }
    }
}
