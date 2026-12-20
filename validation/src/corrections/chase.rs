//! Keep the original one-pole smoothing formula in the comparison host.
//! Its speed depends on the last control move, even across host calls.
use super::{check_occurrences, unique_offset};
use std::io;

fn controls(name: &str) -> &'static [(&'static str, &'static str)] {
    match name {
        "Capacitor" => &[
            ("lowpass", "lowpassAmount"),
            ("highpass", "highpassAmount"),
            ("wet", "wet"),
        ],
        "Capacitor2" => &[
            ("lowpass", "lowpassBaseAmount"),
            ("highpass", "highpassBaseAmount"),
            ("wet", "wet"),
        ],
        "Tremolo" => &[("speed", "speedAmount"), ("depth", "depthAmount")],
        "VoiceTrick" => &[("lowpass", "lowpassAmount")],
        _ => &[],
    }
}

pub(super) fn applies(name: &str) -> bool {
    !controls(name).is_empty()
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    let controls = controls(name);
    if controls.is_empty() {
        return Ok(());
    }

    let render = "while (--sampleFrames >= 0)";
    for (i, &(control, amount)) in controls.iter().enumerate() {
        let mut label = control.to_owned();
        label[..1].make_ascii_uppercase();
        let previous = format!("last{label}");
        let target = format!("{control}Chase");
        let speed = format!("{control}Speed");
        let formula = format!("300 / (fabs( {previous} - {target})+1.0)");
        let marker = format!("double {speed} = {formula};");
        let update = format!("{previous} = {target};");
        let before = unique_offset(name, source, &marker)?;
        let after = unique_offset(name, source, &update)?;
        if before >= after || after >= unique_offset(name, source, render)? {
            return Err(super::source_changed(
                name,
                "control move outside the block setup",
            ));
        }
        // Save the speed in the instance. A weight of zero applies the loaded
        // value from the first sample without disturbing the original loop.
        let replacement = format!(
            "if (chaseReady && {previous} != {target}) controlWeights[{i}] = {formula};
             double {speed} = controlWeights[{i}];
             if ({speed}>0. && getSampleRate()!=44100.)
                 {speed}=1./expm1(log1p(1./{speed})*(44100./getSampleRate()));"
        );
        source.replace_range(before..before + marker.len(), &replacement);
        check_occurrences(name, source, &format!("({amount}*{speed})"), 1)?;
    }
    let start = unique_offset(name, source, render)?;
    source.insert_str(start, "chaseReady = chaseReady || sampleFrames > 0;\n    ");
    if name == "Tremolo" {
        super::replace(
            name,
            source,
            "speed = 0.0001+(speedAmount/1000.0);",
            1,
            "static ControlRamp depthEdge;
             const double latest=depthAmount;
             const double depthAmount=depthEdge.follow(latest,int(11.*overallscale));
             speed = 0.0001+(speedAmount/1000.0);",
        )?;
    }
    Ok(())
}
