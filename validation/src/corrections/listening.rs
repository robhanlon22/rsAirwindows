//! Keep the original integer-scale taps, stereo filters and allpass rings
//! in the reference host. Patch each precision independently.
use super::{check_occurrences, replace, unique_offset};
use std::io;

pub(super) fn applies(name: &str) -> bool {
    matches!(
        name,
        "StudioTan" | "Ditherbox" | "Monitoring" | "Monitoring2" | "Monitoring3"
    )
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    match name {
        "StudioTan" => studio_tan(source),
        "Ditherbox" => ditherbox(source),
        "Monitoring" | "Monitoring2" | "Monitoring3" => monitor(name, source),
        _ => Ok(()),
    }
}

fn studio_tan(source: &mut String) -> io::Result<()> {
    let name = "StudioTan";
    let selector = "switch ((VstInt32)( A * 5.999 ))";
    replace(
        name,
        source,
        selector,
        1,
        "int selected = (VstInt32)( A * 5.999 ); switch (selected)",
    )?;
    // The C++ processor keeps its audio in quantizer units. Convert both
    // stored taps on a word-length change and clear the previous mode's error.
    let setup = r"double units = highres ? 8388608.0 : 32768.0;
    if (selected != lastMode) {
        noiseShapingL = noiseShapingR = 0.0;
        lastMode = selected;
    }
    double amount = brightfloor ? .8 : .11;
    double weight = getSampleRate()==44100. ? 1. : (1.-pow(1.-amount,44100./getSampleRate()))/amount;
    while (--sampleFrames >= 0)";
    replace(name, source, "while (--sampleFrames >= 0)", 1, setup)?;
    replace(
        name,
        source,
        "if (benford) {",
        1,
        r"inputSampleL = tapL.push(inputSampleL/units,getSampleRate())*units;
        inputSampleR = tapR.push(inputSampleR/units,getSampleRate())*units;
        lastSample2L = tapL.older*units; lastSample2R = tapR.older*units;
        double pendingL = lastSampleL = tapL.center*units, pendingR = lastSampleR = tapR.center*units;
        if (!tapL.ready) {
            outputSampleL = outputSampleR = 0.0;
            lastSampleL = inputSampleL; lastSampleR = inputSampleR;
        } else if (benford) {
            lastSample2L = pendingL; lastSample2R = pendingR;
            lastSampleL = inputSampleL; lastSampleR = inputSampleR;
            inputSampleL = pendingL; inputSampleR = pendingR;",
    )?;
    for side in ['L', 'R'] {
        let add = format!("noiseShaping{side} += outputSample{side};");
        let subtract = format!("noiseShaping{side} -= lastSample{side};");
        let error = format!(
            "noiseShaping{side} += weight*(outputSample{side} - pending{side}); tap{side}.past[0]=lastSample{side}/units;"
        );
        replace(name, source, &add, 1, &error)?;
        replace(name, source, &subtract, 1, "")?;
    }
    Ok(())
}

fn clear_subs() -> String {
    ['L', 'R']
        .into_iter()
        .flat_map(|side| ('A'..='Z').map(move |stage| format!("iirSample{stage}{side} = 0.0;")))
        .collect()
}

fn ditherbox(source: &mut String) -> io::Result<()> {
    let name = "Ditherbox";
    let start = unique_offset(name, source, "case 12:")?;
    let end = unique_offset(name, source, "case 14:")?;
    let mut slew = source
        .get(start..end)
        .ok_or_else(|| super::source_changed(name, "reordered monitor modes"))?
        .to_owned();
    // Keep lastSample for Paul. Give the envelope and the input different slots.
    for side in ['L', 'R'] {
        let slot = format!("lastSample{side}");
        check_occurrences(name, &slew, &slot, 2)?;
        check_occurrences(name, &source[end..], &slot, 2)?;
        let store = format!("{slot} = inputSample{side};");
        replace(name, &mut slew, &store, 1, "")?;
        slew = slew.replace(&slot, &format!("before{side}"));
        let envelope = source[end..].replace(&slot, &format!("envelope{side}"));
        source.replace_range(end.., &envelope);
    }
    source.replace_range(start..end, &slew);
    let setup = format!(
        r"if (dtype != lastMode) {{
        if (dtype == 13) {{ {} }}
        if (dtype == 14) envelopeL = envelopeR = outSampleL = outSampleR = 0.0;
        lastMode = dtype;
    }}
    while (--sampleFrames >= 0)",
        clear_subs()
    );
    replace(name, source, "while (--sampleFrames >= 0)", 1, &setup)?;
    replace(
        name,
        source,
        "fpdR * 1.18e-17;",
        1,
        r"fpdR * 1.18e-17;
        double beforeL = priorL, beforeR = priorR;
        priorL = inputSampleL; priorR = inputSampleR;",
    )
}

fn monitor(name: &str, source: &mut String) -> io::Result<()> {
    let bands = if name == "Monitoring" {
        "for (auto& x : biquadL) x = 0; for (auto& x : biquadR) x = 0;"
    } else {
        "for (auto& x : biquad) x = 0;"
    };
    // Clear the original arrays in this offline host. The Rust processor
    // waits one delay before reading its ring, with no bulk clear.
    let selector = "int processing = (VstInt32)( A * 16.999 );";
    let setup = format!(
        r"{selector}
    bool cans = processing >= 12 && processing <= 15;
    bool wasCans = lastMode >= 12 && lastMode <= 15;
    if (processing != lastMode && !(cans && wasCans)) {{
        if (processing == 2 || cans) {{
            for (auto line : {{&aL, &aR, &bL, &bR, &cL, &cR, &dL, &dR}})
                for (auto& x : *line) x = 0;
            ax = bx = cx = dx = 1;
        }}
        if (processing == 4 || cans) {{ {} }}
        if (processing >= 7 && processing <= 11) {{ {bands} }}
    }}
    lastMode = processing;",
        clear_subs()
    );
    replace(name, source, selector, 1, &setup)?;
    replace(
        name,
        source,
        "switch (processing)",
        1,
        "if (processing != 3) { lastSampleL = inputSampleL; lastSampleR = inputSampleR; }\n        switch (processing)",
    )
}
