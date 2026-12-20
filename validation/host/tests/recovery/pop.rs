//! Exercise the linked dynamics shared by Pop3, StoneFireComp and ConsoleX.
use super::{Offline, check_formats};
use Detector::{Compressor, Gate};

#[derive(Clone, Copy)]
enum Detector {
    Compressor(usize),
    Gate(usize),
}

#[test]
fn pop3_checks_the_gate_before_compression() {
    for name in ["Pop3", "Pop3Mono"] {
        check_formats(name, |host| {
            let mut settings = [0.5, 1., 0., 1., 0., 0., 0., 0.];
            if name == "Pop3" {
                asymmetric_peak(host, &settings);
            }
            quiet_detector(host, &mut settings, Compressor(0));
            quiet_detector(host, &mut [1., 0., 0., 1., 0., 1., 0., 0.], Gate(4));
            let muted = closed_gate(host, &[1., 0., 0., 1., 0.5, 1., 0., 0.]);
            // Feed the gate tail through a fresh compressor with a much
            // lower threshold. Reset lets the AU stay registered once.
            host.reset();
            for [mut l, mut r] in muted {
                host.render(&[1. / 256., 1., 0., 1., 0., 0., 0., 0.], &mut l, &mut r);
            }
            let mut probe = [0.125];
            let mut right = [-0.125];
            host.render(&[0.5, 1., 0., 1., 0., 0., 0., 0.], &mut probe, &mut right);
            assert!(
                probe[0] > 0.124 && right[0] < -0.124,
                "gate triggered the next compressor: {probe:?} {right:?}"
            );
            // The gate sees 0.125 even when compression brings the
            // output below the gate threshold of 0.0625.
            let mut read = |ratio| {
                host.reset();
                let mut left = [0.; 1024];
                for _ in 0..4 {
                    left.fill(0.125);
                    host.render(
                        &[0.25, 1., 0., 1., 0.5, ratio, 0., 0.],
                        &mut left,
                        &mut [0.125; 1024],
                    );
                }
                left[1023]
            };
            let compressed = read(0.);
            assert!(compressed > 0. && compressed < 0.0625);
            assert_eq!(read(1.), compressed);
        });
    }
}

// A closed gate must not add dither at the exponent of one when
// its output first rounds to zero. Mono dithers both precisions.
fn closed_gate(host: &mut Offline<'_>, settings: &[f32]) -> Vec<[[f64; 1024]; 2]> {
    host.reset();
    let blocks = if host.rate == 44_100. { 32 } else { 128 };
    let mut tail = Vec::with_capacity(blocks);
    for _ in 0..blocks {
        let mut left = [0.; 1024];
        let mut right = left;
        host.render(settings, &mut left, &mut right);
        let peak = left
            .iter()
            .chain(&right)
            .map(|x| x.abs())
            .fold(0., f64::max);
        assert!(
            peak < 1e-22,
            "{} closed gate emitted {peak}",
            host.desc.name
        );
        tail.push([left, right]);
    }
    tail
}

#[test]
fn stone_fire_comp_releases_each_band() {
    check_formats("StoneFireComp", |host| {
        // Range at zero puts the whole signal in Fire.
        let mut fire = [0.5, 0., 1., 0.5, 1., 0.5, 0.5, 0., 0., 1.];
        asymmetric_peak(host, &fire);
        quiet_detector(host, &mut fire, Compressor(0));
        let mut stone = [1., 0., 1., 0., 0.5, 0., 1., 0.5, 1., 1.];
        compare_band_release(host, &stone);
        quiet_detector(host, &mut stone, Compressor(4));
        host.reset();
        fire[0] = 0.;
        let mut left = [0.; 1024];
        let mut right = left;
        for _ in 0..(if host.rate == 44_100. { 64 } else { 256 }) {
            left.fill(0.125);
            right.fill(-0.125);
            host.render(&fire, &mut left, &mut right);
        }
        assert!(left.into_iter().chain(right).all(|x| x.abs() < 1e-42));
    });
}

#[test]
fn console_x_releases_both_detectors_in_each_band() {
    for name in ["ConsoleXBuss", "ConsoleXChannel", "ConsoleXPre"] {
        check_formats(name, |host| {
            let mut closed: Vec<_> = host.desc.params.iter().map(|p| p.default).collect();
            closed[14..=17].fill(1.);
            closed[18..=21].fill(0.);
            closed_gate(host, &closed);
            muted_strip(host);
            for band in 0..2 {
                let mut settings: Vec<_> = host.desc.params.iter().map(|p| p.default).collect();
                settings[2..=4].fill(0.);
                settings[3 + band] = 0.5;
                settings[5] = band as f32;
                settings[10 + band] = 0.;
                settings[12 + band] = 1.;
                settings[16..=17].fill(0.);
                settings[6 + band] = 0.5;
                compare_band_release(host, &settings);
                quiet_detector(host, &mut settings, Compressor(6 + band));
                settings[6 + band] = 1.;
                settings[16 + band] = 1.;
                settings[18 + band] = 0.;
                settings[20 + band] = 0.;
                quiet_detector(host, &mut settings, Gate(14 + band));
            }
        });
    }
}

fn muted_strip(host: &mut Offline<'_>) {
    host.reset();
    let mut settings: Vec<_> = host.desc.params.iter().map(|p| p.default).collect();
    settings[0] = 1.;
    host.render(&settings, &mut [0.125], &mut [-0.125]);
    settings[36] = 0.;
    host.render(&settings, &mut [0.], &mut [0.]);
    let mut left = [0.; 1024];
    let mut right = left;
    for _ in 0..(if host.rate == 44_100. { 64 } else { 256 }) {
        left.fill(0.);
        right.fill(0.);
        host.render(&settings, &mut left, &mut right);
    }
    assert!(
        left.into_iter().chain(right).all(|x| x == 0.),
        "{} muted filter",
        host.desc.name
    );
}

// Once both inputs fall below threshold the link must allow release.
fn asymmetric_peak(host: &mut Offline<'_>, settings: &[f32]) {
    let name = host.desc.name;
    for side in 0..2 {
        host.reset();
        let mut input = [0.03125; 2];
        input[side] = f64::from(0.0625_f32.next_up());
        host.render(settings, &mut [input[0]], &mut [input[1]]);
        // Wait for the calibrated low-band crossover to return the driven frame.
        let lag = host.desc.latency_at(host.rate) as usize;
        if lag > 0 {
            host.render(settings, &mut vec![0.03125; lag], &mut vec![0.03125; lag]);
        }
        for _ in 0..4 {
            let mut left = [0.03125; 1024];
            let mut right = left;
            host.render(settings, &mut left, &mut right);
            for sample in left.into_iter().chain(right) {
                assert!(
                    (sample - 0.03125).abs() < 1e-7,
                    "{name} side {side} at {} Hz returned {sample}",
                    host.rate
                );
            }
        }
    }
    host.reset();
    let lag = host.desc.latency_at(host.rate) as usize;
    let (mut left, mut right) = (vec![1.; lag + 1], vec![-0.03125; lag + 1]);
    host.render(settings, &mut left, &mut right);
    assert!(
        left[lag] < 0.9999 && left[lag] > 0.99,
        "{name} lost the attack"
    );
    assert!(
        (left[lag] + 32. * right[lag]).abs() < 1e-6,
        "{name} unlinked"
    );
}
fn compare_band_release(host: &mut Offline<'_>, settings: &[f32]) {
    let mut measure = |first| {
        host.reset();
        host.render(settings, &mut [first], &mut [0.01]);
        let mut right = [0.; 1024];
        for _ in 0..4 {
            right.fill(0.01);
            host.render(settings, &mut [0.01; 1024], &mut right);
        }
        right[1023]
    };
    let reference = measure(0.01);
    let actual = measure(0.5);
    assert!(
        reference > 1e-4 && (actual / reference - 1.).abs() < 0.02,
        "{} {settings:?} at {} Hz returned {actual}, expected near {reference}",
        host.desc.name,
        host.rate
    );
}

fn quiet_detector(host: &mut Offline<'_>, settings: &mut [f32], detector: Detector) {
    let threshold = match detector {
        Compressor(i) | Gate(i) => i,
    };
    let mut measure = |input| {
        host.reset();
        settings[threshold] = 1. / 256.;
        let lag = host.desc.latency_at(host.rate) as usize;
        let driven = if lag == 0 {
            8
        } else {
            (8. * host.rate / 44100.).ceil() as usize
        };
        for _ in 0..driven {
            host.render(settings, &mut [input; 1024], &mut [input; 1024]);
        }
        settings[threshold] = 0.5;
        // Let the gate threshold glide above the probe before its
        // interpolation window arrives. Otherwise the probe itself (or
        // its pre-ring) can open the gate even after complete silence.
        let mut guard = lag / 2;
        if matches!(detector, Gate(_)) {
            guard += (host.rate * 0.002).ceil() as usize;
        }
        if guard > 0 {
            host.render(settings, &mut [0.; 1024][..guard], &mut [0.; 1024][..guard]);
        }
        let mut left = vec![0.03125; lag + 32];
        let mut right = left.clone();
        host.render(settings, &mut left, &mut right);
        left.into_iter()
            .skip(lag)
            .chain(right.into_iter().skip(lag))
            .map(f64::abs)
            .fold(0., f64::max)
    };
    let silence = measure(0.);
    let below = measure(1e-20);
    // This is quieter than the old guard but above (1/256)^4.
    let above = measure(1e-8);
    let (open, reduced) = match detector {
        Gate(_) => (above, silence),
        Compressor(_) => (silence, above),
    };
    assert!(
        (silence - below).abs() < 1e-7 && open > 0.001 && open > 3. * reduced,
        "{} threshold {threshold} at {} Hz, silence {silence}, below {below}, above {above}",
        host.desc.name,
        host.rate
    );
}
