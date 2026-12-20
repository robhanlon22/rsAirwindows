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
        ("Creature", 32, 2.),
        ("Hypersoft", 12, 1.),
        ("Overheads", 16, 7.),
        ("SubTight", 16, 2.),
    ] {
        for n in 1..=count {
            let edge = (f64::from(n) / f64::from(count)).powf(1. / power) as f32;
            for near in [edge.next_down(), edge.next_up()] {
                if near <= 1. {
                    neighbor_response(name, 1, edge, near, true);
                }
            }
        }
    }
}

#[test]
fn the_restoration_monitor_and_window_have_no_hidden_switch() {
    for split in [false, true] {
        for (name, slot) in [("DeCrackle", 4), ("DeNoise", 7)] {
            neighbor_response(name, slot, 0., f32::MIN_POSITIVE, split);
        }
        for edge in [0.25_f32, 0.50, 0.75, 1.0] {
            neighbor_response("DeCrackle", 1, edge, edge.next_down(), split);
        }
    }
}
