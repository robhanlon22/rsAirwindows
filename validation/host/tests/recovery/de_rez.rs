//! Reactivating a skipped stage should preserve a live input from an
//! earlier filter or a slow sample clock.
use super::{Offline, check_formats, history::quiet_side};
use airwindows_host::Vst3;

fn sparse(host: &mut Offline<'_>, on: &[f32], off: &[f32]) {
    let mut live = Vst3::with_capacity(host.desc, 1024).expect("reference VST3");
    host.reset();
    quiet_side(host, &mut live, on, 0.125, 1024);
    for _ in 0..8 {
        quiet_side(host, &mut live, off, 0., 1023);
        quiet_side(host, &mut live, on, 0., 1);
    }
    let peak = quiet_side(host, &mut live, on, 0., 512);
    assert!(peak < 1e-6, "{} {on:?} returned {peak}", host.desc.name);
}

fn constant(host: &mut Offline<'_>, settings: &[f32], level: f64, frames: usize) -> f64 {
    let mut last = 0.;
    for start in (0..frames).step_by(1024) {
        let n = (frames - start).min(1024);
        let mut left = [level; 1024];
        host.render(settings, &mut left[..n], &mut [-level; 1024][..n]);
        last = left[n - 1];
    }
    last
}

fn held_input(host: &mut Offline<'_>) {
    let off = [0.01, 1., 0., 1.];
    let on = [0.01, 0., 0., 1.];
    host.reset();
    constant(host, &[1., 1., 0., 1.], 0.5, 2);
    constant(host, &off, 0., 4096);
    let held = constant(host, &on, 0., 128);
    assert!(held > 0.5);
    for _ in 0..8 {
        constant(host, &off, 0., 1023);
        let sample = constant(host, &on, 0., 1);
        assert!(
            (sample - held).abs() < 1e-6,
            "lost held input {held} to {sample}"
        );
    }
}

fn fresh_interval(host: &mut Offline<'_>) {
    let off = [1., 1., 0., 1., 0., 1.];
    let on = [0.875, 1., 0., 1., 0., 1.];
    host.reset();
    constant(host, &[0.25, 0., 0., 1., 0., 1.], 0.5, 1);
    for _ in 0..8 {
        constant(host, &off, 0., 1023);
        constant(host, &on, 0., 1);
    }
    constant(host, &off, 0., 1023);
    let mut left = [0.25, 0.125, 0.];
    let mut right = left.map(|x| -x);
    host.render(&on, &mut left, &mut right);
    for ((l, r), expected) in left.into_iter().zip(right).zip([0., 0.25, 0.125]) {
        assert!(
            (l - expected).abs() < 1e-6 && (r + expected).abs() < 1e-6,
            "{left:?} {right:?}"
        );
    }
}

#[test]
fn sparse_filter_and_clock_updates_keep_only_live_samples() {
    check_formats("DeRez4", |host| {
        let flat = [1., 1., 0., 1.];
        sparse(host, &[1., 0., 0., 1.], &flat);
        sparse(host, &[1., 1., 0.5, 1.], &flat);
        sparse(host, &[0.25, 1., 0., 1.], &[0., 1., 0., 1.]);
        held_input(host);
        if host.rate == 44_100. {
            zero_weight_capture(host);
            partially_released_bass_feeds_bright(host);
        } else {
            bass_follows_bright_in_both_passes(host);
        }
    });
    check_formats("DeRez5", |host| {
        let flat = [1., 1., 0., 1., 0., 1.];
        sparse(host, &[1., 1., 0., 0., 0., 1.], &flat);
        sparse(host, &[1., 1., 0., 1., 0.5, 1.], &flat);
        sparse(host, &[0.25, 0., 0., 1., 0., 1.], &flat);
        fresh_interval(host);
        if host.rate == 44_100. {
            square_holds_the_previous_sample(host);
        }
    });
}

fn silent_clock_output(host: &mut Offline<'_>, on: &[f32], cycles: usize) {
    let mut off = on.to_vec();
    off[on.len() - 2] = 0.;
    for _ in 0..cycles {
        constant(host, &off, 0., 1023);
        constant(host, on, 0., 1);
    }
    let mut left = [0.; 512];
    host.render(on, &mut left, &mut [0.; 512]);
    let peak = left.into_iter().map(f64::abs).fold(0., f64::max);
    assert!(peak < 1e-6, "{} retained Bassis at {peak}", host.desc.name);
}

fn zero_weight_capture(host: &mut Offline<'_>) {
    host.reset();
    constant(host, &[1., 1., 0.5, 1.], 0.125, 1024);
    constant(host, &[1., 1., 0., 1.], 0., 2);
    // The newest point in Bright has zero weight at a clock crossing.
    // Hold that exact output while the second Bassis stage is bypassed.
    constant(host, &[1., 0.8125, 0., 1.], 0.5, 1);
    silent_clock_output(host, &[0.01, 1., 0.5, 1.], 8);
}

fn square_holds_the_previous_sample(host: &mut Offline<'_>) {
    host.reset();
    constant(host, &[1., 1., 0., 1., 0.5, 1.], 0.125, 1024);
    let on = [0., 0., 1., 1., 0., 1.];
    // The clock captures at 0, 18 and 342. Square at 1 keeps the
    // sample from frame 18 on the output throughout the next interval.
    constant(host, &on, 0.125, 18);
    constant(host, &on, 0., 1);
    constant(host, &on, -0.125, 324);
    silent_clock_output(host, &[0., 0., 1., 1., 0.5, 1.], 5);
}

fn partially_released_bass_feeds_bright(host: &mut Offline<'_>) {
    host.reset();
    let off = [1., 1., 0.03125, 1.];
    let on = [1., 0., 0.03125, 1.];
    constant(host, &[1., 1., 0.5, 1.], 0.125, 1024);
    constant(host, &off, 0., 2048);
    // One skipped frame attenuates the slow bass estimate by 1/128.
    // That estimate still feeds the filter after the sample clock.
    constant(host, &[1., 1., 0., 1.], 0., 1);
    let previous = constant(host, &on, 0., 128);
    constant(host, &off, 0., 1023);
    let resumed = constant(host, &on, 0., 1);
    assert!(
        previous < -0.2 && (resumed - previous).abs() < 1e-6,
        "{previous} vs {resumed}"
    );
}

fn bass_follows_bright_in_both_passes(host: &mut Offline<'_>) {
    let both = [1., 0., 1., 1.];
    host.reset();
    host.render(&both, &mut [0.5; 1020], &mut [0.5; 1020]);
    // Compare digital silence against a nonzero floor on the other
    // channel while the first Bright filter still has a tail.
    let mut block = |params: &[f32], frames| {
        let mut left = [0.; 1024];
        let mut right = [1e-20; 1024];
        host.render(params, &mut left[..frames], &mut right[..frames]);
        for (l, r) in left[..frames].iter().zip(right) {
            assert!((l - r).abs() < 1e-6, "{params:?} left {l} right {r}");
        }
    };
    block(&[1., 1., 1., 1.], 1024);
    block(&[1., 1., 1., 1.], 1023);
    block(&both, 24);
    block(&[1., 0., 0., 1.], 26);
    block(&both, 80);

    host.reset();
    constant(host, &[1., 1., 0., 1.], 0.5, 2);
    constant(host, &[0.01, 0., 1., 1.], 0., 4096);
    // The reducer stops feeding the second Bright stage before that
    // stage stops feeding Bassis.
    let tail = constant(host, &[1., 0., 0., 1.], 0., 34);
    let resumed = constant(host, &both, 0., 1);
    assert!(
        tail > 0.3 && (resumed - 0.01900559).abs() < 1e-6,
        "{tail} then {resumed}"
    );
}
