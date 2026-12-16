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
