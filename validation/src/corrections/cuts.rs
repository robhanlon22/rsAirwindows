//! Independently discharge the temporary C++ filter histories.
use super::check_occurrences;
use std::{fmt::Write as _, io};

#[derive(Clone, Copy)]
pub(super) enum Filter {
    Bass,
    Angle,
    Clip,
    Crossover,
    Fixed,
    Variable,
    Guitar,
    DeEsser,
}

pub(super) fn filter(name: &str) -> Option<Filter> {
    match name {
        "AngleFilter" => Some(Filter::Angle),
        "ADClip7" => Some(Filter::Clip),
        "MultiBandDistortion" => Some(Filter::Crossover),
        "DeEss" | "DeBess" => Some(Filter::DeEsser),
        "ConsoleR" | "ConsoleRMono" => Some(Filter::Bass),
        "Cabs2" | "ConsoleX2Pre" | "ConsoleX2Channel" | "ConsoleHChannel" | "ConsoleHPre" => {
            Some(Filter::Fixed)
        }
        "ConsoleX3" | "ConsoleX3Mono" => Some(Filter::Variable),
        "ChimeyGuitar" | "ChimeyGuitar2" | "PointyGuitar" | "PunchyGuitar" => Some(Filter::Guitar),
        _ => None,
    }
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    let Some(kind) = filter(name) else {
        return Ok(());
    };
    let channels = if name.ends_with("Mono") { "L" } else { "LR" };
    if matches!(kind, Filter::Bass) {
        let amount = "bezier[bezierRetroB]";
        let states = channels.chars().map(|ch| format!("rbSample{ch}"));
        return discharge(name, source, "rbSampleL = (rbSampleL *", amount, states);
    }

    if matches!(kind, Filter::Crossover) {
        let states = ["iirSampleAL", "iirSampleAR", "iirSampleBL", "iirSampleBR"];
        return discharge(
            name,
            source,
            "tempLL = iirSampleAL =",
            "iirAmount",
            states.into_iter().map(String::from),
        );
    }
    if matches!(kind, Filter::Clip) {
        let states = ["iirLowsAL", "iirLowsAR", "iirLowsBL", "iirLowsBR"];
        return discharge(
            name,
            source,
            "iirLowsAL = (iirLowsAL *",
            "calibsubs",
            states.into_iter().map(String::from),
        );
    }
    if matches!(kind, Filter::Variable | Filter::Angle) {
        for ch in channels.chars() {
            let guard = format!("if (fabs(inputSample{ch})<1.18e-23)");
            let count = format!(
                "if (fabs(inputSample{ch}) >= 1.18e-23) silence{ch} = 0;
                else if (silence{ch} <= 2048) ++silence{ch};
                {guard}"
            );
            super::replace(name, source, &guard, 1, &count)?;
        }
    }
    if matches!(kind, Filter::Angle) {
        retire_idle(name, source, "", channels, "poles*32", 32)?;
        for ch in channels.chars() {
            let angle = format!("iirAngle{ch}[count]");
            let marker = format!("{angle} = (");
            let states = [angle, format!("iirPosition{ch}[count]")];
            discharge(
                name,
                source,
                &marker,
                "fmax(primary,FT)",
                states.into_iter(),
            )?;
        }
        return Ok(());
    }
    if matches!(kind, Filter::DeEsser) {
        // Each phase updates only its own low-pass state. Use the
        // unmodulated cutoff, even when the input exceeds unity.
        for phase in ['A', 'B'] {
            for ch in channels.chars() {
                let state = format!("iirSample{phase}{ch}");
                let marker = format!("{state} = ({state} *");
                discharge(name, source, &marker, "iirAmount", std::iter::once(state))?;
            }
        }
        return Ok(());
    }
    if matches!(kind, Filter::Guitar) {
        // The guitar effects run the two channels in separate loops.
        for (band, frequency) in [('B', "lFreq"), ('H', "hFreq")] {
            for ch in channels.chars() {
                let angle = format!("iir{band}Angle{ch}[count]");
                let marker = format!("{angle} = (");
                let states = [angle, format!("iir{band}Position{ch}[count]")];
                discharge(name, source, &marker, frequency, states.into_iter())?;
            }
        }
        return Ok(());
    }

    for band in ['H', 'L'] {
        let states = channels.chars().flat_map(|ch| {
            [
                format!("iir{band}Angle{ch}[count]"),
                format!("iir{band}Position{ch}[count]"),
            ]
        });
        let frequency = if matches!(kind, Filter::Variable) {
            retire_idle(
                name,
                source,
                &band.to_string(),
                channels,
                &format!("{band}poles"),
                28,
            )?;
            format!("bezier[bezier{band}Freq]")
        } else {
            format!("{}Freq", band.to_ascii_lowercase())
        };
        let marker = format!("iir{band}AngleL[count] = (");
        let amount = if name.starts_with("Console") {
            format!("({frequency}*0.02)")
        } else {
            frequency
        };
        discharge(name, source, &marker, &amount, states)?;
    }
    Ok(())
}

pub(super) fn discharge(
    name: &str,
    source: &mut String,
    marker: &str,
    amount: &str,
    states: impl Iterator<Item = String>,
) -> io::Result<()> {
    check_occurrences(name, source, marker, 1)?;
    let mut body = String::new();
    for state in states {
        writeln!(
            body,
            "{state} = fabs({state}) < 1e-30 ? 0.0 : {state} * keep;"
        )
        .expect("writing to a string cannot fail");
    }
    let update = format!(
        "if ({amount} < 2e-5) {{
            const double t = 1.0 - {amount} / 2e-5;
            const double keep = 1.0 - t*t / 128.0;
            {body}
        }}
        {marker}"
    );
    *source = source.replacen(marker, &update, 1);
    Ok(())
}

/// The test host counts each inactive frame directly. Rust uses timestamps.
fn retire_idle(
    name: &str,
    source: &mut String,
    band: &str,
    channels: &str,
    poles: &str,
    capacity: usize,
) -> io::Result<()> {
    let marker = format!("for(int count = 0; count < {poles}; count++) {{");
    check_occurrences(name, source, &marker, 1)?;
    let mut clear = String::new();
    let mut release = String::new();
    for ch in channels.chars() {
        for component in ["Angle", "Position"] {
            let state = format!("iir{band}{component}{ch}[count]");
            writeln!(clear, "{state} = 0.0;").expect("writing to a string cannot fail");
            writeln!(release, "if (silence{ch} > 2048) {state} *= 127.0 / 128.0;")
                .expect("writing to a string cannot fail");
        }
    }
    let update = format!(
        "for (int count=(int)ceil({poles}); count<{capacity}; ++count) {{
            if (idle{band}[count] >= 2048) continue;
            if (++idle{band}[count] == 2048) {{ {clear} }}
            else {{ {release} }}
        }}
        {marker}
        idle{band}[count] = 0;"
    );
    *source = source.replacen(&marker, &update, 1);
    Ok(())
}
