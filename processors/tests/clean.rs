//! Graph-level tests using only the consumer API.
#![cfg(any(feature = "all", all(feature = "to_tape6", feature = "purest_drive")))]

use airwindows_processors::{
    Controls::{Independent, Shared},
    Entry, Error, Mode, find,
};

const RATES: [f64; 12] = [
    8000., 8000.1, 11_025., 16_003., 22_050., 32_000., 44_099., 44_100., 47_952.048, 48_000.,
    96_000., 192_000.,
];

fn tape() -> &'static Entry {
    find("ToTape6").expect("ToTape6 linked")
}

fn drive() -> &'static Entry {
    find("PurestDrive").expect("PurestDrive linked")
}

#[test]
fn policy_errors_and_malformed_calls_are_atomic() -> Result<(), Error> {
    assert_eq!(drive().rates(Mode::Seeded(1)), Err(Error::SeedUnavailable));
    assert_eq!(tape().rates(Mode::Seeded(7))?, 8000.0..=192000.);
    assert!(drive().supports_independent(Mode::Clean));
    assert!(!drive().supports_independent(Mode::Plugin));
    for entry in [drive(), tape()] {
        for rate in [f64::NAN, f64::INFINITY, -1., 7999.99, 192_000.1] {
            assert_eq!(
                entry.prepare(rate, Mode::Clean).unwrap_err(),
                Error::UnsupportedRate
            );
        }
    }

    let mut t = tape().prepare(44_100., Mode::Clean)?;
    assert_eq!(
        t.process_frame([1.; 2], Independent(&[[0.; 2]; 6])),
        Err(Error::IndependentUnavailable)
    );
    let mut d = drive().prepare(44_100., Mode::Clean)?;
    let (mut l, mut r) = ([0.8], [-0.7]);
    assert_eq!(
        d.process(Shared(&[]), &mut l, &mut r),
        Err(Error::ControlCount {
            expected: 1,
            actual: 0
        })
    );
    assert_eq!(
        d.process(Shared(&[1.]), &mut l, &mut []),
        Err(Error::ChannelLengths)
    );
    assert_eq!(
        d.process(Independent(&[[1., f32::NAN]]), &mut l, &mut r),
        Err(Error::NonFiniteControl)
    );
    assert_eq!((l, r), ([0.8], [-0.7]));
    let clean = d.process_frame([l[0], r[0]], Shared(&[1.]))?;
    d.reset();
    assert_eq!(
        d.process_frame([f64::INFINITY, f64::NAN], Shared(&[1.]))?,
        [0.; 2]
    );
    assert_eq!(d.process_frame([l[0], r[0]], Shared(&[1.]))?, clean);
    Ok(())
}

#[test]
fn channel_automation_follows_the_physical_lag_even_below_one_frame() -> Result<(), Error> {
    for rate in RATES {
        let mut d = drive().prepare(rate, Mode::Clean)?;
        assert_eq!(d.latency_frames(), 0);
        // The interpolator reproduces a linear ramp of shaped values exactly.
        // Use asymmetric ramps so swapping or sharing either history fails.
        for n in 0..64 {
            let t = f64::from(n);
            let shape = |time: f64| [0.1 + 0.01 * time, -0.8 + 0.006 * time];
            let x = shape(t).map(f64::asin);
            let amounts = [(n % 5) as f32 * 0.25, if n % 3 == 0 { -1. } else { 2. }];
            let y = d.process_frame(x, Independent(&[amounts]))?;
            if n >= 6 {
                let prior = shape(t - rate / 44_100.);
                for c in 0..2 {
                    let w =
                        (shape(t)[c] + prior[c]).abs() * 0.5 * f64::from(amounts[c].clamp(0., 1.));
                    let expected = x[c] + w * (shape(t)[c] - x[c]);
                    assert!(
                        (expected - y[c]).abs() < 5e-16,
                        "{rate} Hz, frame {n}, channel {c}"
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
fn silence_does_not_excite_history_or_gate_a_tape_tail() -> Result<(), Error> {
    for rate in RATES {
        let mut t = tape().prepare(rate, Mode::Seeded(0))?;
        let mut d = drive().prepare(rate, Mode::Clean)?;
        let p = Shared(&[1., 0.5, 1., 0., 1., 1.]);
        for _ in 0..300 {
            assert_eq!(t.process_frame([0.; 2], p)?, [0.; 2]);
            assert_eq!(
                d.process_frame([0.; 2], Independent(&[[1., 0.3]]))?,
                [0.; 2]
            );
        }
        t.process_frame([0.2, 0.], p)?;
        let mut tail: f64 = 0.;
        for i in 1..=600 {
            let [l, r] = t.process_frame([0.; 2], p)?;
            assert_eq!(r, 0.);
            assert!(l.is_finite());
            if i > t.latency_frames() + 240 {
                tail = tail.max(l.abs());
            }
        }
        assert!(tail > 1e-9, "lost tail at {rate} Hz");
    }
    Ok(())
}

#[test]
fn dry_is_bit_exact_and_mix_travels_with_its_frame() -> Result<(), Error> {
    for rate in RATES {
        let mut t = tape().prepare(rate, Mode::Clean)?;
        let mut wet = tape().prepare(rate, Mode::Clean)?;
        let latency = t.latency_frames() as usize;
        assert_eq!(
            latency,
            if rate == 44100. {
                0
            } else {
                2 * (24. * rate / 44100.).ceil().max(24.) as usize - 1
            }
        );
        let input = |i: usize| {
            [
                [-0.0, 0.5 + f64::EPSILON],
                [2.7, -3.],
                [1e-100, -1e-125],
                [-0.125, 0.375],
            ][i % 4]
        };
        let mix = |i: usize| if i % 7 == 3 { 1. } else { 0. };
        for i in 0..850 {
            let out = t.process_frame(input(i), Shared(&[1., 1., 1., 1., 1., mix(i)]))?;
            let full = wet.process_frame(input(i), Shared(&[1.; 6]))?;
            let expected = match i.checked_sub(latency) {
                Some(j) if mix(j) == 0. => input(j),
                Some(_) => full,
                None => [0.; 2],
            };
            assert_eq!(
                out.map(f64::to_bits),
                expected.map(f64::to_bits),
                "{rate} Hz, frame {i}"
            );
        }
    }
    Ok(())
}

#[test]
fn linked_flutter_replays_across_splits_and_diverges_after_the_first_wrap() -> Result<(), Error> {
    let settings = Shared(&[0.5, 0.8, 0.3, 1., 0.5, 1.]);
    for rate in [8000., 44100., 47952.048, 192000.] {
        let samples = (rate * 0.1) as usize;
        let input: Vec<_> = (0..samples)
            .map(|i| (i as f64 * 0.059).sin() * 0.35)
            .collect();
        let mut t = tape().prepare(rate, Mode::Seeded(37))?;
        let mut other = tape().prepare(rate, Mode::Seeded(38))?;
        let (mut left, mut right) = (input.clone(), input.clone());
        t.process(settings, &mut left, &mut right)?;
        assert_eq!(left, right);
        t.reset();
        let (mut a, mut b) = (input.clone(), input.clone());
        let mut start = 0;
        for step in [1, 3, 97, 256, 13].into_iter().cycle() {
            let end = (start + step).min(samples);
            t.process(settings, &mut [], &mut [])?;
            t.process(settings, &mut a[start..end], &mut b[start..end])?;
            start = end;
            if end == samples {
                break;
            }
        }
        assert_eq!(left, a);
        assert_eq!(right, b);
        let mut first_change = None;
        for (i, &x) in input.iter().enumerate() {
            let [l, r] = other.process_frame([x; 2], settings)?;
            assert_eq!(l, r);
            if l != left[i] {
                first_change.get_or_insert(i);
            }
        }
        let time = first_change.expect("seed affects flutter") as f64 / rate;
        assert!(
            (0.058..0.07).contains(&time),
            "first seed change at {time} s for {rate} Hz"
        );
    }
    Ok(())
}

#[test]
fn held_settings_match_the_double_kernel_away_from_the_noise_floor() -> Result<(), Error> {
    for (entry, controls) in [
        (drive(), &[0.77][..]),
        (tape(), &[0.44, 0.65, 0.3, 1., 0.5, 0.9][..]),
    ] {
        for rate in [44100., 48000., 88200., 96000., 192000.] {
            let mut clean = entry.prepare(rate, Mode::Clean)?;
            let mut plugin = entry.prepare(rate, Mode::Plugin)?;
            let mut l = [0.12; 257];
            let mut r = [-0.3; 257];
            l[3] = 0.8;
            r[37] = -0.17;
            let (mut a, mut b) = (l, r);
            clean.process(Shared(controls), &mut l, &mut r)?;
            plugin.process(Shared(controls), &mut a, &mut b)?;
            for (x, y) in l.into_iter().zip(a).chain(r.into_iter().zip(b)) {
                assert!(
                    (x - y).abs() < 1e-13,
                    "{} at {rate} Hz, {x} vs {y}",
                    entry.descriptor().name
                );
            }
        }
    }
    Ok(())
}

#[test]
fn render_and_reset_do_not_allocate() -> Result<(), Error> {
    for rate in RATES {
        let mut d = drive().prepare(rate, Mode::Clean)?;
        let mut t = tape().prepare(rate, Mode::Seeded(1))?;
        let activity = allocation_counter::measure(|| {
            for _ in 0..2 {
                let mut left = [0.125; 300];
                let mut right = [-0.25; 300];
                t.process(Shared(&[0.5; 6]), &mut left, &mut right)
                    .expect("valid block");
                d.process(Independent(&[[0., 0.7]]), &mut left, &mut right)
                    .expect("valid block");
                t.reset();
                d.reset();
            }
        });
        assert_eq!(activity, allocation_counter::AllocationInfo::default());
    }
    Ok(())
}

#[test]
fn one_frame_calls_match_blocks_across_edits_and_reset() -> Result<(), Error> {
    for rate in [8000.1, 44_100., 48_000., 192_000.] {
        for (entry, mode) in [(tape(), Mode::Seeded(9)), (drive(), Mode::Clean)] {
            let mut processor = entry.prepare(rate, mode)?;
            let mut result = Vec::new();
            for per_frame in [false, true] {
                let mut offset = 0;
                for (n, len) in [1, 23, 1, 32, 127, 3, 257, 1, 511].into_iter().enumerate() {
                    let amount = (n % 4) as f32 / 3.;
                    let knobs = [amount, 1. - amount, 0.9, amount, 0.5, amount];
                    let depth = [[amount, 1. - amount]];
                    let controls = match mode {
                        Mode::Clean => Independent(&depth),
                        _ => Shared(&knobs),
                    };
                    if per_frame {
                        for i in 0..len {
                            let out = processor.process_frame([0.372, -0.19], controls)?;
                            assert_eq!(
                                out,
                                result[offset + i],
                                "{} at {rate} Hz",
                                entry.descriptor().name
                            );
                        }
                    } else {
                        let (mut left, mut right) = (vec![0.372; len], vec![-0.19; len]);
                        processor.process(controls, &mut left, &mut right)?;
                        result.extend(left.into_iter().zip(right).map(|(l, r)| [l, r]));
                    }
                    offset += len;
                }
                processor.reset();
            }
        }
    }
    Ok(())
}
