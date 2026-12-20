//! Store unscaled samples over a complete run in the host-rate C++
//! reference. The rooms still use their original fixed internal clock.
use super::{blocks, check_occurrences, replace, source_changed, unique_offset};
use std::io;

pub(super) struct Delays {
    definition: &'static str,
    gain: &'static str,
    stages: &'static str,
}

pub(super) fn delays(name: &str) -> Option<Delays> {
    let top = "double topdB = 0.000000075 * pow(10.0,refdB/20.0) * overallscale;";
    let (definition, gain, stages) = match name {
        "Discontinuity" | "Distance3" => (top, "topdB", "abc"),
        "ConsoleXChannel" | "ConsoleXBuss" | "ConsoleXPre" => (top, "topdB", "a"),
        "kCathedral3" | "kGuitarHall" => (
            "double topdB = 0.000000075 * pow(10.0,refdB/20.0) * overallscale * 0.000025;",
            "topdB",
            "abcde",
        ),
        "Discontapeity" => (
            "double moreDiscontinuity = fmax(pow(A*0.42,3.0)*overallscale,0.00001);",
            "moreDiscontinuity",
            "a",
        ),
        "ConsoleX2Channel" | "ConsoleX2Pre" | "ConsoleHChannel" | "ConsoleHPre" => (
            "double moreDiscontinuity = fmax(pow(MOR*0.42,3.0)*overallscale,0.00001);",
            "moreDiscontinuity",
            "a",
        ),
        _ => return None,
    };
    Some(Delays {
        definition,
        gain,
        stages,
    })
}

impl Delays {
    pub(super) fn apply(self, name: &str, source: &mut String) -> io::Result<()> {
        let Self {
            definition,
            gain,
            stages,
        } = self;
        let mut lines = Vec::new();
        for stage in stages.chars() {
            for ch in ['L', 'R'] {
                let buffer = format!("dB{stage}{ch}");
                let write = format!("{buffer}[dB{stage}X{ch}] = ");
                check_occurrences(name, source, &write, 1)?;
                lines.push(buffer);
            }
        }
        if !name.starts_with('k') {
            return self.host_clock(name, source);
        }
        let buffers = lines.join(", ");
        // Each reference case gets its own process and effect instance.
        let correction = format!(
            r"{definition}
        static double previousDrive = {gain};
        if (previousDrive != {gain}) {{
            double* lines[] = {{{buffers}}};
            for (double* line : lines)
                for (int i=0; i<dscBuf; ++i)
                    line[i] = (line[i] / previousDrive) * {gain};
            previousDrive = {gain};
        }}"
        );
        replace(name, source, definition, 1, &correction)
    }

    fn host_clock(self, name: &str, source: &mut String) -> io::Result<()> {
        let Self {
            definition,
            gain,
            stages,
        } = self;
        // Console instances now run the coupled system on its own grid.
        let console = name.starts_with("Console");
        let target = if console {
            definition.replace(gain, "headTarget")
        } else {
            definition
                .replace(" * overallscale", "")
                .replace("*overallscale", "")
                .replace(gain, "headTarget")
        };
        let spacing = if console { "1." } else { "overallscale" };
        replace(name, source, definition, 1, &target)?;
        let mut setup = format!(
            "static ControlRamp levelControl;
          int driveFrames=int(overallscale*44100.*0.002);
          double {gain}=levelControl.follow(headTarget,driveFrames);"
        );
        if gain == "moreDiscontinuity" {
            if name == "Discontapeity" {
                replace(
                    name,
                    source,
                    "double moreTapeHack = ",
                    1,
                    "double tapeTarget = ",
                )?;
                setup.push_str(
                    "static ControlRamp outputControl;
                    double moreTapeHack=outputControl.follow(tapeTarget,driveFrames);",
                );
            } else {
                replace(
                    name,
                    source,
                    "inputSampleL *= moreTapeHack;",
                    1,
                    "static GainRamp trimControl;
                    static ControlRamp blendControl;
                    trimControl.retrace(moreTapeHack);
                    double trimGain=trimControl.follow(moreTapeHack,driveFrames);
                    double tapeMix=blendControl.follow(consoleEngagement(MOR),driveFrames);
                    inputSampleL *= trimGain;",
                )?;
                replace(
                    name,
                    source,
                    "inputSampleR *= moreTapeHack;",
                    1,
                    "inputSampleR *= trimGain;",
                )?;
                blocks(name, source, "if (!tapehackOff) {", 1, |_, body| {
                    Ok(format!(
                        "{{double dryTapeL=inputSampleL,dryTapeR=inputSampleR;
                    {body}
                    inputSampleL=inputSampleL*tapeMix+dryTapeL*(1.-tapeMix);
                    inputSampleR=inputSampleR*tapeMix+dryTapeR*(1.-tapeMix);}}"
                    ))
                })?;
            }
        }
        if name == "Discontinuity" || name == "Discontapeity" {
            let marker = format!("inputSampleL *= {gain};");
            replace(
                name,
                source,
                &marker,
                1,
                &format!(
                    "static TapeBand headBandL,headBandR;
                inputSampleL=headBandL.apply(inputSampleL,overallscale);
                inputSampleR=headBandR.apply(inputSampleR,overallscale); {marker}"
                ),
            )?;
        }
        let loop_start = "while (--sampleFrames >= 0)";
        let pos = unique_offset(name, source, loop_start)?;
        let start = source[pos..]
            .find('{')
            .ok_or_else(|| source_changed(name, loop_start))?
            + pos
            + 1;
        source.insert_str(start, &setup);
        for stage in stages.chars() {
            for ch in ['L', 'R'] {
                let prefix = format!("dB{stage}");
                let x = format!("inputSample{ch}");
                let write = format!("{prefix}{ch}[{prefix}X{ch}] = {x};");
                let end = format!(
                    "{prefix}X{ch}++; if ({prefix}X{ch} < 0 || {prefix}X{ch} >= dscBuf) {prefix}X{ch} = 0;"
                );
                let i = unique_offset(name, source, &write)?;
                let j = unique_offset(name, source, &end)? + end.len();
                if j <= i {
                    return Err(source_changed(name, &write));
                }
                check_occurrences(name, &source[i..j], &format!("{prefix}Pos{ch} *= 0.5;"), 1)?;
                source.replace_range(i..j,&format!(
                    "static MovingHead head{stage}{ch}; {x}=head{stage}{ch}.sample({x},{gain},dscBuf,{spacing});"
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write as _;

    #[test]
    fn every_stage_needs_both_writes() {
        let name = "Distance3";
        let method = || delays(name).unwrap();
        let mut source = format!("{} while (--sampleFrames >= 0) {{", method().definition);
        for stage in ['a', 'b', 'c'] {
            for ch in ['L', 'R'] {
                let prefix = format!("dB{stage}X{ch}");
                writeln!(source, "dB{stage}{ch}[{prefix}] = inputSample{ch}; dB{stage}Pos{ch} *= 0.5; {prefix}++; if ({prefix} < 0 || {prefix} >= dscBuf) {prefix} = 0;").unwrap();
            }
        }
        let mut missing = source.replace("dBcR", "newRight");
        assert!(method().apply(name, &mut missing).is_err());
        method().apply(name, &mut source).unwrap();
        assert_eq!(source.matches("static MovingHead").count(), 6);
    }
}
