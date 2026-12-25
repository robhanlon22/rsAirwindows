//! Distinguish a processor's own sound from host noise and denormal protection.
use airwindows_processors::{Controls::Shared, Error, Mode, entries};

#[test]
fn only_declared_sources_produce_sound_from_rest() -> Result<(), Error> {
    for entry in entries() {
        let d = entry.descriptor();
        let mut proc = entry.prepare(44100., Mode::Clean)?;
        // Room tone first traverses a delay network. Other sources include
        // clock pulses, DC offset, tape dust and selectable dither algorithms.
        let mut left = vec![0.; if entry.may_generate() { 8192 } else { 512 }];
        let mut right = left.clone();
        let mut generated = false;
        for setting in [None, Some(0.73), Some(0.4), Some(1.)] {
            let controls: Vec<_> = d
                .params
                .iter()
                .map(|p| setting.unwrap_or(p.default))
                .collect();
            proc.reset();
            left.fill(0.);
            right.fill(0.);
            proc.process(Shared(&controls), &mut left, &mut right)?;
            assert!(
                left.iter().chain(&right).all(|x| x.is_finite()),
                "{}",
                d.name
            );
            generated |= left.iter().chain(&right).any(|&x| x != 0.);
            if generated {
                break;
            }
        }
        assert_eq!(generated, entry.may_generate(), "{}", d.name);
    }
    Ok(())
}

#[test]
fn every_advertised_seed_can_change_the_sound_and_replay() -> Result<(), Error> {
    for entry in entries() {
        let mode = Mode::Seeded(0x82f7_3625);
        if entry.rates(mode).is_err() {
            continue;
        }
        let d = entry.descriptor();
        let mut params: Vec<_> = d.params.iter().map(|p| p.default).collect();
        // Open the relevant paths. For example the Mastering family starts
        // in bypass and the clippers need peaks above their thresholds.
        match d.name {
            "Mastering" | "Mastering2" | "MasteringMono" => params.fill(0.4),
            "GalacticVibe" => params.fill(1.),
            "AutoPan" | "BassKit" | "BuildATPDF" | "Deckwrecka" | "Ditherbox" | "DubCenter"
            | "DubSub" | "Flutter" | "Galactic3" | "Silhouette" | "TakeCare" | "TapeDust"
            | "TapeDustFix" | "ToTape6" => params.fill(0.73),
            _ => (),
        }
        let mut plain = entry.prepare(44100., Mode::Clean)?;
        let mut seeded = entry.prepare(44100., mode)?;
        let mut zero = entry.prepare(44100., Mode::Seeded(0))?;
        // ContentHideD changes the wait until the next fade. Wander in the
        // Galactic family changes speed after the first wrap.
        let limit = if d.name == "ContentHideD" {
            210_000
        } else {
            70_000
        };
        let input = |i: usize| {
            [
                ((i * 37 + 41) % 167) as f64 / 61. - 1.4,
                ((i * 57 + 11) % 209) as f64 / 77. - 1.3,
            ]
        };
        let mut difference = None;
        for i in 0..limit {
            let x = input(i);
            let baseline = plain.process_frame(x, Shared(&params))?;
            let a = zero.process_frame(x, Shared(&params))?;
            assert_eq!(
                baseline.map(f64::to_bits),
                a.map(f64::to_bits),
                "zero seed {}",
                d.name
            );
            let b = seeded.process_frame(x, Shared(&params))?;
            if a != b {
                difference = Some((i, b));
                break;
            }
        }
        let (end, expected) =
            difference.unwrap_or_else(|| panic!("unobservable seed in {}", d.name));
        seeded.reset();
        for i in 0..end {
            seeded.process_frame(input(i), Shared(&params))?;
        }
        let replay = seeded.process_frame(input(end), Shared(&params))?;
        assert_eq!(
            replay.map(f64::to_bits),
            expected.map(f64::to_bits),
            "{}",
            d.name
        );
    }
    Ok(())
}

#[cfg(any(feature = "all", feature = "sample_delay"))]
#[test]
fn exact_silence_does_not_gate_pending_delay_samples() -> Result<(), Error> {
    let entry = airwindows_processors::find("SampleDelay").expect("linked");
    let mut proc = entry.prepare(44_100., Mode::Clean)?;
    let controls = Shared(&[0., 1., 0., 1.]);
    let impulse = [0.25, -1e-50];
    assert_eq!(proc.process_frame(impulse, controls)?, [0.; 2]);
    for i in 1..32 {
        let out = proc.process_frame([0.; 2], controls)?;
        assert_eq!(out, if i == 10 { impulse } else { [0.; 2] });
    }
    Ok(())
}
