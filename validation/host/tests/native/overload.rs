//! Compare overload behavior with the ordinary output paths.
use super::{find, load};
use airwindows_host::Vst3;

fn run(
    effect: &mut Vst3<'_>,
    single: bool,
    rate: f64,
    params: &[f32],
    left: &mut [f64],
    right: &mut [f64],
) {
    if single {
        effect.process_f32(rate, params, left, right);
    } else {
        effect.process(rate, params, left, right);
    }
}

#[test]
fn room_sends_reject_extreme_peaks_without_limiting_the_dry_signal() {
    // The delay lines can replay an input spike long after the host
    // has returned to silence. Exercise the early and late returns.
    const PEAK: f64 = 1_048_576.;
    for (name, mix) in [
        ("kCyberCity", 2),
        ("kRockstar", 3),
        ("kRockstar2", 4),
        ("Ultralight", 5),
        ("Ultralight2", 4),
        ("Ultralight3", 4),
    ] {
        let desc = find(name);
        for rate in [44100, 48000, 96000] {
            let delay = desc.latency_at(rate as f64) as usize;
            for single in [false, true] {
                let render = |wet: bool| {
                    // Zero Distance leaves the direct path unfiltered.
                    let mut p = vec![if wet { 0.68 } else { 0. }; desc.params.len()];
                    p[mix] = if wet { 1. } else { 0. };
                    let mut left = vec![0.; if wet { rate } else { 1024 }];
                    let mut right = left.clone();
                    left[512] = PEAK;
                    right[623] = -PEAK;
                    super::render_in_blocks(
                        desc,
                        &p,
                        single,
                        rate as f64,
                        256,
                        &mut left,
                        &mut right,
                    );
                    [left, right]
                };
                let [left, right] = render(false);
                assert_eq!(left[512 + delay], PEAK, "{name} at {rate}");
                assert_eq!(right[623 + delay], -PEAK, "{name} at {rate}");
                let wet = render(true);
                assert!(
                    wet.iter().flatten().all(|x| x.abs() < 2.),
                    "{name} at {rate}"
                );
                let tail = wet.iter().flat_map(|lane| &lane[rate / 4..]);
                let peak = tail.map(|x| x.abs()).fold(0., f64::max);
                assert!((0.001..1.).contains(&peak), "{name} at {rate}: {peak}");
            }
        }
    }
}

#[test]
fn point_center_recovers_dry_audio_immediately() {
    for single in [false, true] {
        for rate in [44_100., 192_000.] {
            for previous in [0., 1.] {
                let mut plugin = load(find("Point"));
                run(
                    &mut plugin,
                    single,
                    rate,
                    &[0.5, previous, 0.],
                    &mut [0.25; 192],
                    &mut [-0.5; 192],
                );
                let mut left = [0.25, 0., 0.375, -0.5];
                let mut right = [-0.5, 0.25, 0., 0.125];
                let dry = [left, right];
                run(
                    &mut plugin,
                    single,
                    rate,
                    &[0.5, 0.5, 0.],
                    &mut left,
                    &mut right,
                );
                assert_eq!(
                    [left, right],
                    dry,
                    "single={single} rate={rate} previous={previous}"
                );
            }
        }
    }
}

#[test]
fn point_neighboring_center_values_release_the_old_ratio() {
    for rate in [44_100., 48_000., 96_000., 192_000.] {
        for single in [false, true] {
            let mut plugin = load(find("Point"));
            for center in [0.5_f32.next_down(), 0.5_f32.next_up()] {
                plugin.reset();
                run(
                    &mut plugin,
                    single,
                    rate,
                    &[0.5, 1., 0.],
                    &mut [0.25; 512],
                    &mut [-0.5; 512],
                );
                let mut left = [0.25; 32];
                let mut right = [-0.5; 32];
                run(
                    &mut plugin,
                    single,
                    rate,
                    &[0.5, center, 0.],
                    &mut left,
                    &mut right,
                );
                for (l, r) in left.into_iter().zip(right) {
                    assert!(
                        (l - 0.25).abs() < 0.0001 && (r + 0.5).abs() < 0.0001,
                        "rate={rate} single={single} center={center} l={l} r={r}"
                    );
                }
            }
        }
    }
}

#[test]
fn point_center_still_applies_input_trim() {
    for single in [false, true] {
        let mut plugin = load(find("Point"));
        let mut left = [0.25; 256];
        let mut right = [-0.125; 256];
        run(
            &mut plugin,
            single,
            44_100.,
            &[1., 0.5, 0.],
            &mut left,
            &mut right,
        );
        let trim = 10.0_f64.powf(12. / 20.);
        for (l, r) in left.into_iter().zip(right) {
            assert!((l - 0.25 * trim).abs() < 2e-7);
            assert!((r + 0.125 * trim).abs() < 2e-7);
        }
    }
}

#[test]
fn point_keeps_quiet_attacks_in_the_original_expansion_range() {
    // First sample from the original Point VST at unity trim and
    // half speed. A gain ceiling flattens even these quiet transients.
    for single in [false, true] {
        let mut plugin = load(find("Point"));
        for (amount, expected) in [(0.9, 0.23363318), (0.95, 0.46118642)] {
            plugin.reset();
            let mut l = [0.05];
            let mut r = [-0.025];
            run(
                &mut plugin,
                single,
                44100.,
                &[0.5, amount, 0.5],
                &mut l,
                &mut r,
            );
            assert!((l[0] - expected).abs() < 1e-6, "{amount} left {}", l[0]);
            assert!(
                (r[0] + expected * 0.5).abs() < 1e-6,
                "{amount} right {}",
                r[0]
            );
        }
    }
}

#[test]
fn point_controls_expansion_before_the_first_transient_and_after_reset() {
    for single in [false, true] {
        for rate in [44_100., 96_000., 192_000.] {
            let mut plugin = load(find("Point"));
            for speed in [0., 0.3, 0.5, 1.] {
                for _ in 0..2 {
                    let mut l = [0.25; 512];
                    let mut r = [-0.125; 512];
                    run(&mut plugin, single, rate, &[0.5, 1., speed], &mut l, &mut r);
                    assert!(l[0] > 0.4 && r[0] < -0.2, "expansion must stay active");
                    assert!(l.iter().all(|&v| v > 0. && v <= 1.000_001), "left {}", l[0]);
                    assert!(
                        r.iter().all(|&v| (-1.000_001..0.).contains(&v)),
                        "right {}",
                        r[0]
                    );
                    plugin.reset();
                }
            }
        }
    }
}

#[test]
fn console_pre_bounds_stacked_gain_without_losing_clean_trim() {
    let desc = find("ConsoleX2Pre");
    for single in [false, true] {
        for rate in [44_100., 96_000., 192_000.] {
            let mut plugin = load(desc);
            let mut params = desc.params.iter().map(|p| p.default).collect::<Vec<_>>();
            params[0] = 1.;
            // At 96 kHz this is the first sample. Otherwise require the
            // same trim as soon as the conversion windows are full.
            let end = 2 * desc.latency_at(rate) as usize;
            let mut l = vec![1.; end + 1];
            let mut r = vec![-0.125; end + 1];
            run(&mut plugin, single, rate, &params, &mut l, &mut r);
            assert!(
                (l[end] - 8.).abs() < 2e-6 && (r[end] + 1.).abs() < 2e-6,
                "{rate} {} {}",
                l[end],
                r[end]
            );
            plugin.reset();
            params[2..6].fill(1.);
            params[10] = 0.;
            params[11] = 1.;
            params[16] = 1.;
            l.fill(0.25);
            r.fill(-0.25);
            run(&mut plugin, single, rate, &params, &mut l, &mut r);
            let peak = l.iter().chain(&r).map(|x| x.abs()).fold(0., f64::max);
            assert!(peak <= 16.000_01, "{rate} peak {peak}");
            let first = desc.latency_at(rate) as usize;
            assert!((8.0..=16.000_01).contains(&l[first]), "left {}", l[first]);
            assert!(
                (-16.000_01..=-8.0).contains(&r[first]),
                "right {}",
                r[first]
            );
        }
    }
}

#[test]
fn point_one_frame_at_center_releases_both_alternating_detectors() {
    for single in [false, true] {
        for count in [191, 192] {
            let mut p = load(find("Point"));
            run(
                &mut p,
                single,
                44_100.,
                &[0.5, 1., 0.],
                &mut [0.25; 192][..count],
                &mut [-0.125; 192][..count],
            );
            run(
                &mut p,
                single,
                44_100.,
                &[0.5, 0.5, 0.],
                &mut [0.25],
                &mut [-0.125],
            );
            let mut left = [0.25; 2];
            let mut right = [-0.125; 2];
            run(
                &mut p,
                single,
                44_100.,
                &[0.5, 0.501, 0.],
                &mut left,
                &mut right,
            );
            for (l, r) in left.into_iter().zip(right) {
                assert!(
                    (l - 0.25).abs() < 1e-5 && (r + 0.125).abs() < 1e-5,
                    "single={single} count={count} l={l} r={r}"
                );
            }
        }
    }
}

#[test]
fn point_preserves_moderate_expansion() {
    for single in [false, true] {
        let mut p = load(find("Point"));
        let mut left = [0.25];
        let mut right = [-0.125];
        run(
            &mut p,
            single,
            44_100.,
            &[0.5, 0.6, 0.3],
            &mut left,
            &mut right,
        );
        // For a cold pair of envelope detectors the level cancels.
        let fast = 1.0 / (f64::from(0.3_f32) + 0.2).powi(7);
        let slow = fast / (2.001 - 2.0 * f64::from(0.6_f32));
        let gain = (1.0 + slow) / (1.0 + fast);
        assert!((left[0] - 0.25 * gain).abs() < 1e-7);
        assert!((right[0] + 0.125 * gain).abs() < 1e-7);
    }
}

fn stressed_peak(
    name: &str,
    params: &[f32],
    single: bool,
    rate: f64,
    amplitude: f64,
    alternating: bool,
) -> f64 {
    let d = airwindows_catalog::CATALOG
        .iter()
        .find(|d| d.name == name)
        .expect("catalog entry");
    assert_eq!(params.len(), d.params.len());
    let mut effect = load(d);
    let mut peak = 0.0_f64;
    for block in 0..8 {
        let mut left: [f64; 257] = std::array::from_fn(|i| {
            let positive = if alternating {
                (i + block * 257) % 4 < 2
            } else {
                block == 0
            };
            if block >= 4 {
                0.
            } else if positive {
                amplitude
            } else {
                -amplitude
            }
        });
        let mut right = left.map(|x| -x);
        run(&mut effect, single, rate, params, &mut left, &mut right);
        for x in left.into_iter().chain(right) {
            assert!(x.is_finite(), "{name} block {block}");
            peak = peak.max(x.abs());
        }
    }
    peak
}

#[test]
fn high_rate_air_boosts_keep_the_predictor_peak_in_check() {
    for (name, params) in [
        ("Air3", &[1.0, 0.0][..]),
        ("Air4", &[1., 0., 1., 0.]),
        ("Stonefire", &[1., 0., 1., 0.]),
    ] {
        for single in [false, true] {
            let peak = stressed_peak(name, params, single, 192_000., 1., true);
            assert!((8.0..=16.00001).contains(&peak), "{name} {single} {peak}");
        }
    }
}

#[test]
fn console_h_pre_controls_stacked_gain() {
    let controls: [f32; 25] = std::array::from_fn(|i| if i % 2 == 0 { 1. } else { 0. });
    for single in [false, true] {
        let peak = stressed_peak("ConsoleHPre", &controls, single, 192_000., 0.25, false);
        assert!((8.0..=16.00001).contains(&peak), "{single} {peak}");
    }
}

#[test]
fn stacked_bandpasses_limit_the_parallel_return() {
    for (name, params, rate) in [
        ("BiquadStack", &[0., 1., 1.][..], 44_100.),
        (
            "Parametric",
            &[0., 1., 1., 1., 1., 1., 1., 1., 1., 1.],
            192_000.,
        ),
    ] {
        for single in [false, true] {
            let peak = stressed_peak(name, params, single, rate, 1., false);
            assert!((7.0..=17.00001).contains(&peak), "{name} {single} {peak}");
        }
    }
}

#[test]
fn chrome_oxide_preserves_the_knee_on_a_moderate_polarity_reversal() {
    use super::window::sample;
    // Recreate the same stress signal as stressed_peak. The 192 kHz peak
    // used to depend on the speed of the bass loop. Independently integrate
    // the design-rate result on the host timeline, including the pre-ring.
    let params = [1., 0.];
    let host: Vec<_> = (0..257 * 8)
        .map(|i| match i / 257 {
            0 => 0.25,
            1..=3 => -0.25,
            _ => 0.,
        })
        .collect();
    for rate in [48_000., 96_000., 192_000.] {
        let scale = rate / 44100.;
        let latency = 2. * (24.0_f64 * scale).ceil();
        let mut a: Vec<_> = (0..host.len())
            .map(|i| sample(&host, i as f64 * scale, scale))
            .collect();
        let mut b: Vec<_> = a.iter().map(|x| -*x).collect();
        let mut design = load(find("ChromeOxide"));
        for (l, r) in a.chunks_mut(257).zip(b.chunks_mut(257)) {
            run(&mut design, false, 44100., &params, l, r);
        }
        let mut expected = 0.0_f64;
        for channel in [&a, &b] {
            for i in 0..host.len() {
                expected = expected.max(sample(channel, (i as f64 - latency) / scale, 1.).abs());
            }
        }
        assert!((0.24..0.4).contains(&expected));
        for single in [false, true] {
            let peak = stressed_peak("ChromeOxide", &params, single, rate, 0.25, false);
            assert!(
                (peak - expected).abs() < 1e-6,
                "ChromeOxide {rate} {single} {peak} vs {expected}"
            );
        }
    }
}

#[test]
fn overload_protection_keeps_moderate_nonlinear_response() {
    let level = 0.25;
    for single in [false, true] {
        let peak = stressed_peak(
            "Density3",
            &[0., 0., 1., 1.],
            single,
            192_000.,
            level,
            false,
        );
        assert!(
            (peak - (1. - f64::cos(level))).abs() < 1e-6,
            "Density3 {single} {peak}"
        );
        for rate in [44_100., 48_000., 88_200., 96_000., 176_400., 192_000.] {
            // Sweeten averages twice, once on each side of the squarer.
            // On a polarity reversal a fractional tap can briefly exceed
            // the DC level. Derive that peak from independent Lagrange
            // products, including the release and both polarities.
            let scale = rate / 44_100_f64;
            let ages = (scale as usize - 1)..=(scale as usize + 2);
            let average = |samples: &[f64]| -> Vec<f64> {
                (0..samples.len())
                    .map(|i| {
                        let mut delayed = 0.;
                        for k in ages.clone() {
                            if i >= k {
                                let w = ages
                                    .clone()
                                    .filter(|&j| j != k)
                                    .map(|j| (scale - j as f64) / (k as f64 - j as f64))
                                    .product::<f64>();
                                delayed += w * samples[i - k];
                            }
                        }
                        (delayed + samples[i]) * 0.5
                    })
                    .collect()
            };
            let signal: Vec<_> = (0..8 * 257)
                .map(|i| match i / 257 {
                    0 => level,
                    1..=3 => -level,
                    _ => 0.,
                })
                .collect();
            let squared: Vec<_> = average(&signal).iter().map(|x| x * x).collect();
            let harmonic = average(&squared);
            assert_eq!(harmonic[400], level * level);
            let expected = signal
                .iter()
                .zip(harmonic)
                .map(|(x, h)| x.abs() + h.abs())
                .fold(0.0_f64, f64::max);
            let peak = stressed_peak("Sweeten", &[1.], single, rate, level, false);
            assert!(
                (peak - expected).abs() < 1e-6,
                "Sweeten {rate} {single} {peak} vs {expected}"
            );
        }
    }
}

#[test]
fn nonlinear_terms_cannot_raise_an_overload_to_a_higher_power() {
    for (name, params) in [
        ("ChromeOxide", &[1., 0.][..]),
        ("Density3", &[0., 0., 1., 1.]),
        ("Sweeten", &[1.]),
    ] {
        for single in [false, true] {
            for amplitude in [256., 4096.] {
                let peak = stressed_peak(name, params, single, 192_000., amplitude, false);
                assert!(
                    peak <= amplitude * 10.,
                    "{name} {single} {amplitude} {peak}"
                );
            }
        }
    }
}

#[test]
fn a_hot_dry_signal_does_not_trigger_parallel_processing() {
    let dry = [32.0, -64.0];
    let overloaded = [500.0, -256.0];
    let mix = airwindows_dsp::filters::parametric::mix;
    assert_eq!(mix(dry, overloaded, 0.), dry);
    let full = mix(dry, overloaded, 1.);
    let half = mix(dry, overloaded, 0.5);
    for i in 0..dry.len() {
        assert!((full[i] - dry[i]).abs() < 16.0);
        assert!((half[i] - dry[i] - (full[i] - dry[i]) * 0.5).abs() < 1e-12);
        let ground = 0.75 * dry[i];
        assert_eq!(airwindows_dsp::air::mix(dry[i], ground, 1., ground), dry[i]);
        assert_eq!(airwindows_dsp::air::mix(dry[i], ground, 0., 0.), 0.);
    }
}

#[test]
fn resonant_boosts_decay_with_the_controls_still_at_maximum() {
    for (name, params) in [
        ("BiquadStack", &[0., 1., 1.][..]),
        ("Parametric", &[0., 1., 1., 1., 1., 1., 1., 1., 1., 1.]),
    ] {
        let desc = airwindows_catalog::CATALOG
            .iter()
            .find(|p| p.name == name)
            .expect("catalog entry");
        for single in [false, true] {
            let mut effect = load(desc);
            for block in 0..512 {
                let mut left = [match block {
                    0..2 => 1.,
                    2..32 => -1.,
                    _ => 0.,
                }; 257];
                let mut right = left.map(|x| -x);
                run(&mut effect, single, 192_000., params, &mut left, &mut right);
                if block >= 500 {
                    for x in left.into_iter().chain(right) {
                        assert!(x.abs() < 0.0001, "{name} {single} held {x}");
                    }
                }
            }
        }
    }
}
