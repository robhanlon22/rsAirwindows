//! A closed tape filter must release its last sample on silence.
#![forbid(unsafe_code)]
use airwindows_catalog::CATALOG;
use airwindows_dsp::Descriptor;

fn close_filter(desc: &Descriptor, name: &str, end: f32, rate: f64, single: bool) -> f64 {
    let mut params: Vec<_> = desc
        .params
        .iter()
        .map(|p| match p.name {
            // Keep the tape motion still and isolate the emphasis path from
            // the separate high-pass stage driven by the head bump.
            "Flutter" | "HeadBmp" => 0.0,
            _ => p.default,
        })
        .collect();
    let index = desc
        .params
        .iter()
        .position(|p| p.name == name)
        .expect("filter control");
    params[index] = 0.5;
    let mut effect = (desc.create)();
    let mut left = [0.0; 256];
    let mut right = left;
    // Keep rendering through 65,536 silent frames so the resonant
    // head bump has time to decay even at 192 kHz.
    for block in 0..2 + 256 {
        if block < 2 {
            for (i, (l, r)) in left.iter_mut().zip(&mut right).enumerate() {
                *l = 0.5 * (i as f64 * 0.024).sin();
                *r = -0.75 * *l;
            }
        } else {
            params[index] = end;
            left.fill(0.0);
            right.fill(0.0);
        }
        if single {
            effect.process_f32(rate, &params, &mut left, &mut right);
        } else {
            effect.process(rate, &params, &mut left, &mut right);
        }
        assert!(
            left.iter().chain(&right).all(|x| x.is_finite()),
            "{} {name} at {end}, {rate}Hz, single={single}, block={block}",
            desc.name
        );
    }
    left.iter()
        .chain(&right)
        .map(|x| x.abs())
        .fold(0.0_f64, f64::max)
}

fn check(names: &[&str], controls: &[(&str, f32)]) {
    for &name in names {
        let desc = CATALOG
            .iter()
            .find(|d| d.name == name)
            .expect("tape processor");
        for &(control, end) in controls {
            for rate in [44_100.0, 192_000.0] {
                for single in [false, true] {
                    let peak = close_filter(desc, control, end, rate, single);
                    assert!(
                        peak < 1.0e-5,
                        "{name} {control}={end} at {rate}Hz, single={single}, peak={peak}"
                    );
                }
            }
        }
    }
}

#[test]
fn encoding_and_decoding_release_the_last_sample_on_silence() {
    check(
        &["Dubly2", "ToTape7", "ToTape7Mono"],
        &[("EncFreq", 0.0), ("DecFreq", 0.0)],
    );
    check(
        &["Dubly3", "ToTape8", "ToTape8Mono", "ToTape9", "ToTape9Mono"],
        &[("Shape", 0.0), ("Shape", 1.0)],
    );
}

#[test]
fn maximum_head_bump_releases_the_sub_filter() {
    check(
        &["ToTape7", "ToTape7Mono", "ToTape8", "ToTape8Mono"],
        &[("HeadBmp", 1.0)],
    );
}
