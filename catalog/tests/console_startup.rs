//! Silence and pan must be correct on the first note in a loaded session.
#![forbid(unsafe_code)]
use airwindows_catalog::CATALOG;
use airwindows_dsp::{Descriptor, Effect};

const CONSOLES: [&str; 26] = [
    "Console6Channel",
    "Console8BussOut",
    "Console8ChannelOut",
    "Console8LiteBuss",
    "Console8LiteChannel",
    "Console8SubOut",
    "Console9Buss",
    "Console9BussMono",
    "Console9Channel",
    "Console9ChannelMono",
    "ConsoleHBuss",
    "ConsoleHChannel",
    "ConsoleHPre",
    "ConsoleLABuss",
    "ConsoleLAChannel",
    "ConsoleMCBuss",
    "ConsoleMCChannel",
    "ConsoleMDBuss",
    "ConsoleMDChannel",
    "ConsoleX2Buss",
    "ConsoleX2Channel",
    "ConsoleX2Pre",
    "ConsoleXBuss",
    "ConsoleXChannel",
    "ConsoleXPre",
    "X2Buss",
];

fn find(name: &str) -> &'static Descriptor {
    CATALOG
        .iter()
        .find(|d| d.name == name)
        .expect("registered console")
}

fn render(
    fx: &mut dyn Effect,
    single: bool,
    rate: f64,
    p: &[f32],
    block: usize,
) -> [[f64; 512]; 2] {
    let mut left = [0.125; 512];
    let mut right = [-0.0625; 512];
    for (l, r) in left.chunks_mut(block).zip(right.chunks_mut(block)) {
        if single {
            fx.process_f32(rate, p, l, r);
        } else {
            fx.process(rate, p, l, r);
        }
    }
    [left, right]
}

fn settings(desc: &Descriptor) -> Vec<f32> {
    desc.params.iter().map(|p| p.default).collect()
}

#[test]
fn a_muted_preset_keeps_the_first_buffer_quiet() {
    for name in CONSOLES {
        let d = find(name);
        let gain = d
            .params
            .iter()
            .position(|p| matches!(p.name, "Input" | "Fader" | "Master"))
            .expect("level");
        let mut muted = settings(d);
        muted[gain] = 0.;
        for single in [false, true] {
            for rate in [44_100., 192_000.] {
                let mut processor = (d.create)();
                let first = render(&mut *processor, single, rate, &muted, 512);
                assert!(
                    first.iter().flatten().all(|x| x.abs() < 1e-6),
                    "{name} single={single} at {rate} Hz"
                );
                let opening = render(&mut *processor, single, rate, &settings(d), 512);
                assert!(opening[0][0].abs() < 0.002, "{name} jumped to full gain");
                assert!(
                    opening[0].iter().any(|x| x.abs() > 0.005),
                    "{name} never opened"
                );
                processor.reset();
                assert_eq!(
                    first,
                    render(&mut *processor, single, rate, &muted, 512),
                    "{name} reset"
                );
            }
        }
    }
}

#[test]
fn pan_and_fader_are_at_their_targets_from_the_first_sample() {
    for name in CONSOLES {
        let d = find(name);
        let mut controls = settings(d);
        if let Some(pan) = d.params.iter().position(|p| p.name == "Pan") {
            controls[pan] = 0.18;
        }
        for rate in [44_100., 192_000.] {
            for single in [false, true] {
                let full = render(&mut *(d.create)(), single, rate, &controls, 512);
                let split = render(&mut *(d.create)(), single, rate, &controls, 1);
                for (a, b) in full.iter().zip(&split) {
                    let mismatch = a.iter().zip(b).position(|(x, y)| {
                        !x.is_finite() || !y.is_finite() || (x - y).abs() > 1e-7
                    });
                    assert_eq!(mismatch, None, "{name} single={single} at {rate} Hz");
                }
            }
        }
    }
}

#[test]
fn standalone_x2_buss_does_not_decode_an_ordinary_mix() {
    let d = find("X2Buss");
    let controls = settings(d);
    for single in [false, true] {
        for rate in [44_100., 88_200., 192_000.] {
            let mut processor = (d.create)();
            let mut l = [0.; 512];
            let mut r = l;
            // Leave the startup block out of this precision check.
            for block in 0..2 {
                if block == 1 {
                    l.fill(0.);
                    r.fill(0.);
                    l[0] = 0.25;
                    r[0] = -0.125;
                }
                if single {
                    processor.process_f32(rate, &controls, &mut l, &mut r);
                } else {
                    processor.process(rate, &controls, &mut l, &mut r);
                }
            }
            assert!(
                (l[1] - 0.25).abs() < 1e-7,
                "left {}, single={single} at {rate}",
                l[1]
            );
            assert!(
                (r[1] + 0.125).abs() < 1e-7,
                "right {}, single={single} at {rate}",
                r[1]
            );
        }
    }
}
