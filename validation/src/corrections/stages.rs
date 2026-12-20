//! Retain the original pole and shaper calculations. Accumulate each
//! complete stage's contribution outside those calculations.
use super::{check_occurrences, replace, source_changed};
use std::{fmt::Write as _, io};

pub(super) fn applies(name: &str) -> bool {
    matches!(
        name,
        "AngleEQ"
            | "ChimeyGuitar"
            | "ChimeyGuitar2"
            | "PointyGuitar"
            | "PunchyGuitar"
            | "PointyDeluxe"
            | "PunchyDeluxe"
    )
}

// These pinned loops contain nested braces and line comments. Reject a
// changed loop count or missing closing brace before writing the fixture.
fn loops(
    name: &str,
    source: &mut String,
    header: &str,
    count: usize,
    mut edit: impl FnMut(usize, &str) -> io::Result<String>,
) -> io::Result<()> {
    check_occurrences(name, source, header, count)?;
    let mut cursor = 0;
    for index in 0..count {
        let start = cursor
            + source[cursor..]
                .find(header)
                .ok_or_else(|| source_changed(name, header))?;
        let begin = start + header.len();
        let mut nesting = 1;
        let mut offset = begin;
        let mut end = None;
        'lines: for line in source[begin..].split_inclusive('\n') {
            let code = line.split_once("//").map_or(line, |(code, _)| code);
            for (i, ch) in code.char_indices() {
                match ch {
                    '{' => nesting += 1,
                    '}' => nesting -= 1,
                    _ => continue,
                }
                if nesting == 0 {
                    end = Some(offset + i);
                    break 'lines;
                }
            }
            offset += line.len();
        }
        let end = end.ok_or_else(|| source_changed(name, "unclosed stage loop"))?;
        let replacement = edit(index, &source[begin..end])?;
        source.replace_range(start..=end, &replacement);
        cursor = start + replacement.len();
    }
    Ok(())
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    if !applies(name) {
        return Ok(());
    }
    let deluxe = name.ends_with("Deluxe");
    let marker = "double inputSampleL = *in1;";
    let mut settings = String::from(
        "const double stageRate = getSampleRate();
         const int stageTime = int(stageRate * 0.002);\n",
    );
    let targets: &[&str] = match name {
        "AngleEQ" => &["highVol", "midVol", "lowVol", "wet", "dry"],
        "ChimeyGuitar" | "ChimeyGuitar2" => &["output"],
        _ if deluxe => &["drive", "pad"],
        _ => &["drive", "output"],
    };
    for target in targets {
        writeln!(
            &mut settings,
            "static ControlRamp ramp{target};
             double target{target} = {target};
             double {target} = ramp{target}.follow(target{target},stageTime);"
        )
        .expect("write to string");
    }
    if name != "AngleEQ" {
        let bands = if deluxe { 13 } else { 10 };
        writeln!(
            &mut settings,
            "static ControlRamp bandRamps[{bands}];
             const double *bandGains = angG;
             double angG[{bands}];
             for (int i=0; i<{bands}; ++i) angG[i] = bandRamps[i].follow(bandGains[i],stageTime);"
        )
        .expect("write to string");
        if name == "ChimeyGuitar2" {
            settings.push_str(
                "static ControlRamp detector;
                 double requestedThreshold = threshold;
                 double threshold = poles ? detector.follow(requestedThreshold,stageTime) : detector.current;\n"
            );
        }
        guitar(name, source, deluxe)?;
    }
    settings.push_str(marker);
    replace(name, source, marker, 1, &settings)?;
    if !deluxe {
        if name == "AngleEQ" {
            split(name, source, "hFreq", None, true)?;
            split(name, source, "mlFreq", Some("inputSample"), true)?;
            split(name, source, "mhFreq", Some("midSample"), false)?;
            split(name, source, "lFreq", Some("lowSample"), false)?;
        } else {
            split(name, source, "lFreq", None, true)?;
            split(name, source, "hFreq", Some("inputSample"), false)?;
        }
    }
    Ok(())
}

fn guitar(name: &str, source: &mut String, deluxe: bool) -> io::Result<()> {
    let header = "for (int x = 0; x < poles; x++) {";
    loops(
        name,
        source,
        header,
        if deluxe { 1 } else { 2 },
        |i, body| {
            let sides = if deluxe { "LR" } else { ["L", "R"][i] };
            let mut code =
                String::from("{ static StageFade<20> taps; taps.select(poles,stageRate);\n");
            for ch in sides.chars() {
                check_occurrences(
                    name,
                    body,
                    &format!("double band = inputSample{ch};"),
                    usize::from(ch == 'L' || !deluxe),
                )?;
                writeln!(
                    &mut code,
                    "double result{ch} = inputSample{ch}*taps.tap(0);"
                )
                .expect("write to string");
                if name == "ChimeyGuitar2" {
                    writeln!(
                        &mut code,
                        "double heldComp = muComp{ch}, heldSpd = muSpd{ch};"
                    )
                    .expect("write to string");
                }
            }
            writeln!(&mut code, "for (int x=0; x<taps.end; ++x) {{{body}")
                .expect("write to string");
            for ch in sides.chars() {
                writeln!(&mut code, "result{ch} += inputSample{ch}*taps.tap(x+1);")
                    .expect("write to string");
            }
            code.push_str("}\n");
            for ch in sides.chars() {
                writeln!(&mut code, "inputSample{ch} = result{ch};").expect("write to string");
                if name == "ChimeyGuitar2" {
                    writeln!(
                        &mut code,
                        "if (!poles) {{ muComp{ch}=heldComp; muSpd{ch}=heldSpd; }}"
                    )
                    .expect("write to string");
                }
            }
            code.push('}');
            Ok(code)
        },
    )
}

fn split(
    name: &str,
    source: &mut String,
    freq: &str,
    low: Option<&str>,
    residual: bool,
) -> io::Result<()> {
    let header = format!("for(int count = 0; count < (3.0+({freq}*32.0)); count++) {{");
    let stereo = name == "AngleEQ";
    loops(
        name,
        source,
        &header,
        if stereo { 1 } else { 2 },
        |i, body| {
            let sides = if stereo { "LR" } else { ["L", "R"][i] };
            let mut body = body.to_owned();
            let mut code = format!(
                "{{ static StageFade<35> taps;
            double depth = 3.0 + {freq}*32.0;
            taps.select(int(ceil(depth)),stageRate);
            double target = {freq};
            double {freq} = taps.cutoff.follow(target,stageTime);\n"
            );
            if residual {
                code.push_str("double weight = taps.residual(depth,stageTime);\n");
                replace(
                    name,
                    &mut body,
                    &format!("(1.0/(3.0+({freq}*32.0)))"),
                    sides.len(),
                    "weight * taps.through[count]",
                )?;
            }
            if low.is_some() {
                code.push_str("double sumL = 0., sumR = 0.;\n");
            }
            writeln!(
                &mut code,
                "for(int count=0; count<taps.end; ++count) {{{body}"
            )
            .expect("write to string");
            if let Some(tap) = low {
                for ch in sides.chars() {
                    writeln!(&mut code, "sum{ch} += {tap}{ch} * taps.tap(count+1);")
                        .expect("write to string");
                }
            }
            code.push_str("}\n");
            if let Some(tap) = low {
                for ch in sides.chars() {
                    writeln!(&mut code, "{tap}{ch} = sum{ch};").expect("write to string");
                }
            }
            code.push('}');
            Ok(code)
        },
    )
}
