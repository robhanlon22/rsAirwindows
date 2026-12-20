//! Dry-path timing under rate conversion and host latency compensation.
use super::{Vst3, find, load_small, render_in_blocks};

#[test]
fn switching_to_dry_preserves_every_host_frame() {
    for name in [
        "BigAmp",
        "FireAmp",
        "GrindAmp",
        "LeadAmp",
        "LilAmp",
        "MidAmp",
        "StereoDoubler",
        "Doublelay",
    ] {
        let d = find(name);
        let mut p = load_small(d);
        let mut held = (!name.ends_with("Amp")).then(|| load_small(d));
        let mut settings: Vec<_> = d.params.iter().map(|p| p.default).collect();
        // The amp's Output applies to both branches of the final mix.
        let gain = if name.ends_with("Amp") {
            settings[2] = 0.625;
            0.625
        } else {
            1.
        };
        let mix = settings.len() - 1;
        assert_eq!(d.params[mix].name, "Dry/Wet");
        for process in [Vst3::process, Vst3::process_f32] {
            for rate in [44100., 48000., 88200., 96000., 132300., 176400., 192000.] {
                p.reset();
                settings[mix] = 1.;
                // Switch between cabinet ticks with a wet sample pending.
                process(&mut p, rate, &settings, &mut [0.1; 509], &mut [-0.1; 509]);
                if let Some(reference) = &mut held {
                    reference.reset();
                    process(
                        reference,
                        rate,
                        &settings,
                        &mut [0.1; 509],
                        &mut [-0.1; 509],
                    );
                }
                settings[mix] = 0.;
                // The amp now smooths both the send into the cabinet and
                // the final mix. Let the last return leave the conversion
                // filter, then check the aligned dry path including Nyquist.
                let delay = d.latency_at(rate) as usize;
                if name.ends_with("Amp") {
                    process(&mut p, rate, &settings, &mut [0.; 512], &mut [0.; 512]);
                }
                let mut left: [f64; 512] =
                    std::array::from_fn(|i| if i % 2 == 0 { 0.125 } else { -0.125 });
                let mut right: [f64; 512] =
                    std::array::from_fn(|i| if i % 31 == 0 { -0.25 } else { 0. });
                let dry = [left, right];
                process(&mut p, rate, &settings, &mut left, &mut right);
                let [mut a, mut b] = dry;
                let mut transition = 0;
                if let Some(reference) = &mut held {
                    // A moving Dry/Wet control takes two milliseconds.
                    // Check the dry frame throughout the transition.
                    settings[mix] = 1.;
                    process(reference, rate, &settings, &mut a, &mut b);
                    settings[mix] = 0.;
                    transition = (rate * 0.002) as usize;
                }
                let mut last_l = vec![0.; delay];
                let mut last_r = vec![0.; delay];
                if delay > 0 {
                    process(&mut p, rate, &settings, &mut last_l, &mut last_r);
                }
                for (((input, output), tail), held) in dry
                    .into_iter()
                    .zip([left, right])
                    .zip([last_l, last_r])
                    .zip([a, b])
                {
                    let aligned = output.into_iter().chain(tail).skip(delay);
                    for (i, (x, y)) in input.into_iter().zip(aligned).enumerate() {
                        let wet = if i < transition {
                            1. - (i + 1) as f64 / transition as f64
                        } else {
                            0.
                        };
                        let expected = held[i] * wet + x * gain * (1. - wet);
                        assert!(
                            (y - expected).abs() < 1e-6,
                            "{name} {rate} Hz frame {i}: expected {expected}, got {y}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn doublers_keep_the_return_running_during_a_dry_passage() {
    for (name, controls) in [
        ("StereoDoubler", &[0.5, 1.][..]),
        ("Doublelay", &[0.5, 0., 0., 0.25, 1.][..]),
    ] {
        let mut reference = load_small(find(name));
        let mut effect = load_small(find(name));
        let mut dry = controls.to_vec();
        *dry.last_mut().expect("mix control") = 0.;
        for rate in [96000., 132300., 192000.] {
            reference.reset();
            effect.reset();
            reference.process(rate, controls, &mut [0.1; 509], &mut [-0.2; 509]);
            effect.process(rate, &dry, &mut [0.1; 509], &mut [-0.2; 509]);
            let mut a = [0.25; 509];
            let mut b = [-0.5; 509];
            let (mut l, mut r) = (a, b);
            reference.process(rate, controls, &mut a, &mut b);
            effect.process(rate, controls, &mut l, &mut r);
            let n = (rate * 0.002) as usize;
            for (wet, output, input) in [(a, l, 0.25), (b, r, -0.5)] {
                for i in 0..n {
                    let gain = (i + 1) as f64 / n as f64;
                    let expected = input * (1. - gain) + wet[i] * gain;
                    assert!(
                        (expected - output[i]).abs() < 1e-12,
                        "{name} at {rate} Hz, frame {i}"
                    );
                }
                assert_eq!(&wet[n..], &output[n..], "{name} at {rate} Hz");
            }
        }
    }
}

#[test]
fn undelay_keeps_the_dry_reference_at_host_latency() {
    let d = find("SampleUndelay");
    for single in [false, true] {
        for rate in [44100., 46560., 96000., 192000.] {
            for (coarse, mix) in [(0., 0.75), (0.5, 0.25), (1., 0.5), (1., 0.75)] {
                let params = [coarse, 0., 0., mix];
                let latency = d.configured_latency(rate, |i| params[i]) as usize;
                assert_eq!(latency, (rate / 20.) as usize);
                let shifted = (rate * f64::from(coarse) / 10.) as usize;
                let mut left = vec![0.; 40_000];
                let mut expected = left.clone();
                let wet = 2. * f64::from(mix) - 1.;
                // The second impulse crosses the entire delay line.
                for start in [11, 19997] {
                    left[start] = 0.25;
                    expected[start + latency] += 0.25 * (1. - wet.abs());
                    expected[start + shifted] += 0.25 * wet;
                }
                let mut right: Vec<_> = left.iter().map(|x| -x).collect();
                render_in_blocks(d, &params, single, rate, 503, &mut left, &mut right);
                for ((l, r), target) in left.into_iter().zip(right).zip(expected) {
                    assert!(
                        (l - target).abs() < 1e-6 && (r + target).abs() < 1e-6,
                        "{rate} Hz {params:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn undelay_centers_the_most_advanced_tap_on_fractional_rates() {
    let d = find("SampleUndelay");
    for (rate, latency) in [
        (44110., 2218),
        (47952.048, 2410),
        (48000_f64.next_down(), 2400),
        (48000., 2400),
        (48000_f64.next_up(), 2400),
        (48001., 2413),
        (69999.5, 3512),
        (70000.5, 3504),
        (191999.999, 9603),
    ] {
        assert_eq!(d.latency_at(rate), latency);
        let expected = f64::from(latency) - rate * 0.05;
        for single in [false, true] {
            let mut left = [0.; 96];
            let mut right = left;
            left[17] = 1.;
            render_in_blocks(
                d,
                &[0., 0., 0., 1.],
                single,
                rate,
                19,
                &mut left,
                &mut right,
            );
            // Test the duration of the most negative setting relative to
            // the host, and the gain where a one-sided fit boosts treble.
            let mut moment = 0.;
            let mut response = [0.; 2];
            for (i, &x) in left.iter().enumerate() {
                let age = i as f64 - 17.;
                moment += age * x;
                let phase = std::f64::consts::TAU * 19500. * (age - expected) / rate;
                response[0] += phase.cos() * x;
                response[1] += phase.sin() * x;
            }
            assert!((moment - expected).abs() < 0.0005, "{rate} Hz: {moment}");
            assert!(
                (response[0] - 1.).hypot(response[1]) < 0.005,
                "{rate} Hz: {response:?}"
            );
        }
    }
}
