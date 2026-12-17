//! Check the history of the driven X and Z filters through native VST3s.
use super::{Vst3, find, load_small};

#[test]
fn closing_the_filter_preserves_a_quiet_tail() {
    // End a block with a single impulse. Change the cutoff on the very
    // next frame. Exercise the first section alone and the full cascade.
    for (name, rate, mut params, limit) in [
        ("XLowpass", 44100., [0.5, 1., 1., 1.], 0.3),
        ("XHighpass", 44100., [0.5, 0.8, 0., 1.], 0.1),
        ("XBandpass", 96000., [0.5, 1., 1., 1.], 0.2),
        ("XNotch", 44100., [0.5, 0.5001, 0., 1.], 0.1),
        ("ZLowpass", 44100., [0.1, 1., 1., 0.5], 0.85),
        ("ZHighpass", 44100., [0.1, 1., 1., 1.], 0.25),
        ("ZBandpass", 44100., [0.1, 1., 1., 0.5], 0.75),
        ("ZNotch", 44100., [0.1, 1., 1., 1.], 0.35),
    ] {
        let mut p = load_small(find(name));
        let frequency = params[1];
        for render in [Vst3::process, Vst3::process_f32] {
            p.reset();
            params[1] = frequency;
            let mut left = [0.; 1024];
            let mut right = left;
            left[1023] = 0.125;
            right[1023] = -0.125;
            render(&mut p, rate, &params, &mut left, &mut right);
            params[1] = 0.;
            let mut peaks = [0.0_f64; 2];
            for _ in 0..8 {
                left.fill(0.);
                right.fill(0.);
                render(&mut p, rate, &params, &mut left, &mut right);
                for (peak, samples) in peaks.iter_mut().zip([&left, &right]) {
                    for x in samples {
                        assert!(x.abs() < limit, "{name} tail jumped to {x}");
                        *peak = peak.max(x.abs());
                    }
                }
            }
            assert!(
                peaks.iter().all(|&x| x > 0.01),
                "{name} lost a tail {peaks:?}"
            );
        }
    }
}

#[test]
fn x_bandpass_does_not_drive_the_filter_with_its_noise_floor() {
    let mut p = load_small(find("XBandpass"));
    for rate in [44100., 96000., 192000.] {
        for (render, floor) in [Vst3::process, Vst3::process_f32]
            .into_iter()
            .zip([0., 6e-8])
        {
            p.reset();
            for block in 0..65 {
                let frequency = if block == 0 { 1. } else { 0. };
                let mut left = [0.; 1024];
                let mut right = left;
                render(
                    &mut p,
                    rate,
                    &[0.5, frequency, 1., 1.],
                    &mut left,
                    &mut right,
                );
                assert!(
                    left.iter().chain(&right).all(|x| x.abs() <= floor),
                    "{rate} Hz, block {block}, floor {floor}"
                );
            }
        }
    }
}

// A full cascade can be active for just one sample every 1,024
// frames. Keep moving depth for several seconds after the input stops.
fn sparse_depth<const N: usize>(
    name: &str,
    mut settings: [f32; N],
    axis: usize,
    first: usize,
    second: usize,
    low: f32,
) {
    let mut p = load_small(find(name));
    let mut left = [0.; 1024];
    let mut right = left;
    let period = first + second;
    let input_cycles = (10_000 / period).max(12);
    for render in [Vst3::process, Vst3::process_f32] {
        p.reset();
        let mut peak = 0f64;
        for cycle in 0..input_cycles + 262_144 / period {
            let input = if cycle < input_cycles { 0.00125 } else { 0. };
            for (len, value, level) in [(first, 1., input), (second, low, -2. * input)] {
                settings[axis] = value;
                let l = &mut left[..len];
                let r = &mut right[..len];
                l.fill(level);
                r.fill(0.);
                render(&mut p, 44_100., &settings, l, r);
                for sample in l.iter().chain(r.iter()) {
                    assert!(sample.is_finite(), "{name} cycle {cycle}");
                    if cycle >= input_cycles + 131_072 / period {
                        peak = peak.max(sample.abs());
                    }
                }
            }
        }
        assert!(peak < 0.00002, "{name} late peak {peak}");
    }
}

#[test]
fn intermittent_x_filter_stages_release_stored_audio() {
    for (name, first, second, low) in [
        ("XBandpass", 64, 512, 0.1),
        ("XNotch", 1, 1024, 0.),
        ("XLowpass", 1, 1023, 0.5),
    ] {
        sparse_depth(name, [0.5, 0., 1., 1.], 2, first, second, low);
    }
}

#[test]
fn reopening_a_z_stage_leaves_only_the_noise_floor() {
    for name in ["ZLowpass", "ZNotch", "ZBandpass", "ZHighpass"] {
        sparse_depth(name, [0.1, 0.16, 1., 1.], 3, 1, 1023, 0.5);
    }
}

#[test]
fn intermittent_region_bands_allow_filter_history_to_decay() {
    for (name, gain) in [("XRegion", 0.5), ("ZRegion", 0.1)] {
        sparse_depth(name, [gain, 0., 0., 1., 1.], 3, 64, 512, 0.1);
    }
}
