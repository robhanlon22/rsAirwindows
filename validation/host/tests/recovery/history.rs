use super::{Offline, check_rates};
use airwindows_dsp::Metadata;
use airwindows_host::Vst3;

fn settings(desc: &Metadata, edits: &[(&str, f32)]) -> Vec<f32> {
    let mut params: Vec<_> = desc.params.iter().map(|p| p.default).collect();
    for &(name, value) in edits {
        let index = desc
            .params
            .iter()
            .position(|p| p.name == name)
            .expect("strip control");
        params[index] = value;
    }
    params
}

fn console_block(
    host: &mut Offline<'_>,
    settings: &[f32],
    input: f64,
    frames: usize,
) -> (f64, f64) {
    let mut left = [input; 1024];
    let mut right = [-input; 1024];
    host.render(settings, &mut left[..frames], &mut right[..frames]);
    let peak = left[..frames]
        .iter()
        .chain(&right[..frames])
        .map(|x| x.abs())
        .fold(0., f64::max);
    (left[0], peak)
}

// The first setting switches this stage in and out. Keep all the other
// controls fixed through 64 short returns to the active setting.
fn console_returns(host: &mut Offline<'_>, edits: &[(&str, f32)], prime: f64) {
    let name = host.desc.name;
    let on = settings(host.desc, edits);
    let off = settings(host.desc, &edits[1..]);
    let tone = matches!(edits[0].0, "Low" | "Bass");
    host.reset();
    console_block(host, &on, prime, 1024);
    for pulse in 1..=64 {
        let delay = host.desc.latency_at(host.rate) as usize;
        let mut left = [0.; 1024];
        let mut right = left;
        host.render(&off, &mut left, &mut right);
        let (_, peak) = console_block(host, &on, 0., 1);
        if pulse == 1 && tone {
            // The EQ now fades out. Listen immediately after the
            // compensated falling edge, while its tail is audible.
            let early = left[delay..delay + 32]
                .iter()
                .chain(&right[delay..delay + 32])
                .map(|x| x.abs())
                .fold(0., f64::max);
            assert!(early > 0.04, "{name} lost the short EQ tail: {early}");
        }
        if pulse == 64 {
            assert!(peak < 1e-5, "{name} {edits:?} returned {peak}");
        }
    }
}

fn console_filter(host: &mut Offline<'_>, edits: &[(&str, f32)], prime: f64) {
    console_returns(host, edits, prime);
    let name = host.desc.name;
    let on = settings(host.desc, edits);
    for _ in 0..2 {
        let (_, peak) = console_block(host, &on, 0., 1024);
        assert!(peak < 1e-5, "{name} {edits:?} late tail {peak}");
    }
}

fn console_tape(host: &mut Offline<'_>) {
    let edits = [("Tape Drive", 1.), ("Trim", 1.)];
    let on = settings(host.desc, &edits);
    // Move the read head back to the stored sample. Match the ramp and noise
    // state in the reference by repeating the test with a silent lead-in.
    let [positive, negative, fresh] = [0.125, -0.125, 0.].map(|prime| {
        console_returns(host, &edits, prime);
        let delay = host.desc.latency_at(host.rate) as usize;
        let mut left = vec![0.5; delay + 1];
        let mut right = vec![-0.5; delay + 1];
        host.render(&on, &mut left, &mut right);
        left[delay]
    });
    for probe in [positive, negative] {
        assert!(
            (probe - fresh).abs() < 1e-5,
            "{} stale tape {probe} vs {fresh}",
            host.desc.name
        );
    }
}

// A previous loud left input must not suppress a quiet right input after
// a long compressor bypass. Short gaps retain completed detector windows.
fn linked_console_detector(host: &mut Offline<'_>) {
    let name = host.desc.name;
    let channel = name == "ConsoleX2Channel";
    let (level, blocks) = if channel { (0.25, 16.) } else { (0.75, 4.) };
    // Fill the same number of attack windows as the 44.1 kHz case.
    let blocks = (blocks * host.rate / 44100.).ceil() as usize;
    let mut edits = vec![("Threshold", 0.25)];
    if channel {
        edits.push(("Attack", 0.875));
    }
    let on = settings(host.desc, &edits);
    edits[0].1 = 1.;
    let off = settings(host.desc, &edits);
    let design = host.rate == 96_000.;
    let ticks = (2048. * host.rate / 96000.).ceil() as usize;
    let before = (2047. * host.rate / 96000.).floor() as usize;
    let rate = host.rate;
    let mut response = |input, frames, cycles| {
        host.reset();
        for _ in 0..blocks {
            host.render(&on, &mut [input; 1024], &mut [0.; 1024]);
        }
        for _ in 0..cycles {
            host.render(&off, &mut [0.; 1023], &mut [0.; 1023]);
            host.render(&on, &mut [0.], &mut [0.]);
        }
        for start in (0..frames).step_by(1024) {
            console_block(host, &off, 0., (frames - start).min(1024));
        }
        let delay = host.desc.latency_at(host.rate) as usize;
        // At converted rates let the wet return window fill before
        // inspecting the detector. Keep the single-tick edge at 96 kHz.
        let probe = delay + delay / 2;
        let mut right = vec![0.01; probe + 1];
        host.render(&on, &mut vec![0.; probe + 1], &mut right);
        right[probe]
    };
    let short = response(level, before, 0);
    let uncompressed = response(0., before, 0);
    // A design-grid probe is a single tick. On other grids the
    // reconstruction window also includes the preceding bypassed
    // and following recovering frames. Require at least 20 dB of
    // reduction there and complete suppression on the first tick.
    let limit = if design {
        1e-6
    } else {
        uncompressed.abs() * 0.1
    };
    assert!(
        uncompressed > 0.01 && short.abs() < limit,
        "{name} {rate} Hz lost short compression {short} vs {uncompressed}"
    );
    for (frames, cycles) in [(ticks, 0), (0, 64)] {
        let fresh = response(0., frames, cycles);
        let resumed = response(level, frames, cycles);
        assert!(
            fresh > 0.01 && (resumed - fresh).abs() < 1e-6,
            "{name} {frames} frames {cycles} cycles: right {resumed} vs {fresh}"
        );
    }
}

#[test]
fn quiet_console_stages_retire_even_with_one_frame_returns() {
    for name in [
        "ConsoleHPre",
        "ConsoleHChannel",
        "ConsoleHBuss",
        "ConsoleX2Pre",
        "ConsoleX2Channel",
        "ConsoleX2Buss",
    ] {
        check_rates(name, &[44100., 96000., 192000.], |host| {
            if !name.ends_with("Buss") {
                console_tape(host);
            }
            if matches!(name, "ConsoleHBuss" | "ConsoleX2Buss" | "ConsoleX2Channel") {
                linked_console_detector(host);
            }
            let tone = if name.starts_with("ConsoleH") {
                "Low"
            } else {
                "Bass"
            };
            console_filter(host, &[(tone, 1.)], 0.03125);
            if matches!(name, "ConsoleHPre" | "ConsoleHChannel") {
                for amount in [0.5, 1.] {
                    console_filter(
                        host,
                        &[
                            ("EQ Blend", 1.),
                            ("Bass Frequency", 0.),
                            ("Bass", 1.),
                            ("Bass Crush", amount),
                        ],
                        0.125,
                    );
                }
            }
        });
    }
}

// Keep the right input identical in a separate VST3 whose left
// channel never goes quiet. Only the quiet side may change.
pub(super) fn quiet_side(
    host: &mut Offline<'_>,
    live: &mut Vst3<'_>,
    params: &[f32],
    x: f64,
    frames: usize,
) -> f64 {
    let mut l = [x; 1024];
    let mut r = [-0.125; 1024];
    let mut other = [0.25; 1024];
    let mut expected = r;
    host.render(params, &mut l[..frames], &mut r[..frames]);
    let process = if host.single {
        Vst3::process_f32
    } else {
        Vst3::process
    };
    process(
        live,
        host.rate,
        params,
        &mut other[..frames],
        &mut expected[..frames],
    );
    assert_eq!(
        &r[..frames],
        &expected[..frames],
        "{} live channel",
        host.desc.name
    );
    l[..frames].iter().map(|x| x.abs()).fold(0., f64::max)
}

#[test]
fn one_frame_personality_pulses_allow_the_quiet_channel_to_decay() {
    for name in [
        "Apicolypse",
        "Calibre",
        "Cider",
        "Crystal",
        "Elation",
        "Luxor",
        "Neverland",
        "Precious",
    ] {
        check_rates(name, &[44_100.], |host| {
            let mut live = Vst3::with_capacity(host.desc, 1024).expect("reference VST3");
            let on = [1., 1. / 3., 1. / 3., 1.];
            let mut off = on;
            off[1] = 0.;
            quiet_side(host, &mut live, &on, 0.25, 1);
            for pulse in 1..=16 {
                let release = quiet_side(host, &mut live, &off, 0., 1024);
                let peak = quiet_side(host, &mut live, &on, 0., if pulse == 16 { 1024 } else { 1 });
                if pulse == 1 {
                    // Finish the response during bypass and never
                    // repeat the attack on return.
                    assert!(release > 0.01, "{name} lost the short tail {release}");
                    assert!(peak < 1e-5, "{name} replayed the short tail {peak}");
                }
                if pulse == 16 {
                    assert!(peak < 1e-5, "{name} returned {peak}");
                }
            }
        });
    }
}

#[test]
fn short_band_visits_release_only_the_quiet_channel() {
    for (name, bands) in [("Air2", 3), ("Energy2", 8)] {
        check_rates(name, &[44_100., 96_000., 132_300., 192_000.], |host| {
            let rate = host.rate;
            let latency = host.desc.latency_at(rate) as usize;
            let at = |tick: usize| tick * rate as usize / 44100 - latency / 2;
            let off: Vec<_> = host.desc.params.iter().map(|p| p.default).collect();
            let mut reference = Vst3::with_capacity(host.desc, 1024).expect("reference VST3");
            for slot in 0..bands {
                let mut on = off.clone();
                on[slot] = 1.;
                host.reset();
                reference.reset();
                let mut block = |controls: &[f32], x: f64, n: usize| {
                    quiet_side(host, &mut reference, controls, x, n)
                };
                // Drive the last active tick and leave exactly 1,024
                // disabled network updates between single-tick visits.
                let mut tick = 128;
                let mut frame = at(tick + 1);
                block(&on, 0., at(tick));
                block(&on, 0.25, frame - at(tick));
                for pulse in 1..=8 {
                    tick += 1025;
                    let mut release = 0_f64;
                    while frame < at(tick) {
                        let n = (at(tick) - frame).min(1024);
                        release = release.max(block(&off, 0., n));
                        frame += n;
                    }
                    let mut peak = 0_f64;
                    while frame < at(tick + 1) {
                        peak = peak.max(block(&on, 0., 1));
                        frame += 1;
                    }
                    let flush = 2 * latency + 8;
                    peak = peak.max(block(&off, 0., flush));
                    frame += flush;
                    if slot == 0 && pulse == 1 {
                        assert!(release > 0.08, "{name} lost Hiss tail at {rate}");
                    }
                    assert!(
                        peak < 1e-5,
                        "{name} band {slot} at {rate} returned {peak} on visit {pulse}"
                    );
                }
                let end = block(&on, 0., 1024);
                assert!(end < 1e-5, "{name} band {slot} at {rate} left {end}");
            }
        });
    }
}

#[test]
fn adt_never_replays_input_noise_and_both_voices_reach_their_taps() {
    super::check_rates(
        "ADT",
        &[44100., 48000., 88200., 96000., 176400., 192000.],
        |host| {
            check_adt_headroom(host);
            check_adt_delays(host);
        },
    );
}

fn check_adt_headroom(host: &mut Offline<'_>) {
    let expected = (host.rate * 4790. / 16. / 44100.) as usize;
    let length = expected + 20;
    for headroom in [0., 1e-4, 1e-8, 1e-30] {
        for impulse_amplitude in [0., 1e-4] {
            host.reset();
            let mut l = vec![0.; length];
            let mut r = l.clone();
            l[0] = impulse_amplitude;
            for (gain, range) in [(headroom, 0..64), (1., 64..length)] {
                for (a, b) in l[range.clone()]
                    .chunks_mut(1024)
                    .zip(r[range].chunks_mut(1024))
                {
                    host.render(&[gain, 0.5, 1., 0.5, 0.5, 0.5], a, b);
                }
            }
            assert!(r.iter().all(|x| x.abs() < 1e-7));
            if impulse_amplitude == 0. {
                assert!(l.iter().all(|x| x.abs() < 1e-7));
            } else {
                assert!(
                    l[expected - 3..=expected + 10]
                        .iter()
                        .any(|x| x.abs() > 0.1)
                );
            }
        }
    }
}

fn check_adt_delays(host: &mut Offline<'_>) {
    for second in [false, true] {
        let mut run = |start| {
            host.reset();
            let controls = |delay| {
                if second {
                    [1., 0., 0.5, delay, 1., 0.5]
                } else {
                    [1., delay, 1., 0., 0.5, 0.5]
                }
            };
            host.render(&controls(start), &mut [0.], &mut [0.]);
            let end = controls(1.);
            for _ in 0..(32. * host.rate / 44100.).ceil() as usize {
                host.render(&end, &mut [0.; 1024], &mut [0.; 1024]);
            }
            let mut samples = vec![0.; (host.rate * 4790. / 44100.) as usize + 32];
            samples[0] = 0.25;
            for block in samples.chunks_mut(1024) {
                host.render(&end, block, &mut [0.; 1024][..block.len()]);
            }
            samples
        };
        let direct = run(1.);
        let glided = run(0.95);
        let expected = (host.rate * 4790. / 44100.) as usize;
        // Reverse the output arcsine before measuring the integrated
        // impulse. The three design weights at integer delay are
        // 0.98, 1.04 and -0.02. Their center is half a tick after the dial.
        let input = 0.25_f64 / 1.272;
        let drive = (input * input).sin() / input;
        let mut total = 0.;
        let mut moment = 0.;
        for (i, &sample) in direct.iter().enumerate().skip(1) {
            let x = (sample / 1.272).sin();
            total += x;
            moment += (i as f64 - expected as f64) * x;
        }
        assert!(
            (total - drive).abs() < 1e-7,
            "total {total} expected {drive}"
        );
        let center = expected as f64 + moment / total;
        assert!(
            (center - 4790.5 * host.rate / 44100.).abs() < 1e-5,
            "center {center}"
        );
        if host.rate == 44100. {
            assert!(direct[4790] > 0.12);
        }
        // Check the full interpolation support, including the wider
        // fractional fit required near Nyquist at low session rates.
        let margin = if host.rate % 44100. == 0. {
            0
        } else if host.rate < 70000. {
            12
        } else {
            3
        };
        let after = (host.rate * 4792. / 44100.) as usize + margin + 1;
        assert!(glided[1..expected - margin].iter().all(|x| x.abs() < 1e-6));
        assert!(glided[after..].iter().all(|x| x.abs() < 1e-6));
        assert!(direct == glided);
    }
}

#[test]
fn creature_stays_quiet_after_full_depth_resumes() {
    super::check_formats("Creature", |host| {
        for cycles in [2, 3, 6, 64] {
            host.reset();
            let full = [1.; 3];
            host.render(&full, &mut [0.125; 1024], &mut [-0.125; 1024]);
            // Hold for 1024 design ticks per visit, allowing the
            // incoming edge to leave the interpolation window.
            let stride = host.rate / 44100.;
            let lag = host.desc.latency_at(host.rate) as usize;
            let hold = (1024. * stride).ceil() as usize + lag / 2;
            for _ in 0..cycles {
                for step in (0..hold).step_by(1024) {
                    let n = (hold - step).min(1024);
                    host.render(
                        &[1., 0., 1.],
                        &mut [0.; 1024][..n],
                        &mut [-0.125; 1024][..n],
                    );
                }
                let tick = stride.ceil() as usize;
                host.render(&full, &mut [0.; 5][..tick], &mut [-0.125; 5][..tick]);
            }
            // A tiny first sample can still grow through all 33 stages.
            let mut left = [0.; 1024];
            let mut right = [-0.125; 1024];
            host.render(&full, &mut left, &mut right);
            let peak = left.into_iter().map(f64::abs).fold(0., f64::max);
            assert!(
                peak < 1e-7,
                "Creature at {} Hz after {cycles} cycles returned {peak}",
                host.rate
            );
            // A one-frame return has just started the transition from
            // one pole to the fully driven stack. The live channel must
            // remain audible throughout and reach full level on time.
            let fade = lag + (host.rate * 0.002).ceil() as usize;
            assert!(right[..fade].iter().all(|sample| sample.abs() > 0.1));
            assert!(right[fade..].iter().all(|sample| sample.abs() > 0.9));
        }
    });
}

#[test]
fn sparse_depth_changes_release_the_silent_channel() {
    for (name, full, index) in [
        ("Pear", &[0.3, 1., 1.][..], 1),
        ("Pear2", &[0.08, 0.5, 1., 1.], 2),
        ("AverMatrix", &[1., 1., 1.], 1),
        ("GrooveWear", &[1., 1.], 1),
        ("CrunchyGrooveWear", &[1., 1.], 1),
        ("Disintegrate", &[1., 1., 1., 0.75, 1.], 2),
        ("EverySlew", &[0.84, 1., 0.16, 1.], 1),
    ] {
        super::check_formats(name, |host| {
            let mut reference = Vst3::with_capacity(host.desc, 1024).expect("reference VST3");
            let mut reduced = full.to_vec();
            for depth in [0., 0.34] {
                reduced[index] = depth;
                host.reset();
                reference.reset();
                let mut block = |settings: &[f32], input: f64, n: usize| {
                    quiet_side(host, &mut reference, settings, input, n)
                };
                for _ in 0..7 {
                    block(full, 0.125, 1024);
                }
                block(full, 0.125, 1023);
                block(full, -0.25, 1);
                // Each return is one frame short of expiring the bypass.
                for cycle in 0..16 {
                    block(&reduced, 0., 1024);
                    block(&reduced, 0., 1023);
                    let peak = block(full, 0., 1);
                    if cycle >= 8 {
                        assert!(
                            peak < 1e-5,
                            "{name} at {depth} cycle {cycle} returned {peak}"
                        );
                    }
                }
                let peak = block(full, 0., 1024);
                assert!(
                    peak < 1e-5,
                    "{name} after resuming at full depth returned {peak}"
                );
            }
        });
    }
}

#[test]
fn purest_squish_releases_bass_estimates_when_bass_bloom_falls() {
    super::check_formats("PurestSquish", |host| {
        for bass in [0., 0.067, 0.1] {
            host.reset();
            let scale = host.rate / 44_100.;
            let frames = (6. * scale).round() as usize;
            host.render(&[1.; 4], &mut [0.25; 32][..frames], &mut [0.; 32][..frames]);
            // Preserve the same recovery interval as the detector banks.
            for _ in 0..(64. * scale).ceil() as usize {
                host.render(&[1., bass, 1., 1.], &mut [0.; 1024], &mut [0.; 1024]);
            }
            let mut left = [0.01];
            let mut right = left;
            host.render(&[1.; 4], &mut left, &mut right);
            // The brief pulse should not leave an asymmetry behind.
            assert!(
                right[0] > 0.16 && (left[0] / right[0] - 1.).abs() < 0.03,
                "{} Hz BassBlm {bass} left {} vs right {}",
                host.rate,
                left[0],
                right[0]
            );
        }
    });
}

#[test]
fn tape_controls_release_on_silence_and_at_zero_drive() {
    for name in [
        "ToTape7",
        "ToTape7Mono",
        "ToTape8",
        "ToTape8Mono",
        "ToTape9",
        "ToTape9Mono",
    ] {
        let (base, drive) = if name.starts_with("ToTape7") {
            (&[0., 1., 0.5, 0., 0.5, 0.5, 0., 0., 0., 0.5][..], 2)
        } else {
            (&[0.5, 0.5, 0.5, 0., 0.5, 0.5, 0., 0., 0.5][..], 0)
        };
        super::check_formats(name, |host| {
            let mut reference = Vst3::with_capacity(host.desc, 1024).expect("reference VST3");
            for (index, amount) in [(5, 0.), (6, 1.)] {
                for muted in [false, true] {
                    host.reset();
                    reference.reset();
                    let mut block = |settings: &[f32], input: f64, frames: usize| {
                        quiet_side(host, &mut reference, settings, input, frames)
                    };
                    let mut on = base.to_vec();
                    on[index] = amount;
                    block(&on, 0.125, 1024);
                    let mut off = base.to_vec();
                    let input = if muted {
                        on[drive] = 0.;
                        off[drive] = 0.;
                        0.125
                    } else {
                        0.
                    };
                    for _ in 0..64 {
                        block(&off, input, 1024);
                        block(&on, input, 1);
                    }
                    for _ in 0..4 {
                        let peak = block(&on, input, 1024);
                        assert!(
                            peak < 1e-5,
                            "{name} control {index}, muted={muted}, peak={peak}"
                        );
                    }
                }
            }
        });
    }
}
