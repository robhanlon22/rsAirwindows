//! Checks compiled into each effect's own unit-test executable. These never
//! introduce a dependency between processor crates.
pub mod amps;
pub mod overload;
pub mod recovery;
pub mod tape;

use crate::{
    RATES,
    schedule::{Case, location},
};
use airwindows_dsp::Descriptor;
use airwindows_host::{MAX_FRAMES, Vst3};
use std::io;
use std::path::PathBuf;

/// Prepared hosts and the live-rate API must see the same audio. Exercise
/// both precisions with a reset between them, including a fractional clock,
/// short automation bursts and a change inside a larger host callback.
pub fn check_prepared(desc: &Descriptor, mut measure: impl FnMut(&mut dyn FnMut())) {
    let mut params: Vec<_> = desc.params.iter().map(|p| p.default).collect();
    let mut reference = (desc.create)();
    for rate in [44100., 47952.048, 48000., 96000., 192000.] {
        let mut prepared = (desc.activate)(rate);
        reference.reset();
        measure(&mut || {
            for single in [false, true] {
                for (i, len) in [257, 1, 32, 7, 63, 2, 193].into_iter().enumerate() {
                    for (j, (control, spec)) in params.iter_mut().zip(desc.params).enumerate() {
                        *control = match i {
                            1 | 2 => (j % 5) as f32 * 0.25,
                            3 | 4 => 1. - (j % 7) as f32 * 0.125,
                            _ => spec.default,
                        };
                    }
                    let mut left = [0.125; 257];
                    let mut right = [-0.25; 257];
                    left[0] = 0.75;
                    right[len - 1] = -0.5;
                    let mut a = left;
                    let mut b = right;
                    let run =
                        |effect: &mut dyn airwindows_dsp::Effect, l: &mut [f64], r: &mut [f64]| {
                            effect.set_block_tail(if i == 1 { 32 } else { 0 });
                            if single {
                                effect.process_f32(rate, &params, &mut l[..len], &mut r[..len]);
                            } else {
                                effect.process(rate, &params, &mut l[..len], &mut r[..len]);
                            }
                        };
                    run(reference.as_mut(), &mut left, &mut right);
                    run(prepared.as_mut(), &mut a, &mut b);
                    for (expected, actual) in
                        left.into_iter().zip(a).chain(right.into_iter().zip(b))
                    {
                        assert_eq!(
                            expected.to_bits(),
                            actual.to_bits(),
                            "{} at {rate} Hz, callback {i}, single={single}",
                            desc.name
                        );
                    }
                }
                reference.reset();
                prepared.reset();
            }
        });
    }
}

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
    check_automation_prefix(desc, effect.as_mut(), params);
}

// An edit at sample four must leave samples zero through three intact.
// Exercise every automatable control in the plug-in's own test executable.
fn check_automation_prefix(
    desc: &Descriptor,
    effect: &mut dyn airwindows_dsp::Effect,
    params: &mut [f32],
) {
    let setup = desc.setup_parameter();
    for (i, param) in desc.params.iter().enumerate() {
        if Some(i) == setup {
            continue;
        }
        let Some(j) = (0..params.len()).find(|&j| j != i && Some(j) != setup) else {
            return;
        };
        let opposite = |x: f32| f32::from(x < 0.5);
        let mut render = |split: bool| {
            effect.reset();
            for (p, d) in params.iter_mut().zip(desc.params) {
                *p = d.default;
            }
            effect.process(48000., params, &mut [0.125; 8], &mut [-0.03; 8]);
            params[i] = opposite(param.default);
            let mut left = [0.125; 8];
            let mut right = [-0.03; 8];
            if split {
                effect.set_block_tail(4);
                effect.process(48000., params, &mut left[..4], &mut right[..4]);
                params[j] = opposite(params[j]);
                effect.process(48000., params, &mut left[4..], &mut right[4..]);
            } else {
                effect.process(48000., params, &mut left, &mut right);
            }
            [left, right]
        };
        let whole = render(false);
        let split = render(true);
        for (a, b) in whole.iter().zip(split) {
            for t in 0..4 {
                assert!(
                    (a[t] - b[t]).abs() <= 1e-6,
                    "{} future control {j} changed frame {t} of control {i}",
                    desc.name
                );
            }
        }
    }
}

/// Exercise every input phase on either side of a tank clock change.
/// Both channels should null at zero distance and zero wet gain.
///
/// # Panics
/// Panics if a frame is lost or delayed.
pub fn assert_direct_path(desc: &Descriptor) {
    let mut effect = (desc.create)();
    let controls = vec![0.; desc.params.len()];
    for rate in [
        44100., 44101., 47999., 48000., 48001., 88199., 88200., 88201., 96000., 132300., 192000.,
    ] {
        for single in [false, true] {
            effect.reset();
            let latency = desc.latency_at(rate) as usize;
            let mut a: Vec<_> = (0..257 + latency)
                .map(|i| if i % 2 == 0 { 0.25 } else { -0.25 })
                .collect();
            let mut b: Vec<_> = (0..257 + latency)
                .map(|i| (i as f64 - 128.) / 512.)
                .collect();
            let expected = [a.clone(), b.clone()];
            if single {
                effect.process_f32(rate, &controls, &mut a, &mut b);
            } else {
                effect.process(rate, &controls, &mut a, &mut b);
            }
            for (actual, reference) in [a, b].iter().zip(expected) {
                assert!(
                    actual[..latency].iter().all(|x| x.abs() < 1e-7),
                    "{} leaked before its latency",
                    desc.name
                );
                for (i, (&x, y)) in actual[latency..].iter().zip(reference).enumerate() {
                    assert!(
                        (x - y).abs() < 1e-7,
                        "{} {rate} Hz frame {i} returned {x} for {y}",
                        desc.name
                    );
                }
            }
        }
    }
}

/// Excite the ConsoleX output high-pass, close the fader, and check
/// the last block before host conversion can hide a stalled filter.
///
/// # Panics
/// Panics if any output sample survives the 65,536-frame decay.
pub fn assert_console_x_fade<T: airwindows_dsp::Kernel<37>>() {
    use airwindows_dsp::{Precision, console::x};
    let mut strip = T::default();
    let mut settings = x::PARAMETERS.map(|p| p.default);
    settings[0] = 1.;
    strip.render(
        Precision::Double,
        44_100.,
        &settings,
        &mut [0.125],
        &mut [-0.125],
    );
    settings[36] = 0.;
    strip.render(Precision::Double, 44_100., &settings, &mut [0.], &mut [0.]);
    let mut left = [0.; 1024];
    let mut right = left;
    for _ in 0..64 {
        left.fill(0.);
        right.fill(0.);
        strip.render(Precision::Double, 44_100., &settings, &mut left, &mut right);
    }
    assert!(left.into_iter().chain(right).all(|x| x == 0.));
}

/// Let old input age out of a shorter supply window. Restoring the
/// original rate should leave the same response as a fresh processor.
///
/// # Panics
/// Panics if either channel still carries a different supply charge.
pub fn assert_desk_rate_return<T: airwindows_dsp::Kernel<0>>(
    original: usize,
    short: usize,
    level: f64,
) {
    use airwindows_dsp::Precision;
    for precision in [Precision::Single, Precision::Double] {
        let mut desk = T::default();
        let mut left = vec![level; original - short];
        let mut right = vec![-level; left.len()];
        desk.render(precision, 192_000., &[], &mut left, &mut right);
        let mut floor = [1e-20; 1024];
        let mut other = [-1e-20; 1024];
        desk.render(
            precision,
            192_000.,
            &[],
            &mut floor[..short],
            &mut other[..short],
        );
        for _ in 0..64 {
            floor.fill(1e-20);
            other.fill(-1e-20);
            desk.render(precision, 44_100., &[], &mut floor, &mut other);
        }
        let probe = |state: &mut T| {
            let mut l = [1.];
            let mut r = [-1.];
            state.render(precision, 192_000., &[], &mut l, &mut r);
            [l[0], r[0]]
        };
        let expected = probe(&mut T::default());
        for (current, fresh) in probe(&mut desk).into_iter().zip(expected) {
            assert!(
                fresh.abs() > 0.1 && (current - fresh).abs() < 1e-6,
                "{precision:?} after the rate change {current}, fresh {fresh}"
            );
        }
    }
}

/// Change the rate long enough to replace the contents of a short delay
/// or filter. Restore the original rate without resetting the kernel.
/// AU and VST3 start a new kernel on reconfiguration.
///
/// # Panics
/// Panics on nonfinite output, a missing signal or a late return from
/// a stage that was inactive at the other rate.
pub fn assert_rate_return<T: airwindows_dsp::Kernel<N>, const N: usize>(params: [f32; N]) {
    use airwindows_dsp::Precision;
    for precision in [Precision::Single, Precision::Double] {
        for (initial, other) in [
            (192_000., 44_100.),
            (192_000., 96_000.),
            (96_000., 44_100.),
            (48_000., 192_000.),
        ] {
            let mut state = T::default();
            let mut render = |rate, input: f64| {
                let mut left = [input; 1024];
                let mut right = [-input; 1024];
                state.render(precision, rate, &params, &mut left, &mut right);
                let mut peak = 0.0_f64;
                for x in left.iter().chain(&right) {
                    assert!(x.is_finite(), "{precision:?} at {rate} Hz");
                    peak = peak.max(x.abs());
                }
                peak
            };
            assert!(render(initial, 0.125) > 1e-3);
            for _ in 0..64 {
                render(other, 0.);
            }
            let peak = render(initial, 0.);
            assert!(
                peak < 1e-5,
                "{precision:?} {other} to {initial} Hz returned {peak}"
            );
        }
    }
}

/// Alternate two short blocks after one stereo impulse. Measure the
/// second half of the response inside the kernel, before host conversion.
///
/// # Panics
/// Panics if a sample is nonfinite, the peak is at most `1e-4`, or the
/// peak over the final 96 cycles reaches or exceeds `tail_limit`.
pub fn assert_rate_decay<T: airwindows_dsp::Kernel<N>, const N: usize>(
    controls: &[f32; N],
    schedule: [(u32, usize); 2],
    tail_limit: f64,
) {
    use airwindows_dsp::Precision;
    for precision in [Precision::Single, Precision::Double] {
        let mut kernel = T::default();
        let mut blocks = schedule.map(|(rate, n)| (f64::from(rate), vec![0.; n], vec![0.; n]));
        let mut peak = 0.0_f64;
        let mut tail = 0.0_f64;
        for cycle in 0..192 {
            for (index, (rate, left, right)) in blocks.iter_mut().enumerate() {
                // Keep the baseline above the noise injection threshold.
                left.fill(1e-20);
                right.fill(1e-20);
                if cycle == 0 && index == 0 {
                    left[0] = 0.125;
                    right[0] = 0.125;
                }
                kernel.render(precision, *rate, controls, left, right);
                for &sample in left.iter().chain(right.iter()) {
                    assert!(sample.is_finite(), "{precision:?} cycle {cycle}: {sample}");
                    peak = peak.max(sample.abs());
                    if cycle >= 96 {
                        tail = tail.max(sample.abs());
                    }
                }
            }
        }
        assert!(peak > 1e-4, "{precision:?}: no impulse response");
        assert!(
            tail < tail_limit,
            "{precision:?} {schedule:?} tail {tail}, peak {peak}"
        );
    }
}

/// Reopen one filter or sample clock for a single frame during each
/// 1,024-frame interval. Inspect the raw kernel before host conversion.
///
/// # Panics
/// Panics if the active path is missing, audio is nonfinite, or an
/// earlier input survives repeated bypass on the quiet side.
pub fn assert_sparse_release<T: airwindows_dsp::Kernel<N>, const N: usize>(
    on: [f32; N],
    off: [f32; N],
) {
    use airwindows_dsp::Precision;
    for precision in [Precision::Single, Precision::Double] {
        for cycles in [1, 2, 8] {
            let mut kernel = T::default();
            let mut render = |controls: &[f32; N], input, frames| {
                let mut left = [input; 1024];
                let mut right = [-0.0625; 1024];
                let (left, right) = (&mut left[..frames], &mut right[..frames]);
                kernel.render(precision, 44_100., controls, left, right);
                assert!(left.iter().chain(right.iter()).all(|x| x.is_finite()));
                left.iter().map(|x| x.abs()).fold(0., f64::max)
            };
            render(&on, 0.125, 1024);
            for _ in 0..cycles {
                render(&off, 0., 1023);
                render(&on, 0., 1);
            }
            let peak = render(&on, 0., 512);
            if cycles <= 2 {
                assert!(
                    peak > 0.01,
                    "{precision:?} {on:?} lost short tail at cycle {cycles}: {peak}"
                );
            } else {
                assert!(peak < 1e-6, "{precision:?} {on:?} returned {peak}");
            }
        }
    }
}

/// Bypass part of a cascade with brief returns to full depth. Check
/// raw samples before a host can replace invalid output with silence.
///
/// # Panics
/// Panics for an invalid control index, a missing short response,
/// nonfinite audio or a late return of the original input.
pub fn assert_depth_release<T: airwindows_dsp::Kernel<N>, const N: usize>(
    full: [f32; N],
    index: usize,
) {
    use airwindows_dsp::Precision;
    let mut reduced = full;
    reduced[index] = 0.;
    for precision in [Precision::Single, Precision::Double] {
        let mut state = T::default();
        let mut render = |controls: &[f32; N], sample: f64, frames: usize| {
            let mut left = [-0.125; 1024];
            let mut right = [sample; 1024];
            let (left, right) = (&mut left[..frames], &mut right[..frames]);
            state.render(precision, 192_000., controls, left, right);
            assert!(left.iter().chain(right.iter()).all(|x| x.is_finite()));
            right.iter().map(|x| x.abs()).fold(0., f64::max)
        };
        for _ in 0..7 {
            render(&full, 0.125, 1024);
        }
        render(&full, 0.125, 1023);
        render(&full, -0.25, 1);
        for cycle in 0..16 {
            render(&reduced, 0., 1024);
            render(&reduced, 0., 1023);
            let peak = render(&full, 0., 1);
            if cycle == 0 {
                assert!(peak > 1e-5, "lost short response {peak}");
            }
            if cycle >= 8 {
                assert!(peak < 1e-5, "{precision:?} cycle {cycle} returned {peak}");
            }
        }
        let tail = render(&full, 0., 1024);
        assert!(tail < 1e-5, "{precision:?} after full depth resumed {tail}");
    }
}

/// Drive the linked detector on the left, then measure the right
/// channel after bypassing the compressor between brief updates.
///
/// # Panics
/// Panics if the threshold index is invalid, audio is nonfinite
/// or the prior input mutes the quiet probe.
pub fn assert_linked_recovery<T: airwindows_dsp::Kernel<N>, const N: usize>(
    on: [f32; N],
    threshold: usize,
    level: f64,
) {
    use airwindows_dsp::Precision;
    let mut off = on;
    off[threshold] = 1.;
    for precision in [Precision::Single, Precision::Double] {
        let mut state = T::default();
        let mut block = |settings: &[f32; N], left: f64, right: f64, frames: usize| {
            let mut l = [left; 1024];
            let mut r = [right; 1024];
            state.render(
                precision,
                44_100.,
                settings,
                &mut l[..frames],
                &mut r[..frames],
            );
            assert!(
                l[..frames]
                    .iter()
                    .chain(&r[..frames])
                    .all(|v| v.is_finite())
            );
            r[0]
        };
        for _ in 0..16 {
            block(&on, level, 0., 1024);
        }
        for _ in 0..8 {
            block(&off, 0., 0., 1023);
            block(&on, 0., 0., 1);
        }
        let result = block(&on, 0., 0.01, 1);
        assert!(result > 0.01, "{precision:?} right response {result}");
    }
}

fn bundle_directory(format: &str) -> PathBuf {
    if let Ok(bits) = std::env::var("RSAIRWINDOWS_HOST_BITS") {
        assert_eq!(
            usize::BITS.to_string(),
            bits,
            "wrong plug-in host process width"
        );
    }
    std::env::var_os("RSAIRWINDOWS_BUNDLES")
        .map_or_else(
            || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../dist"),
            PathBuf::from,
        )
        .join(format)
}

// Match the host precision and drop signed zeros and subnormals.
// Leave NaN and infinity visible to Case::measure, even when a finite
// kernel sample overflows during conversion to the host format.
fn round_float(left: &mut [f64], right: &mut [f64]) {
    for sample in left.iter_mut().chain(right) {
        let value = *sample as f32;
        *sample = if value == 0. || value.is_subnormal() {
            0.
        } else {
            f64::from(value)
        };
    }
}

fn expected(case: &Case<'_>, desc: &Descriptor) -> io::Result<Vec<u8>> {
    let mut kernel = (desc.create)();
    let run = |effect: &mut dyn airwindows_dsp::Effect| {
        case.measure(|rate, controls, left, right| {
            if case.single {
                // The public process_f32 method substitutes silence for
                // invalid output. Observe the kernel before that safeguard.
                round_float(left, right);
                effect.process_widened_f32(rate, controls, left, right);
                round_float(left, right);
            } else {
                effect.process(rate, controls, left, right);
                for sample in left.iter_mut().chain(right) {
                    if *sample == 0. || sample.is_subnormal() {
                        *sample = 0.;
                    }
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

#[cfg(target_os = "macos")]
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
        stream.reset().map_err(io::Error::other)?;
        overload::check(
            desc,
            true,
            &[rate],
            Some(&mut |controls, left, right| {
                stream
                    .process(controls, left, right)
                    .map_err(io::Error::other)
            }),
        )?;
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
            processor.reset();
            let process = if single {
                Vst3::process_f32
            } else {
                Vst3::process
            };
            overload::check(
                desc,
                single,
                &[rate],
                Some(&mut |controls, left, right| {
                    process(&mut processor, f64::from(rate), controls, left, right);
                    Ok(())
                }),
            )?;
        }
    }
    Ok(())
}

/// Compare the current effect's AU with its Rust implementation.
///
/// # Panics
/// Panics if the local bundle cannot be verified or disagrees with the kernel.
#[cfg(target_os = "macos")]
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

/// Compare both CLAP sample formats with the local kernel.
///
/// # Panics
/// Panics on load errors, ABI mismatches or different output.
pub fn check_clap(desc: &Descriptor) {
    if let Err(error) = airwindows_host::check_clap(&bundle_directory("clap"), desc, &RATES) {
        panic!("{} CLAP: {error}", desc.name);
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
        fn finite_input_keeps_the_kernel_finite() {
            $crate::checks::overload::check_kernel(&$descriptor);
        }

        #[test]
        fn prepared_storage_matches_the_live_rate_processor() {
            $crate::checks::check_prepared(&$descriptor, |render| {
                assert_eq!(
                    ::allocation_counter::measure(render),
                    ::allocation_counter::AllocationInfo::default(),
                    "{}",
                    $descriptor.name
                );
            });
        }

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
        #[cfg(target_os = "macos")]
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
        #[ignore = "requires a locally built CLAP"]
        fn native_clap_matches_kernel() {
            $crate::checks::check_clap(&$descriptor);
            println!(
                "Verified bundle {} clap {}",
                env!("CARGO_PKG_NAME"),
                $descriptor.plugin_name()
            );
        }

        #[test]
        #[ignore = "requires a locally built VST3"]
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

#[cfg(test)]
mod tests {
    use super::*;
    use airwindows_dsp::{Kernel, Metadata, Precision};

    #[test]
    fn float_conversion_drops_subnormals_but_exposes_invalid_samples() {
        let mut left = [-0., f64::from(f32::from_bits(1)), 0.1];
        let mut right = [f64::NAN, f64::INFINITY, -f64::MAX];
        round_float(&mut left, &mut right);
        assert_eq!(left.map(f64::to_bits), [0, 0, f64::from(0.1_f32).to_bits()]);
        assert!(right[0].is_nan());
        assert_eq!(right[1], f64::INFINITY);
        assert_eq!(right[2], f64::NEG_INFINITY);
    }

    #[derive(Default)]
    struct Overflow;
    impl Kernel<0> for Overflow {
        fn render(&mut self, _: Precision, _: f64, _: &[f32; 0], left: &mut [f64], _: &mut [f64]) {
            // Finite in the kernel, infinite at the float boundary.
            left[0] = f64::MAX;
        }
    }

    #[test]
    fn float_overflow_cannot_pass_as_matching_silence() {
        let desc = Descriptor::stereo::<Overflow, _>(Metadata::stereo("Overflow", &[]));
        let case = Case {
            desc: &desc,
            rate: 44_100,
            single: true,
            blocks: 1,
        };
        let error =
            expected(&case, &desc).expect_err("the native host would write zero for this overflow");
        assert!(
            error
                .to_string()
                .contains("nonfinite at 44100 Hz, block 0, frame 0")
        );
    }

    #[derive(Default)]
    struct Nonfinite;
    impl Kernel<0> for Nonfinite {
        fn render(&mut self, _: Precision, _: f64, _: &[f32; 0], _: &mut [f64], right: &mut [f64]) {
            if right[0].abs() == f64::from(f32::MAX) {
                right[0] = f64::INFINITY;
            }
        }
    }

    #[test]
    fn an_invalid_kernel_fails_before_the_host_can_replace_it_with_silence() {
        let desc = Descriptor::stereo::<Nonfinite, _>(Metadata::stereo("Nonfinite", &[]));
        for single in [true, false] {
            let error =
                overload::check(&desc, single, &[44_100], None).expect_err("infinite sample");
            assert!(error.to_string().contains("nonfinite kernel output"));
        }
    }
}
