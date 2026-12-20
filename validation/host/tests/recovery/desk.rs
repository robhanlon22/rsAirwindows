use super::{Offline, check_formats};

// The ramp sums to zero over each period. Its many small upward
// changes and one large downward change need not sum to zero after
// the sine curve. A lower Overdrive exposes the stored value.
fn check_ramp(host: &mut Offline<'_>, period: usize, drive: f32) {
    host.reset();
    let name = host.desc.name;
    let mut params = [drive, 0.3, 0., 0., 1., 1.];
    let count = host.desc.params.len();
    let mut left = [0.; 1024];
    let mut right = left;
    let frames = period * (44_100 / period);
    let mut peak = 0.0_f64;
    for start in (0..frames).step_by(1024) {
        let size = (frames - start).min(1024);
        for i in 0..size {
            let n = (i + start) % period;
            left[i] = n as f64 / (period - 1) as f64 - 0.5;
            right[i] = -left[i];
        }
        host.render(&params[..count], &mut left[..size], &mut right[..size]);
        for sample in left[..size].iter().chain(&right[..size]) {
            peak = peak.max(sample.abs());
        }
    }
    assert!(
        (0.05..1.).contains(&peak),
        "{name} period {period} peak {peak}"
    );
    params[0] = 0.;
    for block in 0..12 {
        left.fill(0.);
        right.fill(0.);
        host.render(&params[..count], &mut left, &mut right);
        let limit = if block == 11 { 1e-6 } else { 0.5 };
        for sample in left.iter().chain(&right) {
            assert!(
                sample.abs() < limit,
                "{name} period {period} silent block {block} sample {sample}"
            );
        }
    }
}

fn check_overload(host: &mut Offline<'_>) {
    host.reset();
    let mut left = [65_536.; 1024];
    let mut right = [-65_536.; 1024];
    host.render(&[0., 0., 0., 1., 1., 1.], &mut left, &mut right);
    for block in 0..16 {
        left.fill(1e-20);
        right.fill(-1e-20);
        host.render(&[0., 1., 0., 1., 1., 1.], &mut left, &mut right);
        let limit = if block == 15 { 1e-6 } else { 1.58 };
        assert!(
            left.iter().chain(&right).all(|s| s.abs() < limit),
            "{} Hz block {block}",
            host.rate
        );
    }
}

fn check_hidden_slope(host: &mut Offline<'_>) {
    // At zero drive even a fixed setting exposes the delayed slope.
    for (drive, level) in [(1., 4096.), (0., 256.)] {
        host.reset();
        host.render(&[drive, 0., 0., 0., 1., 1.], &mut [level], &mut [-level]);
        let mut left = [0.5; 2];
        let mut right = [-0.5; 2];
        host.render(&[0., 0., 0., 0., 1., 1.], &mut left, &mut right);
        for (l, r) in left.into_iter().zip(right) {
            assert!(
                (0.01..1.).contains(&l) && (0.01..1.).contains(&-r),
                "{} Hz after {level} at drive {drive}: {l}, {r}",
                host.rate
            );
        }
    }
}

// Reversing every step that points away from the input can rectify
// the small changes from the supply stage. Check the original level
// over the last quarter second of a 997 Hz square wave.
fn check_signed_steps(host: &mut Offline<'_>) {
    host.reset();
    let mut peak = 0.0_f64;
    let mut energy = 0.;
    let mut left = [0.; 1000];
    let mut right = left;
    let rate = host.rate as usize;
    for start in (0..rate / 2).step_by(left.len()) {
        let count = left.len().min(rate / 2 - start);
        for i in 0..count {
            let positive = ((start + i) * 1994 / rate).is_multiple_of(2);
            left[i] = if positive { 1. } else { -1. };
            right[i] = -left[i];
        }
        host.render(&[1.; 6], &mut left[..count], &mut right[..count]);
        let begin = (rate / 4).saturating_sub(start).min(count);
        for sample in left[begin..count].iter().chain(&right[begin..count]) {
            peak = peak.max(sample.abs());
            energy += sample * sample;
        }
    }
    // The 44.1 kHz response has 0.04483 RMS and peaks at 0.0778.
    // A host-frame choke used to reduce the 192 kHz result to 0.011.
    let rms = (energy / (rate / 2) as f64).sqrt();
    assert!(
        (0.036..0.046).contains(&rms) && peak < 0.08,
        "RMS {rms}, peak {peak} at {rate}"
    );
}

#[test]
fn desk_slew_tracks_asymmetric_changes_without_accumulating_dc() {
    for name in ["Desk", "Desk4", "TransDesk", "TubeDesk"] {
        check_formats(name, |host| {
            for period in [3, 15, 147] {
                check_ramp(host, period, 0.);
            }
            if name == "Desk4" {
                check_ramp(host, 3, 0.27);
                check_overload(host);
                check_hidden_slope(host);
                check_signed_steps(host);
            }
        });
    }
}
