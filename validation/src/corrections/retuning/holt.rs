//! Check the Holt forecast at the original sample and trend updates.
//! Measure the downstream response with a complex sinusoid.
use super::{check_occurrences, unique_offset};
use std::{fmt::Write as _, io};

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    let start = unique_offset(name, source, "while (--sampleFrames >= 0)")?;
    let mut setup = String::from(TRANSFER);
    if name == "Weight" {
        for lane in ['L', 'R'] {
            let write = format!(
                "previousSample{lane}[i] = inputSample{lane}; previousTrend{lane}[i] = trend;"
            );
            check_occurrences(name, &source[start..], &write, 1)?;
        }
        setup.push_str(
            r"
           for(int i=7;i>=0;--i) {
               previousSampleL[i] *= level; previousTrendL[i] *= slope*level;
               previousSampleR[i] *= level; previousTrendR[i] *= slope*level;
               level *= carry(1.);
           }
        ",
        );
    } else {
        let last = if name == "Holt2" { 'H' } else { 'D' };
        for stage in ('A'..=last).rev() {
            for lane in ['L', 'R'] {
                let sample = format!("previousSample{stage}{lane}");
                let trend = format!("previousTrend{stage}{lane}");
                let write = format!("{sample} = inputSample{lane}; {trend} = trend;");
                check_occurrences(name, &source[start..], &write, 1)?;
                writeln!(setup, "{sample} *= level; {trend} *= slope * level;")
                    .expect("writing to a string cannot fail");
            }
            if stage != 'A' {
                writeln!(setup, "level *= carry({}Wet);", stage.to_ascii_lowercase())
                    .expect("writing to a string cannot fail");
            }
        }
    }
    setup.push_str("}\noldAlpha = alpha; oldBeta = beta;\n");
    source.insert_str(start, &setup);
    Ok(())
}

// Each comparison case has its own process. Solve the two recurrences
// with a rotating input. Rust works directly with squared magnitudes.
const TRANSFER: &str = r"
    static double oldAlpha = alpha, oldBeta = beta;
    if (oldAlpha != alpha || oldBeta != beta) {
        const double slope = fmin(1., sqrt(beta)/sqrt(oldBeta));
        const double omega = acos(1. - beta / (2. * 0.999));
        auto response = [&](double a, double b) {
            const double d = 0.999-a, e = 0.999-b;
            const double x = cos(omega), y = sin(omega);
            const double real = (x-d)*(x-e) - y*y + d*b;
            const double imag = (x-d)*y + (x-e)*y;
            return fmax(1., hypot(a*(x-e) + d*b, a*y) / hypot(real, imag));
        };
        const double before = response(oldAlpha, oldBeta);
        const double after = response(alpha, beta);
        auto carry = [&](double wet) {
            return fmin(1., (1. + wet*(before-1.)) / (1. + wet*(after-1.)));
        };
        double level = 1.;
";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn require_both_histories_of_the_last_pole() {
        let mut source = String::from("while (--sampleFrames >= 0) {\n");
        for stage in 'A'..='H' {
            for lane in ['L', 'R'] {
                writeln!(source, "previousSample{stage}{lane} = inputSample{lane}; previousTrend{stage}{lane} = trend;").unwrap();
            }
        }
        source.push('}');
        let mut missing = source.replace("previousTrendHR", "previousTrendHL");
        assert!(apply("Holt2", &mut missing).is_err());
        apply("Holt2", &mut source).unwrap();
        assert_eq!(source.matches("*= slope * level;").count(), 16);
        assert_eq!(source.matches("level *= carry(").count(), 7);
    }
}
