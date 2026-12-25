//! Plan compensation using only the public graph interface.
use airwindows_processors::{
    Controls::{self, Independent, Shared},
    Entry, Error, Mode, Processor, entries,
};

fn predict(entry: &Entry, rate: f64, mode: Mode, controls: Controls<'_>) -> Result<u32, Error> {
    let mut result = None;
    let activity = allocation_counter::measure(|| {
        result = Some(entry.configured_latency_frames(rate, mode, controls));
    });
    assert_eq!(activity, allocation_counter::AllocationInfo::default());
    result.expect("measured prediction")
}

fn check_call(
    entry: &Entry,
    rate: f64,
    mode: Mode,
    processor: &mut Processor,
    controls: Controls<'_>,
) {
    let predicted = predict(entry, rate, mode, controls);
    let actual = processor
        .process_frame([0.; 2], controls)
        .map(|_| processor.latency_frames());
    assert_eq!(
        predicted,
        actual,
        "{} at {rate} {mode:?} {controls:?}",
        entry.descriptor().name
    );
}

#[test]
fn preflight_matches_preparation_and_rendering() -> Result<(), Error> {
    for entry in entries() {
        let d = entry.descriptor();
        let mut params: Vec<_> = d.params.iter().map(|p| p.default).collect();
        let pairs = vec![[0.2, 0.8]; params.len()];
        for mode in [Mode::Clean, Mode::Plugin, Mode::Seeded(42)] {
            for rate in [
                8000., 32_000.125, 44_100., 44_107., 48_000., 96_000., 192_000.,
            ] {
                let prepared = entry.prepare(rate, mode);
                let expected = prepared
                    .as_ref()
                    .map(Processor::latency_frames)
                    .map_err(|e| *e);
                let activity = allocation_counter::measure(|| {
                    assert_eq!(
                        entry.latency_frames(rate, mode),
                        expected,
                        "{} at {rate} {mode:?}",
                        d.name
                    );
                });
                assert_eq!(activity, allocation_counter::AllocationInfo::default());
                assert_eq!(
                    predict(entry, rate, mode, Shared(&params)),
                    expected,
                    "{} at {rate} {mode:?}",
                    d.name
                );
                let Ok(mut processor) = prepared else {
                    continue;
                };
                check_call(entry, rate, mode, &mut processor, Shared(&params));
                check_call(entry, rate, mode, &mut processor, Independent(&pairs));
                if let Some(i) = d.setup_parameter() {
                    for choice in 0..=d.menu_steps(i) {
                        params[i] = d.menu_value(i, choice).expect("setup menu value") as f32;
                        check_call(entry, rate, mode, &mut processor, Shared(&params));
                    }
                    for setting in [-1., 2., f32::NAN] {
                        params[i] = setting;
                        check_call(entry, rate, mode, &mut processor, Shared(&params));
                    }
                    params[i] = d.params[i].default;
                    processor.reset();
                    assert_eq!(processor.latency_frames(), expected?);
                }
            }
        }
    }
    Ok(())
}

#[cfg(any(feature = "all", feature = "purest_drive"))]
#[test]
fn malformed_controls_and_rates() -> Result<(), Error> {
    let entry = airwindows_processors::find("PurestDrive").expect("linked");
    let mode = Mode::Clean;
    for rate in [f64::NAN, f64::INFINITY, 7999., 192_001.] {
        assert_eq!(
            entry.latency_frames(rate, mode),
            Err(Error::UnsupportedRate)
        );
        assert_eq!(
            predict(entry, rate, mode, Shared(&[0.])),
            Err(Error::UnsupportedRate)
        );
    }
    let mut processor = entry.prepare(48000., mode)?;
    for controls in [
        Shared(&[]),
        Independent(&[]),
        Shared(&[f32::INFINITY]),
        Independent(&[[0., f32::NAN]]),
    ] {
        check_call(entry, 48000., mode, &mut processor, controls);
    }
    Ok(())
}
