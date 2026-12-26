//! Check metadata without loading native processors.
#![forbid(unsafe_code)]
use airwindows_catalog::{CATALOG, entries};
use std::collections::HashSet;

#[test]
fn plugin_names_are_unambiguous_with_and_without_the_prefix() {
    let mut names = HashSet::new();
    for d in CATALOG {
        let plugin = d.plugin_name();
        assert_eq!(plugin, format!("rs{}", d.name));
        assert!(d.matches_name(d.name) && d.matches_name(&plugin));
        assert!(names.insert(d.name.to_owned()), "{}", d.name);
        assert!(names.insert(plugin), "{}", d.name);
    }
}

#[test]
fn crate_directories_match_the_packaged_effects_in_order() {
    assert_eq!(entries().len(), CATALOG.len());
    for entry in entries() {
        let module = entry.module;
        assert_eq!(
            module.replace('_', ""),
            entry.metadata.name.to_ascii_lowercase(),
            "{module}"
        );
    }
}

#[test]
fn every_plugin_crate_is_registered() -> std::io::Result<()> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../plugins");
    let mut expected: HashSet<_> = entries().map(|entry| entry.module).collect();
    for entry in std::fs::read_dir(root)? {
        let dir = entry?.path();
        if dir.join("Cargo.toml").is_file() {
            let name = dir
                .file_name()
                .and_then(|n| n.to_str())
                .expect("valid effect directory name");
            assert!(expected.remove(name), "unregistered effect crate {name}");
        }
    }
    assert!(expected.is_empty(), "missing effect crates: {expected:?}");
    Ok(())
}

#[test]
fn catalog_is_complete() {
    let mut ids = HashSet::new();
    let mut keys = HashSet::new();
    // The same manufacturer also ships Meter and Consolidated. Reserve
    // their AUv2 and AUv3 subtypes alongside this suite's identifiers.
    let mut subtypes = HashSet::from([*b"EOMK", *b"EOM3", *b"Z3OG", *b"Z3O3"]);
    let mut names = HashSet::new();
    let upstream: HashSet<_> = CATALOG
        .iter()
        .filter(|d| d.parent.is_none())
        .map(|d| d.name)
        .collect();
    assert_eq!(upstream.len(), 565);
    let variants: HashSet<_> = CATALOG
        .iter()
        .filter_map(|d| {
            let parent = d.parent?;
            assert!(upstream.contains(parent), "missing parent of {}", d.name);
            Some((d.name, parent))
        })
        .collect();
    assert_eq!(
        variants,
        HashSet::from([
            ("ClipOnly3Mod", "ClipOnly3"),
            ("Madoggy", "Mackity"),
            ("Slew4Mod", "Slew4"),
        ])
    );
    assert_eq!(CATALOG.iter().filter(|d| d.mono).count(), 24);
    for d in CATALOG {
        assert_eq!(d.id(), format!("rsAirwindows.{}", d.name));
        assert!(
            ids.insert(d.id().to_ascii_lowercase()) && names.insert(d.name),
            "{}",
            d.name
        );
        assert!(keys.insert(d.key), "duplicate binary key for {}", d.name);
        for subtype in [d.au_subtype(), d.auv3_subtype()] {
            assert!(
                subtypes.insert(subtype),
                "duplicate AU subtype for {}",
                d.name
            );
            assert!(subtype.iter().all(u8::is_ascii_alphanumeric));
        }
        assert!(d.params.len() <= airwindows_catalog::MAX_PARAMETERS);
        for p in d.params {
            assert!(
                !p.name.is_empty() && (0.0..=1.0).contains(&p.default),
                "{} {:?}",
                d.name,
                p.name
            );
        }
    }
}

#[test]
fn configured_latency_stays_within_the_reserved_history() {
    for d in CATALOG {
        for rate in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
            let default = d.latency_at(rate);
            let capacity = d.max_latency_at(rate);
            assert!(default <= capacity);
            if let Some(index) = d.setup_parameter() {
                assert_eq!(d.configured_latency(rate, |_| f32::NAN), default);
                let steps = d.menu_steps(index);
                assert!(steps > 0);
                let choices = (0..=steps).map(|choice| {
                    d.menu_value(index, choice).expect("reachable setup choice") as f32
                });
                let normalized = (-1..=steps as i32 + 1).map(|i| i as f32 / steps as f32);
                let delays = choices
                    .chain(normalized)
                    .map(|x| d.configured_latency(rate, |_| x));
                assert_eq!(delays.max(), Some(capacity));
            } else {
                assert_eq!(default, d.configured_latency(rate, |_| unreachable!()));
            }
        }
    }
}
