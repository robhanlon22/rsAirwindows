//! Equal histories with one control edited on opposite sides of a boundary.
use super::{find, load};
use airwindows_host::Vst3;

// Check the whole response to edits that differ by one Float32 step,
// including the end of the control ramps and converter latency.
pub(super) fn neighbor_response(name: &str, index: usize, edge: f32, neighbor: f32, split: bool) {
    neighbor_at(name, index, edge, neighbor, split, 48000.);
}

pub(super) fn neighbor_at(
    name: &str,
    index: usize,
    edge: f32,
    neighbor: f32,
    split: bool,
    rate: f64,
) {
    let d = find(name);
    let warm = (640. * rate / 48000.).round() as usize;
    let len = warm + d.latency_at(rate) as usize + (768. * rate / 48000.).round() as usize;
    let mut fx = load(d);
    let mut params: Vec<_> = d
        .params
        .iter()
        .enumerate()
        .map(|(i, p)| {
            if !split || d.menu_steps(i) > 0 {
                p.default
            } else {
                [0.57, 0.87, 0.75, 0.24, 0.91, 0.43][i % 6]
            }
        })
        .collect();
    for process in [Vst3::process, Vst3::process_f32] {
        let [exact, near] = [edge, neighbor].map(|value| {
            fx.reset();
            let (mut l, mut r): (Vec<_>, Vec<_>) = (0..len)
                .map(|i| {
                    let w = std::f64::consts::TAU * i as f64 / rate;
                    (
                        0.2 * (w * 19780.).sin() + 0.3 * (w * 375.).cos() + 0.4 * (w * 4920.).sin(),
                        0.29 * (w * 17990.).cos() - 0.43 * (w * 270.).sin(),
                    )
                })
                .unzip();
            params[index] = if split { 1. - edge } else { edge };
            process(&mut fx, rate, &params, &mut l[..warm], &mut r[..warm]);
            params[index] = value;
            for (a, b) in l[warm..].chunks_mut(64).zip(r[warm..].chunks_mut(64)) {
                process(&mut fx, rate, &params, a, b);
            }
            [l, r]
        });
        let delta = exact
            .iter()
            .flatten()
            .zip(near.iter().flatten())
            .map(|(a, b)| {
                assert!(a.is_finite() && b.is_finite(), "{name} at {rate} Hz");
                (a - b).abs()
            })
            .fold(0., f64::max);
        assert!(
            delta < 1e-4,
            "{name} {} near {edge} at {rate} Hz, peak {delta}",
            d.params[index].name
        );
    }
}

#[test]
fn zero_drive_and_closed_filters_are_limits_of_their_neighbours() {
    for (name, id) in [
        ("ADClip7", 2),
        ("BigAmp", 0),
        ("LilAmp", 0),
        ("MidAmp", 0),
        ("SingleEndedTriode", 0),
        ("Density3", 1),
        ("Dirt", 2),
        ("Edge", 2),
    ] {
        for split in [false, true] {
            neighbor_response(name, id, 0., f32::MIN_POSITIVE, split);
        }
    }
}

#[test]
fn harmonic_gain_and_peak_integrals_are_continuous_at_exact_intervals() {
    // Huge takes two half-steps and Donut wraps every 64 frames.
    for (name, id, edge) in [("Huge", 1, 0.25_f32), ("Donut", 0, 0.5)] {
        for near in [edge.next_down(), edge.next_up()] {
            neighbor_response(name, id, edge, near, true);
        }
    }
}

#[test]
fn fractional_taps_and_harmonics_meet_at_every_order() {
    for (name, count, power) in [
        ("Creature", 32. * (48_000_f64 / 44_100.).sqrt(), 2.),
        ("Hypersoft", 12., 1.),
        ("Overheads", 16., 7.),
        ("SubTight", 16., 2.),
    ] {
        for n in 1..=count as i32 {
            let edge = (f64::from(n) / count).powf(1. / power) as f32;
            for near in [edge.next_down(), edge.next_up()] {
                if near <= 1. {
                    neighbor_response(name, 1, edge, near, true);
                }
            }
        }
    }
}

#[test]
fn the_restoration_mix_is_continuous_above_the_monitor_switch() {
    for split in [false, true] {
        for (name, slot) in [("DeCrackle", 4), ("DeNoise", 7)] {
            // Exactly zero is the removed signal. Every positive value
            // uses the program mix, including the first MIDI interval.
            for edge in [f32::MIN_POSITIVE, 1. / 127.] {
                neighbor_response(name, slot, edge, edge.next_up(), split);
            }
        }
        for edge in [0.25_f32, 0.50, 0.75, 1.0] {
            neighbor_response("DeCrackle", 1, edge, edge.next_down(), split);
        }
    }
}

#[test]
fn one_corner_clip_keeps_the_live_corner_through_tiny_edits() {
    for split in [false, true] {
        for index in [1, 2] {
            neighbor_response("OneCornerClip", index, 0., f32::MIN_POSITIVE, split);
            neighbor_response("OneCornerClip", index, 0.25, 0.25_f32.next_up(), split);
        }
        neighbor_response("OneCornerClip", 3, 1., 1_f32.next_down(), split);
    }
}

#[test]
fn one_frame_extreme_edits_do_not_kick_the_detector_or_gate() {
    // Use the same signal and processor history for both runs. A return
    // on the next frame can leave a much larger late error than the onset.
    for (name, index, split) in [
        ("ADClip7", 3, true),
        ("BeziComp", 1, true),
        ("BlockParty", 0, false),
        ("ButterComp", 0, false),
        ("DeBess", 4, false),
        ("Desk4", 4, false),
        ("Dynamics3", 0, true),
        ("EverySlew", 2, true),
        ("Fracture2", 0, true),
        ("Gatelinked", 0, true),
        ("Gatelope", 0, true),
        ("Hypersoft", 0, false),
        ("Logical4", 3, false),
        ("MultiBandDistortion", 8, true),
        ("OneCornerClip", 0, false),
        ("Point", 1, false),
        ("PowerSag", 1, true),
        ("PowerSag2", 0, true),
        ("Slew4", 0, false),
        ("StoneFireComp", 9, true),
    ] {
        let desc = find(name);
        let mut effect = load(desc);
        let mut settings: Vec<_> = desc
            .params
            .iter()
            .enumerate()
            .map(|(i, p)| {
                if split && desc.menu_steps(i) == 0 {
                    [0.57, 0.87, 0.75, 0.24, 0.91, 0.43][i % 6]
                } else {
                    p.default
                }
            })
            .collect();
        for rate in [44100., 48000., 96000., 192000.] {
            let lag = desc.latency_at(rate) as usize;
            let pre = lag + (rate * 0.019) as usize;
            let end = pre + lag + (rate * 0.008) as usize;
            let input: (Vec<_>, Vec<_>) = (0..end)
                .map(|i| {
                    let t = std::f64::consts::TAU * i as f64 / rate;
                    (
                        0.21 * (t * 133.).sin()
                            + 0.135 * (t * 1601.).cos()
                            + 0.087 * (t * 9793.).sin(),
                        -0.24 * (t * 113.).cos() + 0.133 * (t * 619.).sin(),
                    )
                })
                .unzip();
            for process in [Vst3::process, Vst3::process_f32] {
                for start in [0., 1.] {
                    let [baseline, pulse] = [start, 1. - start].map(|target| {
                        let (mut l, mut r) = input.clone();
                        effect.reset();
                        settings[index] = start;
                        process(&mut effect, rate, &settings, &mut l[..pre], &mut r[..pre]);
                        settings[index] = target;
                        process(
                            &mut effect,
                            rate,
                            &settings,
                            &mut l[pre..=pre],
                            &mut r[pre..=pre],
                        );
                        settings[index] = start;
                        process(
                            &mut effect,
                            rate,
                            &settings,
                            &mut l[pre + 1..],
                            &mut r[pre + 1..],
                        );
                        [l, r]
                    });
                    for (held, changed) in baseline.into_iter().zip(pulse) {
                        let mut last = 0.;
                        for i in pre..end {
                            let delta = changed[i] - held[i];
                            let limit = if i == pre { 0.01 } else { 0.03 };
                            assert!(
                                delta.abs() < limit && (delta - last).abs() < 0.03,
                                "{name} {index} from {start} at {rate} frame {}: {delta} after {last}",
                                i - pre
                            );
                            last = delta;
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn reducer_bypass_matches_the_quiet_end_of_the_live_clock() {
    for rate in [44_100., 48_000., 96_000.] {
        for split in [false, true] {
            for (name, slot) in [("DeRez4", 0), ("DeRez4", 2), ("DeRez5", 4)] {
                neighbor_at(name, slot, 0., f32::MIN_POSITIVE, split, rate);
            }
            for slot in [0, 1] {
                neighbor_at("DeRez5", slot, 1., 1_f32.next_down(), split, rate);
            }
        }
    }
}
