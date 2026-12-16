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
                settings[mix] = 0.;
                let mut left: [f64; 257] =
                    std::array::from_fn(|i| if i % 2 == 0 { 0.125 } else { -0.125 });
                let mut right: [f64; 257] =
                    std::array::from_fn(|i| if i % 31 == 0 { -0.25 } else { 0. });
                let dry = [left, right];
                process(&mut p, rate, &settings, &mut left, &mut right);
                for (input, output) in dry.into_iter().zip([left, right]) {
                    for (i, (x, y)) in input.into_iter().zip(output).enumerate() {
                        assert!(
                            (y - x * gain).abs() < 1e-6,
                            "{name} {rate} Hz frame {i}: {x} became {y}"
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
            let mut a = [0.25; 17];
            let mut b = [-0.5; 17];
            let (mut l, mut r) = (a, b);
            reference.process(rate, controls, &mut a, &mut b);
            effect.process(rate, controls, &mut l, &mut r);
            assert_eq!([a, b], [l, r], "{name} at {rate} Hz");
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
