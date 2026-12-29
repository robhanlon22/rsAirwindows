//! Keep the C++ filters in the same physical state as their tunings change.
use super::{check_occurrences, unique_offset};
use std::io;

pub(super) fn applies(name: &str) -> bool {
    matches!(name, "HipCrush" | "ConsoleHChannel" | "ConsoleHPre")
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    if !applies(name) {
        return Ok(());
    }
    // A reference process runs a single instance, rate and precision. Count
    // silence on the actual inputs, before the denormal substitution.
    let input = "if (fabs(inputSampleL)<1.18e-23)";
    let at = unique_offset(name, source, input)?;
    source.insert_str(
        at,
        r"auto amount = [](double &remaining, double dry, double x) {
            double sustain = remaining>0. ? std::clamp(fabs(x)*1.e6-1.,0.,1.) : 0.;
            double trigger = std::max(dry,sustain*sustain*(3.-2.*sustain));
            remaining = std::max(768.*trigger, remaining-1.);
            return std::min(1.0, remaining / 512.0)*crushExcitation(x);
        };
        const double crushL = crushExcitation(inputSampleL);
        const double crushR = crushExcitation(inputSampleR);
        ",
    );
    let bands = if name == "HipCrush" {
        &["high", "hmid", "lmid"][..]
    } else {
        &["high", "hmid", "lmid", "bass"][..]
    };
    for band in bands {
        retune(name, source, band)?;
        for side in ["L", "R"] {
            let sample = format!("{band}[biqs_out{side}]");
            let start = format!("{sample} = {band}[biqs_temp];");
            let key = format!("remaining_{band}{side}");
            // Update the hold after the first resonator, even if the
            // current setting skips quantization. Leave the second alone.
            check_occurrences(name, source, &start, 2)?;
            let drive = format!("drive_{band}{side}");
            *source = source.replacen(
                &start,
                &format!(
                    "{start}
                    static double {key}=0.;
                    const double {drive}=amount({key},crush{side},{sample});"
                ),
                1,
            );
            let step = format!("{sample} /= bitFactor;");
            check_occurrences(name, source, &step, 1)?;
            *source = source.replace(&step, &format!("{step} {sample} *= {drive};"));
        }
    }
    Ok(())
}

fn retune(name: &str, source: &mut String, band: &str) -> io::Result<()> {
    let start = unique_offset(name, source, &format!("{band}[biqs_freq] = (((pow("))?;
    let last = unique_offset(name, source, &format!("{band}[biqs_d2] = "))?;
    let end = last
        + source[last..]
            .find(';')
            .ok_or_else(|| super::source_changed(name, "incomplete crush tuning"))?
        + 1;
    // Save the previous gains before the original coefficient calculations.
    // Decode the two integrators, then project them into the new biquad.
    source.insert_str(
        end,
        &format!(
            r"
        {{
        const double oldK = oldK_{band};
        const double k = tan(M_PI * {band}[biqs_freq]);
        auto restore = [&](double &z1, double &z2, double oldGain, double gain) {{
            if (oldK == 0 || (oldK == k && oldGain == gain)) return;
            const double bp = (z1-z2) * oldK / (2.0*oldGain);
            const double lp = -(z1+z2) / (2.0*oldGain);
            z1 = gain * (bp/k-lp);
            z2 = -gain * (bp/k+lp);
        }};
        restore({band}[biqs_aL1], {band}[biqs_aL2], oldA_{band}, {band}[biqs_a0]);
        restore({band}[biqs_aR1], {band}[biqs_aR2], oldA_{band}, {band}[biqs_a0]);
        restore({band}[biqs_cL1], {band}[biqs_cL2], oldC_{band}, {band}[biqs_c0]);
        restore({band}[biqs_cR1], {band}[biqs_cR2], oldC_{band}, {band}[biqs_c0]);
        }}"
        ),
    );
    source.insert_str(
        start,
        &format!(
            r"const double oldK_{band} = tan(M_PI * {band}[biqs_freq]);
        const double oldA_{band} = {band}[biqs_a0], oldC_{band} = {band}[biqs_c0];
        "
        ),
    );
    Ok(())
}
