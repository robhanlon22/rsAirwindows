//! Adjust the original biquad delays once at the start of a block.
//! The cascaded responses also ease in the incoming branch during a switch.
use super::{SOLVE, check_occurrences, phase_guard, unique_offset};
use std::{fmt::Write as _, io};

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    let banks: &[&str] = match name {
        "BiquadDouble" | "BiquadOneHalf" => &["A", "B"],
        "BiquadTriple" => &["A", "B", "C"],
        _ => &[""],
    };
    let interleaved = name == "BiquadOneHalf";
    let marker = if name == "BiquadStereo" {
        "while (nSampleFrames-- > 0)"
    } else {
        "while (--sampleFrames >= 0)"
    };
    let start = unique_offset(name, source, marker)?;
    let mut setup = String::from(SOLVE);
    if interleaved {
        check_occurrences(name, &source[start..], "flip = !flip;", 1)?;
        setup.push_str("static FilterHistory<Shape> priorB; auto& previousB=priorB.get();\n");
    }
    let first = if interleaved { "AL" } else { banks[0] };
    writeln!(setup, "const Shape next(type, biquad{first});")
        .expect("writing to a string cannot fail");
    for (downstream, bank) in banks.iter().rev().enumerate() {
        let count = if interleaved { 0 } else { downstream };
        let previous = if interleaved {
            setup.push_str(phase_guard(*bank == "A"));
            if *bank == "A" {
                "previous"
            } else {
                "previousB"
            }
        } else {
            "previous"
        };
        for ch in ['L', 'R'] {
            let (f, slot) = if interleaved {
                (format!("biquad{bank}{ch}"), 7)
            } else {
                (format!("biquad{bank}"), if ch == 'L' { 7 } else { 9 })
            };
            let second = slot + 1;
            let write = format!(
                "{f}[{slot}] = (inputSample{ch} * {f}[3]) - (tempSample{ch} * {f}[5]) + {f}[{second}];"
            );
            check_occurrences(name, &source[start..], &write, 1)?;
            let write =
                format!("{f}[{second}] = (inputSample{ch} * {f}[4]) - (tempSample{ch} * {f}[6]);");
            check_occurrences(name, &source[start..], &write, 1)?;
            writeln!(
                setup,
                "next.move({previous}, {f}[{slot}], {f}[{second}], {count});"
            )
            .expect("writing to a string cannot fail");
        }
        if interleaved {
            writeln!(setup, "{previous} = next; }}").expect("writing to a string cannot fail");
        }
    }
    if !interleaved && banks.len() > 1 {
        setup.push_str(
            r"
        struct Opening { int frames=0,span=0; double amount[2]{}; };
        static FilterHistory<Opening> onset;
        auto& gate=onset.get();
        if(previous.mode && previous.mode!=type)
            gate={0,std::max(1,int(getSampleRate()*.001)),{}};
        ",
        );
        let marker = "inputSampleR = sin(inputSampleR);";
        let pos = unique_offset(name, source, marker)? + marker.len();
        let code = format!(
            r"
        if(gate.frames<gate.span) {{
            double t=double(++gate.frames)/gate.span;
            for(int ch : {{0,1}}) {{
                if(gate.frames<=2) {{
                    double p=fmin(1.,fabs(ch ? *in2 : *in1)*32768.);
                    double quiet=1.-p*p*(3.-2.*p);
                    for(auto* stage : {{{}}}) {{
                        stage[7+2*ch]*=quiet;
                        stage[8+2*ch]*=quiet;
                    }}
                    gate.amount[ch]=1.-(1.-gate.amount[ch])*quiet;
                }}
                auto& signal=ch ? inputSampleR : inputSampleL;
                signal*=1.-gate.amount[ch]*(1.-t*t*(3.-2.*t));
            }}
        }}",
            banks
                .iter()
                .map(|bank| format!("biquad{bank}"))
                .collect::<Vec<_>>()
                .join(",")
        );
        source.insert_str(pos, &code);
    }
    if !interleaved {
        setup.push_str("previous = next;\n");
    }
    source.insert_str(start, &setup);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interleaved_filters_have_separate_history_on_both_phases() {
        let mut source = String::from("while (--sampleFrames >= 0) {\n");
        for phase in ['A', 'B'] {
            for ch in ['L', 'R'] {
                let f = format!("biquad{phase}{ch}");
                writeln!(
                    source,
                    "{f}[7] = (inputSample{ch} * {f}[3]) - (tempSample{ch} * {f}[5]) + {f}[8];\n\
                    {f}[8] = (inputSample{ch} * {f}[4]) - (tempSample{ch} * {f}[6]);"
                )
                .unwrap();
            }
        }
        source.push_str("flip = !flip;}");
        let name = "BiquadOneHalf";
        let mut missing = source.replace("biquadBR[8]", "biquadAR[8]");
        assert!(apply(name, &mut missing).is_err());
        apply(name, &mut source).unwrap();
        assert_eq!(source.matches("next.move(previous,").count(), 2);
        assert_eq!(source.matches("next.move(previousB,").count(), 2);
        assert!(source.contains(phase_guard(true)));
        assert!(source.contains(phase_guard(false)));
        assert!(source.contains("next.move(previousB, biquadBR[7], biquadBR[8], 0);"));
    }
}
