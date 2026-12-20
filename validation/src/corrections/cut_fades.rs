//! Keep each bypassed filter running until its contribution reaches zero.
//! The original filter still determines the response and the reset policy.
use super::{blocks, source_changed, unique_offset};
use std::{fmt::Write as _, io};

pub(super) fn applies(name: &str) -> bool {
    matches!(
        name,
        "BiquadHiLo" | "ConsoleXChannel" | "ConsoleXPre" | "ConsoleXBuss" | "ConsoleHBuss"
    )
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    if matches!(super::cuts::filter(name), Some(super::cuts::Filter::Fixed)) {
        return speaker(name, source);
    }
    if !applies(name) {
        return Ok(());
    }
    let buss = name.ends_with("Buss");
    let count = if name == "BiquadHiLo" { 1 } else { 3 };
    let mut setup = String::new();
    for bank in ["highpass", "lowpass"] {
        let freq = format!("{bank}[hilp_freq]");
        let (amount, tracking) = if name == "BiquadHiLo" {
            (format!("{bank}Engage"), format!("{bank}Engage"))
        } else {
            let distance = match (name, bank) {
                (_, "highpass") => "HIP",
                ("ConsoleHBuss", _) => "1.-LOP",
                _ => "LOP",
            };
            (
                format!("consoleEngagement({distance})"),
                format!("{bank}Mix > 0."),
            )
        };
        writeln!(
            setup,
            "static BypassFade {bank}Fade;
            const double {bank}Mix = {bank}Fade.follow({amount},getSampleRate());"
        )
        .expect("write to string");
        if !buss {
            writeln!(
                setup,
                "static ControlRamp {bank}Sweep;
                 if ({bank}Mix == 0.) {bank}Sweep.loaded = false;
                 if ({tracking}) {bank}Sweep.follow(target{bank},int(getSampleRate()*0.002));
                 if ({bank}Sweep.loaded) {freq} = {bank}Sweep.current;"
            )
            .expect("write to string");
        }
        if name == "BiquadHiLo" {
            idle_biquads(&mut setup, bank);
        }
        let gate = format!("if ({bank}Engage) {{");
        blocks(name, source, &gate, count, |_, body| {
            Ok(format!(
                "if ({bank}Mix > 0.) {{
                double priorL=inputSampleL, priorR=inputSampleR;
                {body}
                inputSampleL = inputSampleL*{bank}Mix + priorL*(1.-{bank}Mix);
                inputSampleR = inputSampleR*{bank}Mix + priorR*(1.-{bank}Mix);
            }}"
            ))
        })?;
    }
    if !buss {
        // Reuse all six upstream normalized biquad designs at each
        // intermediate frequency. Leave the other EQ bands untouched.
        let start = unique_offset(name, source, "double K = tan(M_PI * highpass[hilp_freq]);")?;
        let last = "lowpass[hilp_f2] = (1.0 - K / 0.51763809 + K * K) * norm;";
        let end = unique_offset(name, source, last)? + last.len();
        let original = source
            .get(start..end)
            .ok_or_else(|| source_changed(name, "reordered filter coefficients"))?;
        writeln!(setup, "{{ {original} }}").expect("write to string");
        source.insert_str(
            start,
            "const double targethighpass=highpass[hilp_freq], targetlowpass=lowpass[hilp_freq];\n",
        );
    }
    let sample = "double inputSampleR = *in2;";
    let offset = unique_offset(name, source, sample)? + sample.len();
    source.insert_str(offset, &setup);
    Ok(())
}

fn speaker(name: &str, source: &mut String) -> io::Result<()> {
    for (target, test) in [("hFreq", "> 0.0"), ("lFreq", "< 1.0")] {
        let guard = format!("if ({target} {test}) {{");
        let (amount, tracking) = if name == "Cabs2" {
            (format!("{target} {test}"), format!("{target} {test}"))
        } else {
            let distance = if target == "hFreq" { "HIP" } else { "1.-LOP" };
            (
                format!("consoleEngagement({distance})"),
                format!("{target}Mix > 0."),
            )
        };
        blocks(name, source, &guard, 1, |_, body| {
            Ok(format!(
                "static BypassFade {target}Fade;
            static ControlRamp {target}Ramp;
            double {target}Mix = {target}Fade.follow({amount},getSampleRate());
            if ({target}Mix == 0.) {target}Ramp.loaded=false;
            if ({tracking}) {target}Ramp.follow({target},int(getSampleRate()*0.002));
            if ({target}Mix > 0.) {{
                double {target} = {target}Ramp.current;
                double dryL = inputSampleL, dryR = inputSampleR;
                {body}
                inputSampleL = dryL*(1.-{target}Mix)+inputSampleL*{target}Mix;
                inputSampleR = dryR*(1.-{target}Mix)+inputSampleR*{target}Mix;
            }}"
            ))
        })?;
    }
    Ok(())
}

// The first section is cleared by the original else branch. Age the
// other two using their last active pole radii on the quiet channel.
fn idle_biquads(setup: &mut String, bank: &str) {
    let first = if bank == "highpass" { 0 } else { 3 };
    for ch in ['L', 'R'] {
        writeln!(
            setup,
            "{{
            static int silence=0, idle=0, missed=0;
            if (fabs(inputSample{ch})>=1.18e-23) silence=0;
            else if (silence<=2048) ++silence;
            if (!{bank}Engage) {{
                if (idle<2048) ++idle;
                if (silence>2048 && missed<2048) ++missed;
            }} else if (idle) {{"
        )
        .expect("write to string");
        for (i, tap) in [(first + 1, 'c'), (first + 2, 'e')] {
            writeln!(
                setup,
                "{{
                double gain = idle>=2048 ? 0. : pow(sqrt(last2[{i}]),missed);
                {bank}[hilp_{tap}{ch}1] *= gain;
                {bank}[hilp_{tap}{ch}2] *= gain;
            }}"
            )
            .expect("write to string");
        }
        setup.push_str("idle=missed=0; } }\n");
    }
}
