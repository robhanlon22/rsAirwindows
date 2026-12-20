//! Reproduce the transition policies around the upstream processing stages.
//! The renderer starts a new process for each effect and sample rate.
use super::replace;
use std::io;

pub(super) fn applies(name: &str) -> bool {
    matches!(name, "DeRez4" | "DeRez5")
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    match name {
        "DeRez4" => derez(name, source, "Derez"),
        "DeRez5" => derez(name, source, "Bez"),
        _ => Ok(()),
    }
}

fn derez(name: &str, source: &mut String, suffix: &str) -> io::Result<()> {
    let bright = format!("bright{suffix}");
    let bass = format!("bassis{suffix}");
    let trim = format!("if ({bright} > 1.0)");
    replace(
        name,
        source,
        &trim,
        1,
        &format!("int requestedPeriod = {bright} > 1. ? int({bright}) : 0;\n{trim}"),
    )?;
    let sample = "double inputSampleL = *in1;";
    replace(
        name,
        source,
        sample,
        1,
        &format!(
            "{sample}
         static double brightBank[2][bez_total][2] = {{}};
         static SettingFade selectBright;
         static BypassFade selectBass;
         selectBright.follow(requestedPeriod,overallscale * 44100.);
         if (selectBright.start) memcpy(brightBank[1],brightBank[0],sizeof brightBank[0]);
         if (selectBright.promote) memcpy(brightBank[0],brightBank[1],sizeof brightBank[0]);
         double mixBass = selectBass.follow({bass}>0.,overallscale * 44100.);"
        ),
    )?;
    // The originals have separate storage per pass. Keep their filter
    // calculations inside the loop and advance each active period once.
    replace(
        name,
        source,
        &format!("if ({bright} < 1.0)"),
        2,
        &format!(
            "{{
          double dryL = inputSampleL, dryR = inputSampleR, oneL = 0., oneR = 0.;
          for (int k = 0; k <= int(selectBright.a != selectBright.b); k++) {{
            auto &bezEQ = brightBank[k];
            int period = k ? selectBright.b : selectBright.a;
            double span = fmax(1.,period);
            double {bright} = 0.99999999/span;
            double brightTrim = 1.-{bright}*(span/(span+1.));
            inputSampleL = dryL; inputSampleR = dryR;"
        ),
    )?;
    replace(
        name,
        source,
        "inputSampleR /= brightTrim;",
        2,
        "inputSampleR /= brightTrim;
         }
         if (!period) {inputSampleL = dryL; inputSampleR = dryR;}
         if (!k) {oneL = inputSampleL; oneR = inputSampleR;}
         else {
           inputSampleL = oneL + (inputSampleL-oneL)*selectBright.mix;
           inputSampleR = oneR + (inputSampleR-oneR)*selectBright.mix;
         }
        }",
    )?;
    let activate = format!("if ({bass} > 0.0) {{");
    replace(
        name,
        source,
        &activate,
        2,
        &format!(
            "{{ static double bassL = 0., bassR = 0.;
         double previousL = inputSampleL, previousR = inputSampleR;
         {activate}"
        ),
    )?;
    replace(
        name,
        source,
        "inputSampleR /= bassisTrim;",
        2,
        "inputSampleR /= bassisTrim;
         bassL = inputSampleL-previousL; bassR = inputSampleR-previousR;
         }
         if (mixBass < 1.) {
             inputSampleL = previousL + bassL*mixBass;
             inputSampleR = previousR + bassR*mixBass;
         }",
    )?;
    if name == "DeRez4" {
        let marker = "if (Sderez < 1.0) {";
        replace(
            name,
            source,
            marker,
            1,
            "static BypassFade gate;
             double open = gate.follow(Sderez>0.,getSampleRate());
             static double heldL = 0., heldR = 0.;
             if (Sderez < 1.0) {",
        )?;
        replace(
            name,
            source,
            "inputSampleR /= Strim;",
            1,
            "inputSampleR /= Strim;
             heldL = inputSampleL; heldR = inputSampleR;
             inputSampleL *= open; inputSampleR *= open;",
        )?;
        for ch in ['L', 'R'] {
            replace(
                name,
                source,
                &format!("inputSample{ch} = 0.0;"),
                1,
                &format!("inputSample{ch} = held{ch}*open;"),
            )?;
        }
    }
    Ok(())
}
