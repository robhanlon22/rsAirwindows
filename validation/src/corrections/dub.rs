//! Reproduce the gate and feedback bounds on the original scalar histories.
use super::check_occurrences;
use std::io;

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    let channels: &[&str] = match name {
        "DubSub" => &["L", "R"],
        "DubCenter" | "BassKit" => &[""],
        _ => return Ok(()),
    };
    for &side in channels {
        let filters = ('A'..='Z').map(|letter| format!("iirSample{letter}{side}"));
        let phases = ["Head", "Sub"]
            .into_iter()
            .flat_map(|voice| ['A', 'B', 'C'].map(|phase| format!("iir{voice}Bump{phase}{side}")));
        // BassKit's two detector poles (A and B) stay live. The next
        // four belong to the sub path and release with the other poles.
        let sub_filters = (if name == "BassKit" { "CDEF" } else { "" })
            .chars()
            .map(|letter| format!("iirDriveSample{letter}"));
        let states = filters
            .chain(sub_filters)
            .chain(phases.clone())
            .map(|v| format!("&{v}"))
            .collect::<Vec<_>>()
            .join(", ");
        let marker = format!("clamp{side} *= 0.00001;");
        check_occurrences(name, source, &marker, 1)?;
        let release = format!(
            "{marker}
            if (oscGate{side} < 0.5) {{
                double *state[] = {{{states}}};
                double depth = 1.0 - 2.0 * oscGate{side};
                for (double *x : state) {{
                    *x *= 1.0 - depth * depth / 128.0;
                    if (fabs(*x) < 1.18e-23) *x = 0.0;
                }}
            }}"
        );
        *source = source.replace(&marker, &release);
        for phase in phases {
            let positive = format!("if ({phase} > 0) {phase} -= clamp{side};");
            let negative = format!("if ({phase} < 0) {phase} += clamp{side};");
            check_occurrences(name, source, &positive, 1)?;
            check_occurrences(name, source, &negative, 1)?;
            let limit = format!(
                "if (fabs({phase}) > 2.0)
                {phase} = copysign(4.0 - 4.0 / fabs({phase}), {phase});
                {phase} = copysign(fmax(0.0, fabs({phase}) - clamp{side}), {phase});"
            );
            *source = source.replace(&positive, &limit).replace(&negative, "");
        }
    }
    Ok(())
}
