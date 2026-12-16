//! Convert each C++ delay in full when the drive changes. The processor
//! under test keeps the gain with each tap and converts only on a read.
use super::{check_occurrences, replace};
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write as _;

    #[test]
    fn every_stage_needs_both_writes() {
        let name = "Distance3";
        let method = || delays(name).unwrap();
        let mut source = method().definition.to_string();
        for stage in ['a', 'b', 'c'] {
            for ch in ['L', 'R'] {
                writeln!(source, "dB{stage}{ch}[dB{stage}X{ch}] = inputSample{ch};").unwrap();
            }
        }
        let mut missing = source.replace("dBcR", "newRight");
        assert!(method().apply(name, &mut missing).is_err());
        method().apply(name, &mut source).unwrap();
        assert!(source.contains("dBaL, dBaR, dBbL, dBbR, dBcL, dBcR"));
    }
}
