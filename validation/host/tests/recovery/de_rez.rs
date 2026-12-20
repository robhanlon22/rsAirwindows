//! Reactivating a skipped stage should preserve a live input from an
//! earlier filter or a slow sample clock.
use super::{Offline, check_formats, constant, history::quiet_side};
use airwindows_host::Vst3;
#[path = "../support/window.rs"]
mod window;

fn sparse(host: &mut Offline<'_>, on: &[f32], off: &[f32]) {
    let mut live = Vst3::with_capacity(host.desc, 1024).expect("reference VST3");
    host.reset();
    quiet_side(host, &mut live, on, 0.125, 1024);
    // Release lasts 2048 design ticks. Keep the same number of
    // missed updates even at 192 kHz and include single-frame edits.
    for _ in 0..8 * (host.rate / 44100.).ceil() as usize {
        quiet_side(host, &mut live, off, 0., 1023);
        quiet_side(host, &mut live, on, 0., 1);
    }
    let peak = quiet_side(host, &mut live, on, 0., 512);
    assert!(peak < 1e-6, "{} {on:?} returned {peak}", host.desc.name);
}

fn held_input(host: &mut Offline<'_>) {
    let off = [0.01, 1., 0., 1.];
    let on = [0.01, 0., 0., 1.];
    host.reset();
    // Freeze a settled plateau. Keep the source high through the
    // right half of the analysis window, then remove it during hold.
    let period = (host.rate / 300.) as usize; // 147 design ticks
    constant(host, &[1., 1., 0., 1.], 0.5, period);
    constant(host, &off, 0.5, period);
    constant(host, &off, 0., period * 16);
    // Compare the same point in the fade each time. The brightness
    // filter now advances while bypassed and takes 2 ms to take over.
    let lag = host.desc.latency_at(host.rate) as usize;
    let held = constant(host, &on, 0., lag + 1);
    assert!((held - 0.5).abs() < 0.002, "first fade step {held}");
    assert!(constant(host, &on, 0., period * 4 - lag - 1) > 0.5);
    for _ in 0..8 {
        constant(host, &off, 0., period * 7);
        let mut sample = constant(host, &on, 0., 1);
        if lag > 0 {
            sample = constant(host, &off, 0., lag);
        }
        assert!(
            (sample - held).abs() < 1e-6,
            "lost held input {held} to {sample}"
        );
        constant(host, &off, 0., period - lag - 1);
    }
}

fn fresh_interval(host: &mut Offline<'_>) {
    let off = [1., 1., 0., 1., 0., 1.];
    let on = [0.875, 1., 0., 1., 0., 1.];
    host.reset();
    constant(host, &[0.25, 0., 0., 1., 0., 1.], 0.5, 1);
    let count = 8 * (host.rate / 44100.).ceil() as usize;
    for _ in 0..count {
        constant(host, &off, 0., 1023);
        constant(host, &on, 0., 1);
    }
    let period = (host.rate / 300.) as usize;
    // Put the new interval exactly on a tick after the sparse history.
    constant(
        host,
        &off,
        0.,
        1023 + period - ((count + 1) * 1024) % period,
    );
    let scale = host.rate / 44100.;
    let lag = host.desc.latency_at(host.rate) as usize;
    let frames = (3. * scale).ceil() as usize;
    let input: Vec<_> = (1..=frames + lag)
        .map(|i| (i as f64 / scale / 16.).min(0.5))
        .collect();
    let mut left = input.clone();
    let mut right: Vec<_> = input.iter().map(|x| -x).collect();
    host.render(&on, &mut left, &mut right);
    // A fresh one-tick interval has no predecessor. During the fade
    // only the difference from the aligned dry path is reconstructed.
    let mut last = 0.;
    let delta: Vec<_> = (0..28)
        .map(|tick| {
            let x = window::sample(&input, f64::from(tick) * scale, scale);
            let k = f64::from(tick + 1);
            let mix = k * 500. / 44100.;
            let y = last * mix + x * (k / 88. - mix);
            last = x;
            y
        })
        .collect();
    for i in 0..frames {
        let dry = 1. - (i + 1) as f64 / (host.rate * 0.002).floor();
        let expected = input[i] * dry + window::sample(&delta, i as f64 / scale, 1.);
        assert!(
            (left[i + lag] - expected).abs() < 1e-6 && (right[i + lag] + expected).abs() < 1e-6,
            "at {i} got {} vs expected {expected}",
            left[i + lag]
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
    // Finish both transitions before testing the clock. During the
    // fade the dry path and the retiring bass correction are still live.
    constant(host, &[1., 0.8125, 0., 1.], 0., 128);
    // The newest point in Bright has zero weight at a clock crossing.
    // Hold that exact output while the second Bassis stage is bypassed.
    constant(host, &[1., 0.8125, 0., 1.], 0.5, 1);
    silent_clock_output(host, &[0.01, 1., 0.5, 1.], 8);
}

fn square_holds_the_previous_sample(host: &mut Offline<'_>) {
    host.reset();
    constant(host, &[1., 1., 0., 1., 0.5, 1.], 0.125, 1024);
    // Finish the Bass Cut fade before starting the capture clock.
    constant(host, &[1., 1., 0., 1., 0., 1.], 0.125, 128);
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
    // Compare settled settings on both sides of the bypass.
    let resumed = constant(host, &on, 0., 128);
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

    // Put the falling and rising control edges on design ticks 34
    // apart. Keep the initial plateau constant through the right half
    // of the input window so that both capture points are fully charged.
    let flat = [1., 1., 0., 1.];
    let slow = [0.01, 0., 1., 1.];
    let falling = [1., 0., 0., 1.];
    let scale = host.rate / 44100.;
    let period = (host.rate / 300.) as usize;
    let lag = host.desc.latency_at(host.rate) as usize;
    let gap = (34. * scale) as usize;
    host.reset();
    constant(host, &flat, 0.5, period);
    constant(host, &slow, 0.5, period);
    constant(host, &slow, 0., period * 28);
    let mut output = vec![0.; period + lag];
    let mut right = output.clone();
    host.render(&falling, &mut output[..gap], &mut right[..gap]);
    host.render(&both, &mut output[gap..], &mut right[gap..]);

    let mut reference = Vst3::with_capacity(host.desc, 1024).expect("design clock");
    let mut design = Vec::new();
    for (controls, x, n) in [
        (&flat, 0.5, 147),
        (&slow, 0.5, 147),
        (&slow, 0., 147 * 28),
        (&falling, 0., 34),
        (&both, 0., 147),
    ] {
        for start in (0..n).step_by(1024) {
            let frames = (n - start).min(1024);
            let mut left = vec![x; frames];
            reference.process(44100., controls, &mut left, &mut vec![-x; frames]);
            design.extend(left);
        }
    }
    let origin = 147 * 30;
    for (i, x) in output[lag..].iter().enumerate() {
        let expected = window::sample(&design, f64::from(origin) + i as f64 / scale, 1.);
        assert!(
            (x - expected).abs() < 1e-6,
            "frame {i}, got {x} vs {expected}"
        );
    }
}
