use super::{Offline, check_formats, check_rates};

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
fn shortening_bright_ambience2_cannot_amplify_the_previous_cluster() {
    check_formats("BrightAmbience2", |host| {
        for hit in [0., 1e-6] {
            for (step, length, blocks) in [(1, 0.185, 4096), (16, 0.3, 4096)] {
                host.reset();
                let mut peak = 0_f64;
                for i in 0..blocks {
                    let mut l = [0.; 16];
                    let mut r = l;
                    if i == 0 {
                        l[0] = hit;
                    }
                    let size = if i == 0 || i % 2 == 1 { length } else { 0. };
                    let feedback = if i == 0 { 0. } else { 1. };
                    host.render(&[0., size, feedback, 1.], &mut l[..step], &mut r[..step]);
                    for x in l.into_iter().chain(r) {
                        peak = peak.max(x.abs());
                    }
                }
                if hit == 0. {
                    if host.au.is_some() {
                        assert!(
                            peak < 1e-7,
                            "silence exceeded dither at {peak} with {step}-frame edits"
                        );
                    } else {
                        assert_eq!(peak, 0.);
                    }
                } else {
                    assert!(
                        (1e-7..1e-5).contains(&peak),
                        "impulse reached {peak} with {step}-frame edits"
                    );
                }
            }
        }
        shortening_a_cluster_preserves_the_polarity_of_the_first_echo(host);
    });
}

#[test]
fn bright_ambience3_only_builds_a_drone_from_audio() {
    check_formats("BrightAmbience3", |host| {
        if host.rate == 192_000. {
            check_closed_feedback(host, 0.03125, 0.03125, 0.185);
            return;
        }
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
        for start in [0.006, 1.] {
            check_closed_feedback(host, start, 0.006, 0.326);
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

#[test]
fn raising_adt_headroom_cannot_replay_the_input_noise_guard() {
    check_formats("ADT", |host| {
        for headroom in [1e-4, 1e-8, 1e-30] {
            for hit in [0., 1e-4] {
                host.reset();
                let mut l = [0.; 512];
                let mut r = l;
                l[0] = hit;
                for (gain, range) in [(headroom, 0..64), (1., 64..512)] {
                    host.render(
                        &[gain, 0.5, 1., 0.5, 0.5, 0.5],
                        &mut l[range.clone()],
                        &mut r[range],
                    );
                }
                assert!(r.iter().all(|x| x.abs() < 1e-7));
                if hit == 0. {
                    assert!(l.iter().all(|x| x.abs() < 1e-7));
                } else {
                    assert!(l[298..302].iter().any(|x| x.abs() > 0.1));
                }
            }
        }
    });
}

#[test]
fn console5_releases_the_offset_after_an_overload() {
    for name in ["Console5Channel", "Console5DarkCh", "Console5Buss"] {
        check_formats(name, |host| {
            for (hit, floor) in [(4., 0.), (-4., 1. / 1073741824.), (f64::from(f32::MAX), 0.)] {
                host.reset();
                for block in 0..96 {
                    let mut l = [floor; 1024];
                    if block < 32 {
                        if hit > 4. {
                            if block == 31 {
                                l[1023] = hit;
                            }
                        } else {
                            l.fill(hit);
                        }
                    }
                    let mut r = l.map(|x| -x);
                    host.render(&[1.], &mut l, &mut r);
                    if block == 95 {
                        let peak = l.into_iter().chain(r).map(f64::abs).fold(0., f64::max);
                        assert!(peak < 1e-6, "{name} retained {peak} after {hit}");
                    }
                }
            }
        });
    }
}

#[test]
fn echojam_needs_a_source_for_a_sustained_return() {
    check_formats("Echojam", |host| {
        for (hit, delayed) in [(0., false), (0.25, false), (0., true), (0.25, true)] {
            host.reset();
            let mut peak = 0_f64;
            for block in 0..128 {
                let mut l = [0.; 1024];
                let mut r = l;
                if block == 0 {
                    l[0] = hit;
                }
                let regen = if delayed && block < 64 { 0. } else { 1. };
                host.render(&[0., regen, 1., 1.], &mut l, &mut r);
                if block >= 120 {
                    for x in l.into_iter().chain(r) {
                        peak = peak.max(x.abs());
                    }
                }
            }
            if hit == 0. || delayed {
                assert!(peak < 1e-7);
            } else {
                assert!(peak > 1e-5);
            }
        }
    });
}

fn shortening_a_cluster_preserves_the_polarity_of_the_first_echo(host: &mut Offline<'_>) {
    for hit in [0.75, 0.875, -0.875, 1.25] {
        host.reset();
        host.render(&[0., 0.185, 0., 0.], &mut [hit; 300], &mut [0.; 300]);
        host.render(&[0., 0.185, 1., 0.], &mut [0.], &mut [0.]);
        let mut right = [0.; 8];
        host.render(&[0., 0., 1., 1.], &mut [0.; 8], &mut right);
        let expected = (hit * 17_f64.sqrt()).sin() / 18_f64.sqrt();
        assert!(
            (right[7] - expected).abs() < 1e-7,
            "{hit} produced {}",
            right[7]
        );
    }
}

fn check_closed_feedback(host: &mut Offline<'_>, start: f32, next: f32, length: f32) {
    host.reset();
    for (position, regen, frames) in [(start, 0., host.rate as usize), (next, 1., 20_000)] {
        let mut done = 0;
        while done < frames {
            let count = (frames - done).min(1024);
            let mut l = [0.; 1024];
            let mut r = l;
            if regen == 0. && done == 0 {
                l[..4].fill(0.25);
            }
            host.render(
                &[position, length, regen, 1.],
                &mut l[..count],
                &mut r[..count],
            );
            if regen == 1. {
                let peak = l.into_iter().chain(r).map(f64::abs).fold(0., f64::max);
                if host.au.is_some() {
                    assert!(peak < 1e-7);
                } else {
                    assert_eq!(peak, 0.);
                }
            }
            done += count;
        }
    }
}
