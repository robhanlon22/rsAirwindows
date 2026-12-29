//! Public API conformance for the linked catalog, including partial builds.
use airwindows_processors::{Controls, Error, Mode, entries, find};

#[test]
fn catalog_order_and_cargo_features_match_the_native_modules() {
    let manifest = include_str!("../Cargo.toml");
    let features: Vec<_> = manifest
        .split_once("[features]")
        .expect("processor features")
        .1
        .lines()
        .filter_map(|line| line.strip_suffix(" = []"))
        .filter(|&name| name != "all")
        .collect();
    let mut modules: Vec<_> = airwindows_catalog::entries().map(|e| e.module).collect();
    modules.sort_unstable();
    assert_eq!(features, modules);

    let linked: Vec<_> = entries().map(|entry| entry.descriptor().name).collect();
    let expected: Vec<_> = airwindows_catalog::entries()
        .filter(|e| cfg!(feature = "all") || linked.contains(&e.metadata.name))
        .map(|e| e.metadata.name)
        .collect();
    assert_eq!(linked, expected);
    assert!(find("not-in-the-catalog").is_none());
}

#[test]
fn every_linked_processor_matches_its_native_kernel_and_replays() -> Result<(), Error> {
    let rate = 48_000.;
    for entry in entries() {
        let desc = entry.descriptor();
        let name = desc.name;
        assert_eq!(
            find(&desc.plugin_name())
                .expect("prefixed name")
                .descriptor()
                .key,
            desc.key
        );
        let mut processor = entry.prepare(rate, Mode::Plugin)?;
        let mut reference = (desc.activate)(rate);
        let params: Vec<_> = desc.params.iter().map(|p| p.default).collect();
        assert_eq!(processor.latency_frames(), desc.latency_at(rate), "{name}");
        assert_eq!(
            entry.prepare(32_000., Mode::Plugin).unwrap_err(),
            Error::UnsupportedRate
        );
        assert_eq!(
            processor.process_frame([0.; 2], Controls::Independent(&[])),
            Err(Error::IndependentUnavailable)
        );
        let mut left = [0.125; 79];
        let right = [-0.25; 79];
        left[0] = 0.75;
        let (mut a, mut b) = (left, right);
        reference.process(rate, &params, &mut a[..1], &mut b[..1]);
        reference.process(rate, &params, &mut a[1..], &mut b[1..]);
        for _ in 0..2 {
            let (mut l, mut r) = (left, right);
            [l[0], r[0]] = processor.process_frame([l[0], r[0]], Controls::Shared(&params))?;
            processor.process(Controls::Shared(&params), &mut l[1..], &mut r[1..])?;
            assert_eq!(l.map(f64::to_bits), a.map(f64::to_bits), "left {name}");
            assert_eq!(r.map(f64::to_bits), b.map(f64::to_bits), "right {name}");
            processor.reset();
        }
    }
    Ok(())
}

#[cfg(any(feature = "all", feature = "meltdown"))]
#[test]
fn meltdown_scans_plugin_buffers_and_clean_frames() -> Result<(), Error> {
    let entry = find("Meltdown").expect("Meltdown linked");
    for (mode, expected) in [
        (Mode::Plugin, [0.21875, 0.1875, 0.15625, 1.]),
        (Mode::Clean, [1.; 4]),
    ] {
        let mut processor = entry.prepare(48_000., mode)?;
        assert_eq!(processor.latency_frames(), 0);
        for _ in 0..2 {
            let mut l = [0.25, 0.25, 0.25, 2.];
            let mut r = l.map(|x| -x);
            processor.process(Controls::Shared(&[1.]), &mut l, &mut r)?;
            assert_eq!(l, expected);
            assert_eq!(r, expected.map(|x| -x));
            processor.reset();
        }
    }
    Ok(())
}

#[cfg(any(feature = "all", feature = "madoggy"))]
#[test]
fn setup_control_changes_latency_in_both_modes() -> Result<(), Error> {
    let entry = find("Madoggy").expect("Madoggy linked");
    assert_eq!(
        entry.prepare(32_000., Mode::Clean).unwrap_err(),
        Error::UnsupportedRate
    );
    for mode in [Mode::Plugin, Mode::Clean] {
        let mut processor = entry.prepare(48_000., mode)?;
        let initial = processor.latency_frames();
        for setting in [0., 1.] {
            processor.process_frame([0.; 2], Controls::Shared(&[0.5, 1., setting, 1.]))?;
            let delay = entry.descriptor().configured_latency(48_000., |_| setting);
            assert_ne!(delay, initial);
            assert_eq!(processor.latency_frames(), delay);
        }
        processor.reset();
        assert_eq!(processor.latency_frames(), initial);
    }
    Ok(())
}

#[test]
fn clean_defaults_retain_the_transfer_of_the_original_kernel() -> Result<(), Error> {
    let rate = 44_100.;
    for entry in entries() {
        let d = entry.descriptor();
        let params: Vec<_> = d.params.iter().map(|p| p.default).collect();
        let mut reference = (d.activate)(rate);
        let mut clean = entry.prepare(rate, Mode::Clean)?;
        for i in 0..512 {
            // Stay above the input guards. One-frame calls give the same
            // block time base to both paths. Some kernels dither to float
            // even in their double callback or process legacy residue.
            let input = [
                f64::from((i * 37 + 41) % 167) / 321. - 0.234,
                f64::from((i * 57 + 11) % 209) / 367. - 0.289,
            ];
            let (mut left, mut right) = ([input[0]], [input[1]]);
            reference.process(rate, &params, &mut left, &mut right);
            let [a, b] = clean.process_frame(input, Controls::Shared(&params))?;
            assert!(
                (a - left[0]).abs() < 2e-7 && (b - right[0]).abs() < 2e-7,
                "{} at frame {i}",
                d.name
            );
        }
    }
    Ok(())
}
