//! Leave the upstream filter statements and rotation intact. Adjust
//! their incoming delays and retain the outgoing bank during bypass.
use super::{blocks, replace, source_changed, unique_offset};
use std::{fmt::Write as _, io};

pub(super) fn applies(name: &str) -> bool {
    matches!(
        name,
        "EQ" | "CStrip" | "CStrip2" | "Density3" | "Capacitor" | "Capacitor2" | "VoiceTrick"
    )
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    if !applies(name) {
        return Ok(());
    }
    match name {
        "Density3" => return density(name, source),
        "EQ" | "CStrip" => {
            replace(
                name,
                source,
                "(((G*G*1570.0)+30.0)*1.0)/overallscale",
                1,
                "(((G*G*1570.0)+30.0)*1.0)/44100.",
            )?;
            strip(name, source, "Highpass", &["iirAmountD"])?;
            strip(name, source, "Lowpass", &["iirAmountC"])?;
        }
        "CStrip2" => strip(
            name,
            source,
            "Capacitor",
            &["highpassAmount", "lowpassAmount"],
        )?,
        _ => {}
    }
    // Each case contains a full-rate section, one of a pair,
    // and one of three rotating sections.
    if !matches!(name, "EQ" | "CStrip") {
        let lanes: &[&str] = if name == "VoiceTrick" {
            &[""]
        } else {
            &["L", "R"]
        };
        for &side in lanes {
            let local = if name == "Capacitor2" { side } else { "" };
            for (code, occurrences) in [('A', 6), ('B', 3), ('C', 3), ('D', 2), ('E', 2), ('F', 2)]
            {
                for (filter, amount, op) in
                    [("Highpass", "highpass", "-="), ("Lowpass", "lowpass", "=")]
                {
                    if name == "VoiceTrick" && filter == "Highpass" {
                        continue;
                    }
                    let state = format!("iir{filter}{code}{side}");
                    let coef = format!("{amount}Amount{local}");
                    let feedback = if name == "CStrip2" {
                        format!("(1.0-{coef})")
                    } else {
                        format!("inv{filter}{local}")
                    };
                    let tap = format!("inputSample{side}");
                    let line = format!(
                        "{state} = ({state} * {feedback}) + ({tap} * {coef}); {tap} {op} {state};"
                    );
                    replace(
                        name,
                        source,
                        &line,
                        occurrences,
                        &format!(
                            "{{ PoleDelay pole({state},{tap},{coef},getSampleRate()); {line} }}"
                        ),
                    )?;
                }
            }
        }
    }
    Ok(())
}

fn strip(name: &str, source: &mut String, bank: &str, coefficients: &[&str]) -> io::Result<()> {
    let mut before = String::new();
    let mut after = String::new();
    let capacitor = bank == "Capacitor";
    let mut setup = String::new();
    let mut idle = String::new();
    for &coef in coefficients {
        writeln!(
            before,
            "static ControlRamp {coef}Ramp;
             if (engage{bank}) {coef}Ramp.follow({coef},int(getSampleRate()*0.002));
             if (mix{bank} == 0.) {coef}Ramp.loaded=false;"
        )
        .expect("write to string");
        writeln!(setup, "double {coef} = {coef}Ramp.current;").expect("write to string");
    }
    for ch in ['L', 'R'] {
        let mut states = Vec::new();
        if capacitor {
            for pass in ["Lowpass", "Highpass"] {
                for code in 'A'..='F' {
                    states.push(format!("&iir{pass}{code}{ch}"));
                }
            }
        } else {
            let pass = bank.to_ascii_lowercase();
            let amount = coefficients[0];
            for code in [
                "AA", "BA", "CA", "DA", "AB", "BB", "CB", "DB", "E", "F", "G",
            ] {
                if bank == "Highpass" && code == "G" {
                    continue;
                }
                let state = format!("{pass}Sample{ch}{code}");
                let declaration = format!(
                    "PoleDelay delay{state}({state},inputSample{ch},{amount},getSampleRate());\n"
                );
                let start = format!("{state} = ({state} * (1");
                let i = unique_offset(name, source, &start)?;
                source.insert_str(i, &declaration);
                states.push(format!("&{state}"));
            }
        }
        writeln!(
            idle,
            "static StripIdle idle{bank}{ch};
             idle{bank}{ch}.advance(engage{bank},inputSample{ch},{{{}}});",
            states.join(",")
        )
        .expect("write to string");
        writeln!(setup, "double prior{ch} = inputSample{ch};").expect("write to string");
        writeln!(
            after,
            "inputSample{ch} = inputSample{ch}*mix{bank}+prior{ch}*(1.-mix{bank});"
        )
        .expect("write to string");
    }
    let marker = "if (fabs(inputSampleL)<1.18e-23)";
    source.insert_str(unique_offset(name, source, marker)?, &idle);
    let guard = format!("if (engage{bank})");
    let index = unique_offset(name, source, &guard)? + guard.len();
    let tail = source[index..].trim_start();
    if !tail.starts_with('{') {
        return Err(source_changed(name, "missing strip filter body"));
    }
    let header = source[index - guard.len()..source.len() - tail.len() + 1].to_owned();
    blocks(name, source, &header, 1, |_, body| {
        Ok(format!(
            "static BypassFade fade{bank};
         double mix{bank}=fade{bank}.follow(engage{bank},getSampleRate());
         {before}
         if (mix{bank}>0.) {{ {setup} {body} {after} }}"
        ))
    })
}

fn density(name: &str, source: &mut String) -> io::Result<()> {
    replace(name, source, "pow(B,3)/overallscale", 1, "pow(B,3)")?;
    replace(
        name,
        source,
        "if (iirAmount == 0.0) {iirSampleL = 0.0; iirSampleR = 0.0;}",
        1,
        "",
    )?;
    let first = unique_offset(name, source, "iirSampleL = (iirSampleL *")?;
    let last = "inputSampleR -= iirSampleR;";
    let end = unique_offset(name, source, last)? + last.len();
    let block = source
        .get(first..end)
        .ok_or_else(|| source_changed(name, "missing density block"))?;
    source.replace_range(
        first..end,
        &format!(
            "static BypassFade fade;
         static ControlRamp frequency;
         double mix=fade.follow(iirAmount>0.,getSampleRate());
         if (iirAmount>0.) frequency.follow(iirAmount,int(getSampleRate()*0.002));
         if (mix>0.) {{
             double iirAmount=frequency.current;
             double l=inputSampleL,r=inputSampleR;
             PoleDelay leftPole(iirSampleL,l,iirAmount,getSampleRate());
             PoleDelay rightPole(iirSampleR,r,iirAmount,getSampleRate());
             {block}
             inputSampleL=l-iirSampleL*mix;
             inputSampleR=r-iirSampleR*mix;
         }} else {{ iirSampleL=iirSampleR=0.; frequency.loaded=false; }}"
        ),
    );
    Ok(())
}
