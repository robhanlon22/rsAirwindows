//! Check the 26-pole bass cuts, their resonators and the tape roll-off.
#![forbid(unsafe_code)]
use airwindows_dsp::Descriptor;
use std::f64::consts::TAU;

/// Play a note, move the controls during the pause, then restore them.
/// A muted output during the pause alone cannot detect a frozen filter.
fn check_pause(d: &Descriptor, playing: &[f32], paused: &[f32]) {
    for single in [false, true] {
        for rate in [44_100., 192_000.] {
            let mut effect = (d.create)();
            let mut peak = 0f64;
            for block in 0..284 {
                let mut left = [0.; 256];
                if block < 16 {
                    for (i, x) in left.iter_mut().enumerate() {
                        let t = TAU * (block * 256 + i) as f64 / rate;
                        *x = 0.8 * (71. * t + 1.7).cos();
                    }
                }
                let mut right = left.map(|x| -0.3 * x);
                let controls = if (16..272).contains(&block) {
                    paused
                } else {
                    playing
                };
                if single {
                    effect.process_f32(rate, controls, &mut left, &mut right);
                } else {
                    effect.process(rate, controls, &mut left, &mut right);
                }
                for x in left.into_iter().chain(right) {
                    assert!(x.is_finite());
                    if block < 16 {
                        peak = peak.max(x.abs());
                    } else if block >= 268 {
                        assert!(
                            x.abs() < 1e-6,
                            "{} {rate}Hz, single={single}, {paused:?}, block={block}, x={x}",
                            d.name
                        );
                    }
                }
            }
            assert!(peak > 0.05, "{} did not excite the filter", d.name);
        }
    }
}

#[test]
fn bass_amp_releases_both_voices_while_their_controls_are_down() {
    let playing = [0.75, 0., 0.75, 1.];
    for paused in [playing, [0.75, 0., 0., 0.]] {
        check_pause(&rs_bass_amp::DESCRIPTOR, &playing, &paused);
    }
}

#[test]
fn deckwrecka_stops_ringing_with_wreck_raised_or_lowered() {
    for wreck in [0., 1.] {
        check_pause(&rs_deckwrecka::DESCRIPTOR, &[1.], &[wreck]);
    }
}

#[test]
fn from_tape_releases_both_closed_and_almost_closed_filters() {
    let playing = [0.5, 0.3, 0.5, 0.5, 1.];
    let near = 1. - f32::EPSILON;
    for (softer, weight) in [(1., 0.5), (0.3, 1.), (near, near)] {
        check_pause(
            &rs_from_tape::DESCRIPTOR,
            &playing,
            &[0.5, softer, weight, 0.5, 1.],
        );
    }
}

#[test]
fn to_tape5_releases_the_old_head_bump_across_a_change_in_delay_length() {
    let playing = [0.25, 0., 1., 0., 1., 1.];
    for paused in [playing, [0.25, 0., 0., 0., 1., 1.]] {
        check_pause(&rs_to_tape5::DESCRIPTOR, &playing, &paused);
    }
}

#[test]
fn to_tape5_hears_quiet_input_without_holding_a_loud_note() {
    let mut fx = (rs_to_tape5::DESCRIPTOR.create)();
    let mut peak = 0f64;
    for block in 0..400 {
        let amplitude = if block < 64 { 0.8 } else { 1e-5 };
        let mut left = std::array::from_fn::<_, 256, _>(|i| {
            amplitude * (71. * TAU * (block * 256 + i) as f64 / 192_000.).sin()
        });
        let mut right = left;
        fx.process(192_000., &[1.; 6], &mut left, &mut right);
        if block >= 384 {
            for x in left.into_iter().chain(right) {
                assert!(x.is_finite());
                peak = peak.max(x.abs());
            }
        }
    }
    assert!((1e-5..0.005).contains(&peak), "peak={peak}");
}
