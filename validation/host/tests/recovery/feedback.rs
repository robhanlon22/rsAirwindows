use super::{check_formats, check_rates};

#[test]
fn pitch_delay_needs_an_input_to_start_regenerating() {
    check_formats("PitchDelay", |host| {
        for (initial, regen, hit) in [(1., 1., 0.), (0.9, 0.9, 0.), (0., 1., 0.), (1., 1., 1e-6)] {
            host.reset();
            let mut peak = 0_f64;
            let seconds = 7;
            let mut elapsed = 0;
            let rate = host.rate as usize;
            while elapsed < rate * seconds {
                let n = 1024.min(rate - elapsed % rate);
                let mut l = [0.; 1024];
                let mut r = l;
                if elapsed == 0 {
                    l[..16].fill(hit);
                }
                let feedback = if elapsed < rate { initial } else { regen };
                host.render(&[1., feedback, 0.5, 0., 0.5, 1.], &mut l[..n], &mut r[..n]);
                assert!(r[..n].iter().all(|s| s.abs() < 1e-7));
                for x in &l[..n] {
                    peak = peak.max(x.abs());
                }
                elapsed += n;
            }
            if hit == 0. {
                assert!(peak < 1e-7, "silence grew to {peak}");
            } else {
                assert!(
                    peak > 0.1,
                    "real input did not regenerate at {} Hz",
                    host.rate
                );
            }
        }
    });
}

#[test]
fn bright_ambience3_only_builds_a_drone_from_audio() {
    check_rates("BrightAmbience3", &[44_100.], |host| {
        for (initial, hit) in [(1., 0.), (0., 0.), (1., 1e-6)] {
            host.reset();
            let mut peak = 0_f64;
            // Longer than ten seconds at 44.1 kHz.
            for block in 0..436 {
                let mut l = [0.; 1024];
                let mut r = l;
                if block == 0 {
                    l[0] = hit;
                }
                let feedback = if block < 43 { initial } else { 1. };
                host.render(&[0.006, 0.326, feedback, 1.], &mut l, &mut r);
                for x in l.into_iter().chain(r) {
                    peak = peak.max(x.abs());
                }
            }
            if hit == 0. {
                assert!(peak < 1e-7, "silence grew to {peak}");
            } else {
                assert!(peak > 1., "the drone did not develop, peak {peak}");
            }
        }
    });
}

#[test]
fn full_mv_regeneration_cannot_charge_a_dc_offset() {
    for name in ["MV", "MV2"] {
        check_rates(name, &[44_100., 192_000.], |host| {
            for hit in [0., 0.125] {
                host.reset();
                for block in 0..65 {
                    let mut l = [0.; 1024];
                    let mut r = l;
                    if block == 0 {
                        l[..4].fill(hit);
                    }
                    let regen = if block == 64 { 0. } else { 1. };
                    host.render(&[0., 0.5, regen, 1., 1.], &mut l, &mut r);
                    assert!(r.iter().all(|s| s.abs() < 1e-7));
                    if hit == 0. {
                        assert!(l.iter().all(|s| s.abs() < 1e-7));
                    } else if block == 63 {
                        assert!(l.iter().all(|s| s.abs() > 1e-3));
                    } else if block == 64 {
                        assert!(l[1023].abs() < 1e-7);
                    }
                }
            }
        });
    }
}
