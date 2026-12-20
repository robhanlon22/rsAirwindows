use super::{Offline, check_rates};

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
        // Include any delayed source frames in the driven interval.
        let lag = host.desc.latency_at(host.rate) as usize;
        let first = if block == 0 { lag } else { 0 };
        for sample in left[first..].iter().chain(&right[first..]) {
            assert!(
                sample.abs() < limit,
                "{name} period {period} silent block {block} sample {sample}"
            );
        }
    }
}

fn check_overload(host: &mut Offline<'_>) {
    // Drive exactly 1024 frames in each pass. Engage Choke either
    // during the final two ms of drive or on the first silent frame.
    let rate = host.rate;
    let ramp = (rate * 0.002).ceil() as usize;
    let split = 1024 - ramp;
    let mut probe = |before, after| {
        host.reset();
        let mut left = [65_536.; 1024];
        let mut right = [-65_536.; 1024];
        host.render(
            &[0., 0., 0., 1., 1., 1.],
            &mut left[..split],
            &mut right[..split],
        );
        host.render(
            &[0., before, 0., 1., 1., 1.],
            &mut left[split..],
            &mut right[split..],
        );
        let mut onset = [0.; 1024];
        for block in 0..16 {
            left.fill(1e-20);
            right.fill(-1e-20);
            host.render(&[0., after, 0., 1., 1., 1.], &mut left, &mut right);
            if block == 0 {
                onset = std::array::from_fn(|i| left[i].abs().max(right[i].abs()));
            }
            let first = if block == 0 && before == 0. { ramp } else { 0 };
            let limit = if block == 15 { 1e-6 } else { 1.58 };
            assert!(
                left[first..]
                    .iter()
                    .chain(&right[first..])
                    .all(|s| s.abs() < limit),
                "{rate} Hz Choke {before} to {after} block {block}"
            );
        }
        onset
    };
    let open = probe(0., 0.);
    let closed = probe(1., 1.);
    let change = probe(0., 1.);
    // At 192 kHz reconstruction of the overload peaks at 1.89847
    // two frames after the reported delay with Choke held at zero.
    // During the glide, any such peak must also exist at a fixed setting.
    for i in 0..ramp {
        assert!(open[i] < 1.899, "{rate} Hz frame {i}, open {}", open[i]);
        assert!(
            change[i] < 1.58 || change[i] <= open[i].max(closed[i]),
            "{rate} Hz frame {i}, changing {}, open {}, closed {}",
            change[i],
            open[i],
            closed[i]
        );
    }
}

fn check_hidden_slope(host: &mut Offline<'_>) {
    // At zero drive even a fixed setting exposes the delayed slope.
    for (drive, level) in [(1., 4096.), (0., 256.)] {
        host.reset();
        host.render(&[drive, 0., 0., 0., 1., 1.], &mut [level], &mut [-level]);
        // The analysis and synthesis windows can both overlap the impulse.
        let first = 2 * host.desc.latency_at(host.rate) as usize;
        let mut left = vec![0.5; first + 2];
        let mut right = vec![-0.5; first + 2];
        host.render(&[0., 0., 0., 0., 1., 1.], &mut left, &mut right);
        for (l, r) in left.into_iter().zip(right).skip(first) {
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
fn check_signed_steps(host: &mut Offline<'_>, matched: bool) {
    host.reset();
    let mut peak = 0.0_f64;
    let mut energy = 0.;
    let mut left = [0.; 1000];
    let mut right = left;
    let rate = host.rate as usize;
    for start in (0..rate / 2).step_by(left.len()) {
        let count = left.len().min(rate / 2 - start);
        for i in 0..count {
            left[i] = if matched {
                // A sampled discontinuity adds a different set of aliases
                // at every rate. Use the same odd harmonics through 8973 Hz.
                let angle = std::f64::consts::TAU * 997. * (start + i) as f64 / rate as f64;
                (1..=9)
                    .step_by(2)
                    .map(|j| {
                        let n = f64::from(j);
                        (4. / std::f64::consts::PI) * (angle * n).sin() / n
                    })
                    .sum()
            } else if ((start + i) * 1994 / rate).is_multiple_of(2) {
                1.
            } else {
                -1.
            };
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
        if matched {
            (0.0983..0.0994).contains(&rms) && peak < 0.21
        } else {
            (0.036..0.046).contains(&rms) && peak < 0.08
        },
        "RMS {rms}, peak {peak} at {rate}"
    );
}

#[test]
fn desk_slew_tracks_asymmetric_changes_without_accumulating_dc() {
    for name in ["Desk", "Desk4", "TransDesk", "TubeDesk"] {
        // Register the AU once for the full set of Desk4 probes.
        let rates: &[f64] = if name == "Desk4" {
            &[44100., 48000., 88200., 96000., 176400., 192000.]
        } else {
            &[44100., 192000.]
        };
        check_rates(name, rates, |host| {
            if name == "Desk4" {
                check_signed_steps(host, true);
            }
            if host.rate != 44100. && host.rate != 192000. {
                return;
            }
            for period in [3, 15, 147] {
                check_ramp(host, period, 0.);
            }
            if name == "Desk4" {
                check_ramp(host, 3, 0.27);
                check_overload(host);
                check_hidden_slope(host);
                if host.rate == 44100. {
                    check_signed_steps(host, false);
                }
            }
        });
    }
}
