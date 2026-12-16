//! Checks compiled into each effect's own unit-test executable. These never
//! introduce a dependency between processor crates.
use crate::{
    RATES,
    schedule::{Case, location},
};
use airwindows_dsp::Descriptor;
use airwindows_host::{MAX_FRAMES, Vst3};
use std::io;
use std::path::PathBuf;

/// Run the callback and reset under the calling test's counting allocator.
pub fn check_storage(desc: &Descriptor, measure: impl FnOnce(&mut dyn FnMut())) {
    let mut effect = (desc.create)();
    let mut params: Vec<_> = desc.params.iter().map(|p| p.default).collect();
    // The first callback counts too. An isolated free is also a violation.
    let params = params.as_mut_slice();
    measure(&mut || {
        for value in [1.0, 0.0, 0.5] {
            effect.process(48_000.0, params, &mut [0.25; 257], &mut [-0.5; 257]);
            params.fill(value);
            effect.process_f32(48_000.0, params, &mut [0.5; 17], &mut [-0.25; 17]);
        }
        effect.reset();
        // Sample-accurate automation can leave just one frame between
        // updates. Include every menu choice, even narrow custom bins.
        for i in 0..params.len() {
            for choice in 0..=desc.menu_steps(i) {
                if let Some(x) = desc.menu_value(i, choice) {
                    params[i] = x as f32;
                    effect.process(192_000.0, params, &mut [0.125], &mut [-0.25]);
                }
            }
        }
        for value in [1.0, 0.0, 1.0] {
            params.fill(value);
            effect.process_f32(192_000.0, params, &mut [0.25], &mut [-0.5]);
        }
        effect.reset();
    });
}

fn bundle_directory(format: &str) -> PathBuf {
    std::env::var_os("RSAIRWINDOWS_BUNDLES")
        .map_or_else(
            || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../dist"),
            PathBuf::from,
        )
        .join(format)
}

fn expected(case: &Case<'_>, desc: &Descriptor) -> io::Result<Vec<u8>> {
    let mut kernel = (desc.create)();
    let run = |effect: &mut dyn airwindows_dsp::Effect| {
        case.measure(|rate, controls, left, right| {
            if case.single {
                effect.process_f32(rate, controls, left, right);
            } else {
                effect.process(rate, controls, left, right);
            }
            // The adapters emit positive zero for either sign of zero
            // and for subnormal output in the selected host format.
            // Keep nonfinite results visible to the schedule's check.
            for sample in left.iter_mut().chain(right) {
                if *sample == 0.0
                    || if case.single {
                        (*sample as f32).is_subnormal()
                    } else {
                        sample.is_subnormal()
                    }
                {
                    *sample = 0.0;
                }
            }
            Ok(desc.configured_latency(rate, |i| controls[i]))
        })
        .map(|(audio, _)| audio)
    };
    let fresh = run(&mut *kernel)?;
    kernel.reset();
    compare(case, &fresh, &run(&mut *kernel)?, "kernel reset")?;
    Ok(fresh)
}

fn compare(case: &Case<'_>, expected: &[u8], actual: &[u8], stage: &str) -> io::Result<()> {
    if expected.len() != actual.len() {
        return Err(io::Error::other(format!(
            "{stage} returned an incomplete stream"
        )));
    }
    if let Some(offset) = expected.iter().zip(actual).position(|(a, b)| a != b) {
        let precision = if case.single { "f32" } else { "f64" };
        return Err(io::Error::other(format!(
            "{stage}, {} Hz {precision}, {} differs from the kernel",
            case.rate,
            location(case.rate, offset)
        )));
    }
    Ok(())
}

fn verify_au(desc: &Descriptor) -> io::Result<()> {
    let au = airwindows_host::check_au(&bundle_directory("au"), desc, &RATES)
        .map_err(io::Error::other)?;
    for rate in RATES {
        let case = Case {
            desc,
            rate,
            single: true,
            blocks: 64,
        };
        let reference = expected(&case, desc)?;
        let mut stream = au.start(f64::from(rate)).map_err(io::Error::other)?;
        for (reset, stage) in [(false, "AU"), (true, "AU reset")] {
            if reset {
                stream.reset().map_err(io::Error::other)?;
            }
            let (audio, _) = case.measure(|rate, controls, left, right| {
                stream
                    .process(controls, left, right)
                    .map_err(io::Error::other)?;
                // The AU host verifies the reported seconds on both instances
                // against this integer sample count on every single block.
                Ok(desc.configured_latency(rate, |i| controls[i]))
            })?;
            compare(&case, &reference, &audio, stage)?;
        }
        stream.close().map_err(io::Error::other)?;
    }
    Ok(())
}

fn verify_vst3(desc: &Descriptor) -> io::Result<()> {
    let root = bundle_directory("vst3");
    airwindows_host::check_vst3(&root, desc, &RATES)
        .map_err(|error| io::Error::other(error.to_string()))?;
    for rate in RATES {
        for single in [false, true] {
            let case = Case {
                desc,
                rate,
                single,
                blocks: 64,
            };
            let reference = expected(&case, desc)?;
            let mut processor = Vst3::from_bundle(&root, desc, MAX_FRAMES)?;
            let (fresh, _) = case.render(&mut processor)?;
            compare(&case, &reference, &fresh, "VST3")?;
            processor.reset();
            let (replay, _) = case.render(&mut processor)?;
            compare(&case, &reference, &replay, "VST3 reset")?;
        }
    }
    Ok(())
}

/// Compare the current effect's AU with its Rust implementation.
///
/// # Panics
/// Panics if the local bundle cannot be verified or disagrees with the kernel.
pub fn check_au(desc: &Descriptor) {
    if let Err(error) = verify_au(desc) {
        panic!("{} AU: {error}", desc.name);
    }
}

/// Compare both VST3 sample formats with the local kernel.
///
/// # Panics
/// Panics if the local bundle cannot be verified or disagrees with the kernel.
pub fn check_vst3(desc: &Descriptor) {
    if let Err(error) = verify_vst3(desc) {
        panic!("{} VST3: {error}", desc.name);
    }
}

/// Exercise one plug-in in its own crate. Only the native tests require a
/// prior package build. Report each successful comparison to the verifier
/// with the invoking package, format and plug-in name. No release binary
/// contains these checks.
#[macro_export]
macro_rules! processor_tests {
    ($descriptor:ident) => {
        #[test]
        fn render_and_reset_reuse_their_storage() {
            $crate::checks::check_storage(&$descriptor, |render| {
                let activity = ::allocation_counter::measure(render);
                assert_eq!(
                    activity,
                    ::allocation_counter::AllocationInfo::default(),
                    "{}",
                    $descriptor.name
                );
            });
        }

        #[test]
        #[ignore = "requires a locally built, signed AU"]
        fn native_au_matches_kernel() {
            $crate::checks::check_au(&$descriptor);
            println!(
                "Verified bundle {} au {}",
                env!("CARGO_PKG_NAME"),
                $descriptor.plugin_name()
            );
        }

        #[test]
        #[ignore = "requires a locally built, signed VST3"]
        fn native_vst3_matches_kernel() {
            $crate::checks::check_vst3(&$descriptor);
            println!(
                "Verified bundle {} vst3 {}",
                env!("CARGO_PKG_NAME"),
                $descriptor.plugin_name()
            );
        }
    };
}
