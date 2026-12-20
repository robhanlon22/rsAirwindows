//! Offline checks for compressor timing and closed gate state.
use super::{Offline, amplitude, check_formats, constant};

#[test]
fn the_gate_holds_a_steady_signal_and_closes_after_silence() {
    for name in ["Dynamics2", "Dynamics2Mono"] {
        check_formats(name, |host| {
            for speed in [0., 0.5] {
                host.reset();
                let controls = [1., speed, speed, 0.5];
                let mut left = [0.125; 512];
                let mut right = [-0.125; 512];
                host.render(&controls, &mut left, &mut right);
                assert!(
                    left.iter()
                        .chain(&right)
                        .all(|v| (v.abs() - 0.125).abs() < 1e-6),
                    "{name} at {} Hz, controls {controls:?}",
                    host.rate
                );
                constant(host, &controls, 0., (host.rate * 7.0) as usize);
                let low = constant(host, &controls, 0.03125, 64);
                assert!(
                    low.abs() < 1e-6,
                    "{name} at {} Hz returned {low}",
                    host.rate
                );
                let high = constant(host, &controls, 0.125, 64);
                assert!(
                    (high - 0.125).abs() < 1e-6,
                    "{name} at {} Hz remained closed",
                    host.rate
                );
            }
        });
    }
}

#[test]
fn disabling_all_bands_restores_the_input_at_zero_speed() {
    check_formats("DeNoise", |host| {
        constant(host, &[1.; 8], 0., 8192);
        let mut controls = [1.; 8];
        controls[6] = 0.;
        for band in 0..6 {
            controls[band] = 0.;
            constant(host, &controls, 0.125, 256);
        }
        let level = constant(host, &controls, 0.125, 1024);
        assert!(
            (level - 0.125).abs() < 1e-6,
            "at {} Hz returned {level}",
            host.rate
        );
    });
}

#[test]
fn soft_gate_cannot_freeze_the_last_filter_output() {
    for name in ["SoftGate", "SoftGateMono"] {
        check_formats(name, |host| {
            for floor in [0., 1e-8] {
                host.reset();
                let settings = [1., 1., 0.];
                let signal = constant(host, &settings, 1. / 64., 4096);
                assert!(signal > 1e-3);
                let residual = constant(host, &settings, floor, 65536);
                assert!(
                    residual.abs() < 1e-6,
                    "{name} at {} Hz, floor {floor}, residual {residual}",
                    host.rate
                );
                // Check the same 128th frame of the reopening signal
                // after the centered threshold detector's declared delay.
                let delay = host.desc.latency_at(host.rate) as usize;
                let reopened = constant(host, &[0., 1., 0.], 0.25, delay + 128);
                assert!(reopened > 0.1, "{name} at {} Hz, {reopened}", host.rate);
            }
        });
    }
}

fn check_pressure(host: &mut Offline<'_>, settings: &[f32], frames: usize, peak: f64) {
    host.reset();
    let mut controls = settings.to_vec();
    let level = if frames == 2 { 0.05 } else { 1. / 64. };
    constant(host, &controls, level, 32768);
    controls[1] = 0.;
    constant(host, &controls, peak, frames);
    controls[1] = 1.;
    constant(host, &controls, 0., 65536);
    controls[0] = 0.;
    // Alternating gain mirrors a 12 kHz sine around one quarter of
    // the sample rate. A tenth of a second gives 10 Hz bins.
    let n = host.rate as usize / 10;
    let mut left: Vec<_> = (0..2 * n)
        .map(|i| 0.125 * (std::f64::consts::TAU * 12000. * i as f64 / host.rate).sin())
        .collect();
    let mut right: Vec<_> = left.iter().map(|x| -x).collect();
    for (a, b) in left.chunks_mut(512).zip(right.chunks_mut(512)) {
        host.render(&controls, a, b);
    }
    for y in [&left[n..], &right[n..]] {
        let fundamental = amplitude(y, 1200);
        let image = amplitude(y, n / 2 - 1200);
        assert!(
            fundamental > 0.11 && image < 1e-5,
            "{} at {} Hz, peak {peak}, 12 kHz {fundamental}, image {image}",
            host.desc.name,
            host.rate
        );
    }
}

#[test]
fn a_speed_change_cannot_leave_the_detectors_at_different_gains() {
    for name in ["Pressure4", "Pressure4Mono", "Pressure5", "VariMu"] {
        check_formats(name, |host| {
            let controls: &[f32] = if name == "Pressure5" {
                &[1., 1., 1., 0.5, 0.5, 1.]
            } else {
                &[1.; 4]
            };
            if name == "VariMu" {
                check_pressure(host, controls, 2, 4.);
            } else {
                check_pressure(host, controls, 1, 1.);
            }
            check_pressure(host, controls, 2, f64::from(f32::MAX));
        });
    }
}
