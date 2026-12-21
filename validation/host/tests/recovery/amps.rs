use super::{Offline, amplitude, check_rates};

fn peak(left: &[f64], right: &[f64]) -> f64 {
    left.iter().chain(right).map(|x| x.abs()).fold(0., f64::max)
}

fn check_cabinet(host: &mut Offline<'_>) {
    let name = host.desc.name;
    let cycle = (host.rate / 48_000.).ceil() as usize;
    let delay = host.desc.latency_at(host.rate) as usize;
    let mut left = [0.; 1024];
    let mut right = left;
    for (frames, level, output, wet, bounds) in [
        // A two-ms opening ramp attenuates the residual of a short
        // impulse. Require a real, bounded return on the wet branch.
        (cycle, 4096., 0., 0., 0.001..0.5),
        (132, 256., 0., 0., 0.001..5.),
        (132, 256., 1., 0.5, 0.1..1.),
    ] {
        host.reset();
        // Align the single impulse with a cabinet update at either rate.
        left.fill(level);
        if frames == cycle {
            left[..frames - 1].fill(0.);
        }
        for (l, r) in left.iter().zip(&mut right) {
            *r = -*l;
        }
        host.render(
            &[0., 0., output, wet],
            &mut left[..frames],
            &mut right[..frames],
        );
        if output == 0. {
            assert!(peak(&left[..frames], &right[..frames]) < 1e-6);
        }
        left.fill(0.);
        right.fill(0.);
        let mix = if wet == 0. { 1. } else { wet };
        host.render(&[0., 0., 1., mix], &mut left, &mut right);
        let returned = peak(&left[delay..], &right[delay..]);
        assert!(
            bounds.contains(&returned),
            "{name} at {} Hz, {frames} frames at {level} with mix {wet}, return {returned}",
            host.rate
        );
        assert!(peak(&left[896..], &right[896..]) < 1e-6);
    }

    host.reset();
    left.fill(256.);
    right.fill(-256.);
    host.render(&[1., 1., 0.5, 0.], &mut left, &mut right);
    assert!(
        left[..delay]
            .iter()
            .chain(&right[..delay])
            .all(|x| x.abs() < 1e-7)
    );
    assert!(left[delay..].iter().all(|x| (*x - 128.).abs() < 0.0001));
    assert!(right[delay..].iter().all(|x| (*x + 128.).abs() < 0.0001));
}

fn check_preamp(host: &mut Offline<'_>, controls: &[f32]) {
    host.reset();
    let mut left = [0.; 1024];
    let mut right = left;
    left[0] = f64::from(f32::MAX);
    right[0] = -left[0];
    host.render(controls, &mut left, &mut right);
    assert!(peak(&left, &right) > 0.01);
    for _ in 0..7 {
        left.fill(0.);
        right.fill(0.);
        host.render(controls, &mut left, &mut right);
    }
    let residual = peak(&left, &right);
    assert!(
        residual < 1e-6,
        "{} at {} Hz after extreme input, residual {residual}",
        host.desc.name,
        host.rate
    );
}

fn check_release(host: &mut Offline<'_>, parameter: usize, value: f32) {
    let mut controls = [0.75, 0.75, 1., 1.];
    controls[parameter] = value;
    // Compare against the same nonzero floor without the earlier constant.
    // A change in Gain also changes the output of the floor itself.
    let mut reopened = |input: f64| {
        host.reset();
        let mut left = [0.; 1024];
        let mut right = left;
        for block in 0..24 {
            let level = if block < 8 { input } else { 1e-7 };
            left.fill(level);
            right.fill(-level);
            host.render(&controls, &mut left, &mut right);
        }
        let mut up = controls;
        up[parameter] = 1.;
        left.fill(1e-7);
        right.fill(-1e-7);
        host.render(&up, &mut left, &mut right);
        [left, right]
    };
    let charged = reopened(0.5);
    let floor = reopened(1e-7);
    let difference = charged
        .iter()
        .flatten()
        .zip(floor.iter().flatten())
        .map(|(a, b)| (a - b).abs())
        .fold(0., f64::max);
    assert!(
        difference < 1e-6,
        "{} at {} Hz returned {difference} after raising control {parameter} from {value}",
        host.desc.name,
        host.rate
    );
}

fn check_tone(host: &mut Offline<'_>) {
    let name = host.desc.name;
    let controls = [1., 0.000175, 1., 1.];
    let mut left = [0.; 1024];
    let mut right = left;
    left[255] = f64::from(f32::MAX);
    right[255] = -left[255];
    host.reset();
    host.render(&controls, &mut left[..256], &mut right[..256]);
    for _ in 0..64 {
        left.fill(0.);
        right.fill(0.);
        host.render(&controls, &mut left, &mut right);
    }
    let tail = peak(&left, &right);
    assert!(
        tail < 1e-6,
        "{name} at {} Hz after 65,536 zeros: {tail}",
        host.rate
    );
    left.fill(0.);
    right.fill(0.);
    host.render(&[1.; 4], &mut left, &mut right);
    let reopened = peak(&left, &right);
    assert!(
        reopened < 1e-6,
        "{name} at {} Hz when Tone reopened: {reopened}",
        host.rate
    );
}

fn check_speaker(host: &mut Offline<'_>, controls: &[f32], sidebands_db: [f64; 2]) {
    // In 430 ms the 96,000 / 215 Hz tone completes 192 periods and the
    // original speaker cursor completes 320 laps at every host rate.
    // Compare both sidebands to the unmodified 96 kHz C++ output in dBc.
    let span = host.rate as usize * 43 / 100;
    let name = host.desc.name;
    let mut left: Vec<_> = (0..2 * span)
        .map(|i| 0.125 * (std::f64::consts::TAU * i as f64 * 192. / span as f64).sin())
        .collect();
    // Only the bass cabinet on the left uses this delay in CrickBass.
    let mut right = if name == "CrickBass" {
        vec![0.; left.len()]
    } else {
        left.clone()
    };
    host.reset();
    for (a, b) in left.chunks_mut(512).zip(right.chunks_mut(512)) {
        host.render(controls, a, b);
    }
    for (ch, samples) in [("left", left), ("right", right)] {
        let steady = &samples[span..];
        let main = amplitude(steady, 192);
        for (bin, expected) in [320 - 192, 320 + 192].into_iter().zip(sidebands_db) {
            let side = 20. * (amplitude(steady, bin) / main).log10();
            assert!(
                main > 0.001 && (side - expected).abs() < 1.,
                "{name} at {} Hz, {ch}, fundamental {main}, bin {bin}: {side} dBc, expected {expected}",
                host.rate
            );
        }
    }
}

#[test]
fn skew_amps_release_the_cabinet_tone_and_speaker_filters() {
    for (name, sidebands) in [
        ("BigAmp", Some([-54.4, -48.2])),
        ("MidAmp", Some([-52.3, -47.7])),
        ("LilAmp", None),
    ] {
        check_rates(name, &[44100., 96000., 192000.], |host| {
            check_cabinet(host);
            check_tone(host);
            if let Some(expected) = sidebands {
                check_speaker(host, &[0.5, 0.5, 1., 1.], expected);
            }
            check_release(host, 1, 0.00035);
            match name {
                "BigAmp" => check_release(host, 2, 0.003),
                "MidAmp" => check_release(host, 2, 0.00052),
                _ => {}
            }
        });
    }
}

#[test]
fn valve_amps_release_the_cabinet_gain_and_speaker_filters() {
    for (name, gain, sidebands, low_drive) in [
        ("FireAmp", 0.003, [-39.2, -57.1], [-52.9, -58.2]),
        ("LeadAmp", 0.002, [-48.1, -54.3], [-57.7, -66.9]),
    ] {
        check_rates(name, &[44100., 96000., 192000.], |host| {
            check_cabinet(host);
            check_speaker(host, &[0.5, 0.5, 1., 1.], sidebands);
            if host.rate == 192_000. {
                check_speaker(host, &[0.1, 0.65, 0.5, 1.], low_drive);
            }
            check_release(host, 0, gain);
            check_release(host, 2, 0.003);
            if name == "LeadAmp" {
                check_preamp(host, &[1.; 4]);
            }
        });
    }
}

#[test]
fn grind_amp_releases_the_preamp_and_cabinet_after_overload() {
    check_rates("GrindAmp", &[44100., 96000., 192000.], |host| {
        check_cabinet(host);
        check_preamp(host, &[0.5, 0.5, 0.8, 1.]);
    });
}

#[test]
fn crick_bass_releases_the_preamp_after_overload() {
    check_rates("CrickBass", &[44100., 96000., 192000.], |host| {
        check_preamp(host, &[1.; 2]);
        check_speaker(host, &[0.5; 2], [-41.4, -50.2]);
    });
}
