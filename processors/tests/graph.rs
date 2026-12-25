//! All linked processors, through the same interface available to a consumer.
use airwindows_processors::{
    Controls::{Independent, Shared},
    Entry, Error, Mode, entries,
};

fn defaults(entry: &Entry) -> Vec<f32> {
    entry
        .descriptor()
        .params
        .iter()
        .map(|p| p.default)
        .collect()
}

fn signal(i: usize) -> [f64; 2] {
    match i % 17 {
        0 => [-0., 0.],
        1 => [1e-60, -1e-60],
        _ => [
            ((i * 37 + 41) % 167) as f64 / 181. - 0.4,
            ((i * 7 + 15) % 73) as f64 / 99. - 0.5,
        ],
    }
}

#[test]
fn clean_reset_splits_and_render_storage_match_at_native_and_graph_rates() -> Result<(), Error> {
    for entry in entries() {
        let d = entry.descriptor();
        let name = d.name;
        let range = entry.rates(Mode::Clean)?;
        assert_eq!(*range.end(), 192_000.);
        let mode = Mode::Seeded(0x82f7_3625);
        let mode = match entry.rates(mode) {
            Ok(supported) => {
                assert_eq!(supported, range);
                mode
            }
            Err(Error::SeedUnavailable) => {
                assert_eq!(
                    entry.prepare(44_100., mode).unwrap_err(),
                    Error::SeedUnavailable,
                    "{name}"
                );
                Mode::Clean
            }
            Err(other) => return Err(other),
        };
        let params = defaults(entry);
        let changed = vec![0.61; params.len()];
        for rate in [8000.1, 47_952.048, 192_000.] {
            if !range.contains(&rate) {
                assert_eq!(
                    entry.prepare(rate, mode).unwrap_err(),
                    Error::UnsupportedRate,
                    "{name}"
                );
                continue;
            }
            let mut processor = entry.prepare(rate, mode)?;
            let initial = processor.latency_frames();
            if entry.activation_rate(rate, mode)? != rate {
                assert_eq!(entry.activation_rate(rate, mode)?, 44100., "{name}");
                let inner = f64::from(d.latency_at(44_100.));
                assert_eq!(
                    initial,
                    47 + (inner * rate / 44_100.).ceil() as u32,
                    "{name}"
                );
            } else {
                assert_eq!(initial, d.latency_at(rate), "{name}");
            }

            let input: [_; 127] = std::array::from_fn(signal);
            let mut l = input.map(|x| x[0]);
            let mut r = input.map(|x| x[1]);
            let activity = allocation_counter::measure(|| {
                processor
                    .process(Shared(&params), &mut l[..53], &mut r[..53])
                    .expect("defaults");
                processor
                    .process(Shared(&changed), &mut l[53..], &mut r[53..])
                    .expect("edited controls");
                processor.reset();
            });
            assert_eq!(
                activity,
                allocation_counter::AllocationInfo::default(),
                "{name} at {rate}"
            );
            assert_eq!(processor.latency_frames(), initial, "{name}");
            processor.process(Shared(&changed), &mut [], &mut [])?;
            for (i, x) in input.into_iter().enumerate() {
                let controls = if i < 53 { &params } else { &changed };
                let actual = processor.process_frame(x, Shared(controls))?;
                assert!(actual.iter().all(|x| x.is_finite()), "{name} at {rate}");
                assert_eq!(
                    actual.map(f64::to_bits),
                    [l[i], r[i]].map(f64::to_bits),
                    "{name} at {rate} frame {i}"
                );
            }
        }
    }
    Ok(())
}

#[test]
fn each_mono_processor_follows_both_control_streams_independently() -> Result<(), Error> {
    for entry in entries() {
        let d = entry.descriptor();
        let mut controls = vec![[0.2, 0.8]; d.params.len()];
        let supported = entry.supports_independent(Mode::Clean);
        assert_eq!(
            supported,
            d.mono || matches!(d.name, "PurestDrive" | "SampleUndelay"),
            "{}",
            d.name
        );
        if !supported {
            let mut p = entry.prepare(44_100., Mode::Clean)?;
            assert_eq!(
                p.process_frame([0.; 2], Independent(&controls)),
                Err(Error::IndependentUnavailable),
                "{}",
                d.name
            );
            continue;
        }
        for rate in [11025., 48000.] {
            if !entry.rates(Mode::Clean)?.contains(&rate) {
                continue;
            }
            let mut both = entry.prepare(rate, Mode::Clean)?;
            let mut left = entry.prepare(rate, Mode::Clean)?;
            let mut right = entry.prepare(rate, Mode::Clean)?;
            let mut a = vec![0.; controls.len()];
            let mut b = a.clone();
            for i in 0..331 {
                for (j, c) in controls.iter_mut().enumerate() {
                    a[j] = ((i * 7 + j) % 13) as f32 / 12.;
                    b[j] = ((i + j * 3) % 11) as f32 / 10.;
                    *c = [a[j], b[j]];
                }
                let frame = signal(i);
                let out = both.process_frame(frame, Independent(&controls))?;
                let l = left.process_frame([frame[0], 0.], Shared(&a))?[0];
                let r = right.process_frame([0., frame[1]], Shared(&b))?[1];
                assert_eq!(
                    out.map(f64::to_bits),
                    [l, r].map(f64::to_bits),
                    "{} at {rate} frame {i}",
                    d.name
                );
            }
        }
    }
    Ok(())
}

#[test]
fn every_advertised_dry_setting_preserves_input_bits_at_the_reported_delay() -> Result<(), Error> {
    for entry in entries() {
        let Some((index, value)) = entry.dry_setting() else {
            continue;
        };
        let d = entry.descriptor();
        for rate in [8000., 44_100., 47_952.048] {
            if !entry.rates(Mode::Clean)?.contains(&rate) {
                continue;
            }
            let mut processor = entry.prepare(rate, Mode::Clean)?;
            let delay = processor.latency_frames() as usize;
            let mut params = defaults(entry);
            for edited in [false, true] {
                processor.reset();
                let dry = |i: usize| !edited || i % 5 < 2;
                for i in 0..delay + 103 {
                    params[index] = if dry(i) { value } else { 0.83 };
                    let frame = processor.process_frame(signal(i), Shared(&params))?;
                    if i >= delay && dry(i - delay) {
                        assert_eq!(
                            frame.map(f64::to_bits),
                            signal(i - delay).map(f64::to_bits),
                            "{} at {rate} frame {i}",
                            d.name
                        );
                    } else if !edited {
                        assert_eq!(frame, [0.; 2], "{} at {rate} preroll {i}", d.name);
                    }
                }
            }
        }
    }
    Ok(())
}

#[test]
fn independent_designs_use_the_graph_clock_without_a_conversion_delay() -> Result<(), Error> {
    let designs = include_str!("../../validation/design-rates.csv");
    for entry in entries() {
        let name = entry.descriptor().name;
        let independent = designs.lines().any(|line| {
            line.split_once(",,Independent,")
                .is_some_and(|(id, _)| id == name)
        });
        let native = entry.activation_rate(8000., Mode::Clean) == Ok(8000.);
        assert_eq!(
            native,
            independent || matches!(name, "PurestDrive" | "ToTape6"),
            "{name}"
        );
        if independent {
            assert_eq!(
                entry.prepare(8000., Mode::Clean)?.latency_frames(),
                0,
                "{name}"
            );
        }
    }
    Ok(())
}

// A correctly delayed override would still be wrong for a difference
// monitor or a mix placed before output gain. Check the unmodified kernel.
#[test]
fn dry_controls_really_select_unprocessed_audio_in_the_plugin() -> Result<(), Error> {
    for entry in entries() {
        let Some((index, value)) = entry.dry_setting() else {
            continue;
        };
        let d = entry.descriptor();
        let mut controls = vec![0.61; d.params.len()];
        controls[index] = value;
        let mut p = entry.prepare(44100., Mode::Plugin)?;
        let delay = p.latency_frames() as usize;
        let n = delay + 128;
        let mut l: Vec<_> = (0..n).map(|i| signal(i)[0]).collect();
        let mut r: Vec<_> = (0..n).map(|i| signal(i)[1]).collect();
        p.process(Shared(&controls), &mut l, &mut r)?;
        for i in 0..128 {
            let [a, b] = signal(i);
            let [x, y] = [l[delay + i], r[delay + i]];
            // Some plug-ins dither or round to single precision on both paths.
            assert!(
                (x - a).abs().max((y - b).abs()) < 2e-7,
                "{} at {}: {x} vs {a}, {y} vs {b}",
                d.name,
                i
            );
        }
    }
    Ok(())
}
