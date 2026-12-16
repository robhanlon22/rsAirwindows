//! Adjust the original biquad delays once at the start of a block.
//! Keep the sample loop, including alternating banks, unmodified.
use super::{check_occurrences, unique_offset};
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
    let first = if interleaved { "AL" } else { banks[0] };
    writeln!(setup, "const Shape next(type, biquad{first});")
        .expect("writing to a string cannot fail");
    for (downstream, bank) in banks.iter().rev().enumerate() {
        let count = if interleaved { 0 } else { downstream };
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
                "next.move(previous, {f}[{slot}], {f}[{second}], {count});"
            )
            .expect("writing to a string cannot fail");
        }
    }
    setup.push_str("previous = next;\n");
    source.insert_str(start, &setup);
    Ok(())
}

// Each comparison process renders one effect instance. Measure the
// response of two independent unit states on silence, recover both
// integrators from the old delays, rotate and project them again.
// Rust uses closed forms for the projections and never needs the angle.
const SOLVE: &str = r"
    struct Shape {
        int mode = 0;
        double g, q, x1, y1, x2, y2;

        Shape() = default;
        Shape(int type, const double* coefficients) : mode(type) {
            g = tan(M_PI * coefficients[0]);
            q = coefficients[1];
            auto measure = [&](double band, double low, double& first, double& second) {
                auto step = [&]() {
                    const double hp = (-low - (g + 1/q)*band) / (1 + g/q + g*g);
                    const double bp = band + g*hp, lp = low + g*bp;
                    band = 2*bp - band;
                    low = 2*lp - low;
                    switch (mode) {
                        case 1: return lp;
                        case 2: return hp;
                        case 3: return bp / q;
                        default: return hp + lp;
                    }
                };
                first = step();
                second = step() + first * coefficients[5];
            };
            const double unit = hypot(1.0, g);
            measure(unit, 0, x1, x2);
            measure(0, unit, y1, y2);
        }

        void move(const Shape& old, double& a, double& b, int count) const {
            if (!old.mode || (old.mode == mode && old.q == q && old.g == g)) return;
            const double det = old.x1*old.y2 - old.x2*old.y1;
            const double x = (a*old.y2 - b*old.y1) / det;
            const double y = (b*old.x1 - a*old.x2) / det;
            const double angle = atan2(y1, x1) - atan2(old.y1, old.x1);
            double scale = fmin(1.0, hypot(old.x1, old.y1) / hypot(x1, y1));
            if (count && mode <= 2 && q > 1) {
                const double r = g / old.g;
                const double response = old.mode > 2 ? 1.0 :
                    r / hypot(1 - r*r, r / old.q);
                while (count-- > 0) scale *= fmin(1.0, fmax(1.0, response) / q);
            }
            const double band = scale * (cos(angle)*x - sin(angle)*y);
            const double low = scale * (sin(angle)*x + cos(angle)*y);
            a = band*x1 + low*y1;
            b = band*x2 + low*y2;
        }
    };
    static Shape previous;
";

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
        source.push('}');
        let name = "BiquadOneHalf";
        let mut missing = source.replace("biquadBR[8]", "biquadAR[8]");
        assert!(apply(name, &mut missing).is_err());
        apply(name, &mut source).unwrap();
        assert_eq!(source.matches("next.move(previous,").count(), 4);
        assert!(source.contains("next.move(previous, biquadBR[7], biquadBR[8], 0);"));
    }
}
