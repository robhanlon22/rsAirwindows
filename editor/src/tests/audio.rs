//! Exercise the same kernels and effect wrapper used by the three formats.
use crate::{EDITOR, layout::consoles};
use airwindows_dsp::{Effect, Metadata};
use airwindows_panel::{Factory, Feed};
use std::sync::Arc;

pub(super) fn activate(desc: &Metadata, rate: f64) -> Box<dyn Effect> {
    let entry = airwindows_processors::find(desc.name).expect("console feature");
    (entry.descriptor().activate)(rate)
}

fn run(desc: &Metadata, rate: f64, single: bool) {
    let feed = Factory::stream(Some(EDITOR), desc);
    let expected_meter = !matches!(desc.name, "ConsoleR" | "ConsoleRMono");
    assert_eq!(feed.is_some(), expected_meter);
    let mut observed = Feed::observe(feed.as_ref(), activate(desc, rate));
    let mut reference = activate(desc, rate);
    let mut reader = Feed::subscribe(feed.as_ref());
    let mut controls: Vec<_> = desc.params.iter().map(|p| p.default).collect();
    let mut count = 0;
    let mut peak = 0_f32;
    let mut clock = 0;
    for block in 0..80 {
        let n = [1, 128, 491, 257][block % 4];
        if block == 20 {
            controls[1] = 0.67;
            if desc.name.starts_with("ConsoleX3") {
                controls[15] = 0.75;
            }
        }
        if block == 65 && desc.name.starts_with("ConsoleX3") {
            controls[15] = 0.;
        }
        if block == 48 {
            observed.reset();
            reference.reset();
        }
        let mut l: Vec<_> = (clock..clock + n)
            .map(|k| (f64::from(k) * 0.031).sin() * 0.2)
            .collect();
        let mut r: Vec<_> = l.iter().map(|x| x * -0.6).collect();
        let mut a = l.clone();
        let mut b = r.clone();
        let render = |effect: &mut dyn Effect, left: &mut [f64], right: &mut [f64]| {
            effect.set_block_tail(if n == 1 { 128 } else { 0 });
            if single {
                effect.process_f32(rate, &controls, left, right);
            } else {
                effect.process(rate, &controls, left, right);
            }
        };
        render(&mut *reference, &mut a, &mut b);
        let activity = allocation_counter::measure(|| render(&mut *observed, &mut l, &mut r));
        assert_eq!(activity.count_total, 0, "{} at {rate}", desc.name);
        assert_eq!((l, r), (a, b), "{} at {rate}, block {block}", desc.name);
        reader.drain(|f| {
            count += 1;
            peak = peak.max(f.peak[0]);
            for value in f
                .peak
                .into_iter()
                .chain(f.rms)
                .chain(f.zero)
                .chain(f.slew)
                .chain(f.lights)
            {
                assert!(value.is_finite() && value >= 0., "{} at {rate}", desc.name);
            }
            assert!(f.zero[0] > 0. && f.zero[1] > 0.);
        });
        clock += n;
    }
    if expected_meter {
        assert!(
            count >= 1 && peak > 0.001,
            "no active meter on {} at {rate}",
            desc.name
        );
    } else {
        assert_eq!(count, 0);
    }
    drop(reader);
    assert!(feed.as_ref().is_none_or(|s| !s.observed()));
}

#[test]
fn metering_is_bit_transparent_allocation_free_and_on_the_design_clock() {
    for desc in consoles() {
        for (rate, single) in [
            (44100., true),
            (50003., false),
            (96000., false),
            (192000., true),
        ] {
            run(desc, rate, single);
        }
    }
}

#[test]
fn x3_lamps_precede_their_controls_while_the_graph_follows_the_fader() {
    for desc in consoles().filter(|d| d.name.starts_with("ConsoleX3")) {
        let render = |trim, fader| {
            let feed = Factory::stream(Some(EDITOR), desc);
            let mut reader = Feed::subscribe(feed.as_ref());
            let mut effect = Feed::observe(feed.as_ref(), activate(desc, 96_000.));
            let mut params: Vec<_> = desc.params.iter().map(|p| p.default).collect();
            params[12] = trim;
            *params.last_mut().expect("fader") = fader;
            let mut reading = None;
            for _ in 0..3 {
                let mut left = vec![0.125; 4096];
                let mut right = vec![-0.125; 4096];
                effect.process(96_000., &params, &mut left, &mut right);
                reader.drain(|value| reading = Some(value));
            }
            reading.expect("active display")
        };
        let open = render(0.5, 1.);
        let closed = render(0.5, 0.);
        let trim = render(0.8, 1.);
        assert_eq!(open.lights[0], 0.5);
        assert_eq!(open.lights[0], trim.lights[0]);
        assert!(open.lights[3] > 0.);
        assert_eq!(open.lights[3], closed.lights[3]);
        assert!(open.peak[0] > 0. && closed.peak[0] < 1e-7);
        assert_eq!(open.lights[2], 0.);
    }
}

#[test]
fn x3_tape_lamp_measures_the_drive_signal_and_clears_after_bypass() {
    for desc in consoles().filter(|d| d.name.starts_with("ConsoleX3")) {
        for single in [true, false] {
            let feed = Factory::stream(Some(EDITOR), desc);
            let mut reader = Feed::subscribe(feed.as_ref());
            let mut effect = Feed::observe(feed.as_ref(), activate(desc, 96_000.));
            let mut params: Vec<_> = desc.params.iter().map(|p| p.default).collect();
            // Mute the output. The lamp measures the tape stage before the fader.
            *params.last_mut().expect("fader") = 0.;
            let mut level = |drive, input| {
                params[15] = drive;
                let mut reading = None;
                for _ in 0..3 {
                    let mut left = vec![0.; 4096];
                    let mut right = vec![input; 4096];
                    if single {
                        effect.process_f32(96_000., &params, &mut left, &mut right);
                    } else {
                        effect.process(96_000., &params, &mut left, &mut right);
                    }
                    reader.drain(|value| reading = Some(value.lights[2]));
                }
                reading.expect("tape meter")
            };
            assert_eq!(level(0., 0.125), 0.);
            assert_eq!(level(0.5, 0.), 0.);
            let quiet = level(0.5, 0.0625);
            let loud = level(0.5, 0.125);
            assert!(quiet > 0. && loud > quiet, "{}: {quiet} {loud}", desc.name);
            assert!(level(1., 0.125) > loud);
            assert_eq!(level(0., 0.125), 0.);
        }
    }
}

#[test]
fn a_sibling_does_not_publish_to_another_window() {
    let desc = consoles().find(|e| e.name == "ConsoleX3").expect("X3");
    let a = Arc::new(Feed::default());
    let b = Arc::new(Feed::default());
    let mut active = Feed::subscribe(Some(&a));
    let mut other = Feed::subscribe(Some(&b));
    let mut effect = Feed::observe(Some(&a), activate(desc, 96000.));
    let values: Vec<_> = desc.params.iter().map(|p| p.default).collect();
    effect.process_widened_f32(96000., &values, &mut vec![0.2; 5000], &mut vec![-0.2; 5000]);
    let mut count = 0;
    active.drain(|_| count += 1);
    assert_eq!(count, 1);
    other.drain(|_| panic!("meter crossed instances"));
}

// Exercise the same DSP tap, bounded queue and time base as an open window.
// This deterministic test vector is used only to draw the meter previews.
#[cfg(target_os = "macos")]
pub(super) fn populate(desk: &mut crate::desk::Desk) {
    let desc = desk.panel.desc;
    let Some(feed) = Factory::stream(Some(EDITOR), desc) else {
        return;
    };
    let mut effect = Feed::observe(Some(&feed), activate(desc, 96_000.));
    desk.panel.reader = Feed::subscribe(Some(&feed));
    if desc.name.starts_with("ConsoleX3") {
        // Drive the tape stage at +6 dB. The panel and the audio processor
        // must use the same control values in the published capture.
        desk.panel.value = Box::new(move |i| match i {
            15 => 1. / 3.,
            _ => desc.params[i].default,
        });
    }
    let params: Vec<_> = (0..desc.params.len()).map(&desk.panel.value).collect();
    let mut seed = 3591_u32;
    let mut prev = [0.; 2];
    let mut left = vec![0.; 4096];
    let mut right = vec![0.; 4096];
    let columns = if desc.name.starts_with("ConsoleX")
        && !desc.name.starts_with("ConsoleX2")
        && !desc.name.starts_with("ConsoleX3")
    {
        96
    } else {
        (desk.layout.meter.w * 0.68) as usize
    };
    for i in 0..columns {
        // Sweep correlation and level independently. Keep most windows
        // below full scale and exercise the clip indicator briefly.
        let x = i as f64;
        let alpha = 0.0015 * 300_f64.powf((x / 57.).sin() * 0.5 + 0.5);
        let level = if (180..187).contains(&i) {
            0.96
        } else {
            0.11 + 0.07 * (x / 21.).sin() + 0.02 * (x / 4.).cos() + 0.02 * (x / 11.).sin()
        };
        let mut sample = |ch: usize| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let raw = f64::from(seed) / f64::from(u32::MAX) * 2. - 1.;
            prev[ch] += alpha * (raw - prev[ch]);
            prev[ch] * level / alpha.sqrt()
        };
        for (l, r) in left.iter_mut().zip(&mut right) {
            *l = sample(0);
            *r = sample(1);
        }
        effect.process(96_000., &params, &mut left, &mut right);
        assert!(desk.refresh(), "{} missing increment {i}", desc.name);
    }
    if desc.name.starts_with("ConsoleX3") {
        assert!(desk.lights[2] > 0.);
    }
}
