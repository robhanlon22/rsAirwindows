use super::check_formats;

#[test]
fn auto_pan_starts_at_the_selected_rate() {
    check_formats("AutoPan", |host| {
        for rate in [0., 0.01, 0.1, 0.15, 1.] {
            host.reset();
            let mut left = [0.25; 1024];
            let mut right = left;
            host.render(&[rate, 0.5, 0., 1.], &mut left, &mut right);
            let limit = if rate <= 0.15 { 1e-6 } else { 0.001 };
            for channel in [left, right] {
                assert!((channel[0] - 0.14264).abs() < limit);
                assert!(channel.windows(2).all(|p| (p[1] - p[0]).abs() < limit));
            }
        }
    });
}

#[test]
fn slew4_keeps_cancelling_across_window_wraps() {
    // Test exact comb cancellation on both integer grids. Alternating
    // successive 192 kHz host frames would be a 96 kHz input, far above
    // the physical notch at 22.05 kHz.
    super::check_rates("Slew4", &[44100., 88200., 176400.], |host| {
        let half_period = (host.rate / 44100.) as usize;
        let signal: [f64; 1024] = std::array::from_fn(|i| {
            if (i / half_period).is_multiple_of(2) {
                0.125
            } else {
                -0.125
            }
        });
        for block in 0..16 {
            let mut l = signal;
            let mut r = l.map(|x| -x);
            host.render(&[0.375], &mut l, &mut r);
            if block > 0 {
                assert!(l.iter().chain(&r).all(|x| x.abs() < 1e-7), "block {block}");
            }
        }
    });
}

#[test]
fn pitch_nasty_only_feeds_back_recent_audio() {
    check_formats("PitchNasty", |host| {
        for feedback in [0.999, 1.] {
            host.reset();
            let controls = [0., 0., 1., feedback, 1., 1.];
            for _ in 0..64 {
                let mut left = [0.; 1024];
                let mut right = left;
                host.render(&controls, &mut left, &mut right);
                assert!(
                    left.iter().chain(&right).all(|x| x.abs() < 1e-7),
                    "self-excitation at feedback {feedback}"
                );
            }
            let mut left = [0.125; 1024];
            let mut right = [-0.125; 1024];
            host.render(&controls, &mut left, &mut right);
            assert!(left.iter().any(|&x| x > 0.1) && right.iter().any(|&x| x < -0.1));
        }
        for pitch in [1., 0.5] {
            host.reset();
            let params = |grind| [pitch, pitch, grind, 0., 1., 1.];
            host.render(&params(0.), &mut [0.25; 512], &mut [-0.25; 512]);
            for _ in 0..64 {
                host.render(&params(1.), &mut [0.; 1024], &mut [0.; 1024]);
            }
            if pitch == 1. {
                host.render(&params(1.), &mut [0.; 2], &mut [0.; 2]);
            }
            for _ in 0..6 {
                let mut left = [0.; 1024];
                let mut right = left;
                host.render(&params(0.), &mut left, &mut right);
                assert!(
                    left.iter().chain(&right).all(|x| x.abs() < 1e-6),
                    "old grain at {} Hz, pitch {pitch}",
                    host.rate
                );
            }
        }
    });
}
