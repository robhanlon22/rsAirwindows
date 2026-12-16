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
        let mut history = String::from(IDLE_POLES);
        for stage in ('A'..=last).rev() {
            let wet = stage.to_ascii_lowercase();
            writeln!(
                history,
                "agePole(idle['{stage}'-'A'], {wet}Wet, \
                 previousSample{stage}L, previousTrend{stage}L, \
                 previousSample{stage}R, previousTrend{stage}R);"
            )
            .expect("writing to a string cannot fail");
            for lane in ['L', 'R'] {
                let sample = format!("previousSample{stage}{lane}");
                let trend = format!("previousTrend{stage}{lane}");
                let write = format!("{sample} = inputSample{lane}; {trend} = trend;");
                check_occurrences(name, &source[start..], &write, 1)?;
                writeln!(setup, "{sample} *= level; {trend} *= slope * level;")
                    .expect("writing to a string cannot fail");
            }
            if stage != 'A' {
                writeln!(setup, "level *= carry({wet}Wet);")
                    .expect("writing to a string cannot fail");
            }
        }
        let first = unique_offset(name, &source[start..], "if (aWet > 0.0) {")?;
        source.insert_str(start + first, &history);
    }
    setup.push_str("}\noldAlpha = alpha; oldBeta = beta;\n");
    source.insert_str(start, &setup);
    Ok(())
}

// Count individual input samples here. The plug-in applies the same
// release once per block and retires stages on their next use.
const IDLE_POLES: &str = r"
    static unsigned quietL = 0, quietR = 0, idle[8] = {};
    auto quiet = [](unsigned& frames, double input) {
        if (fabs(input) >= 1.18e-23) frames = 0;
        else if (frames <= 2048) ++frames;
    };
    quiet(quietL, *in1); quiet(quietR, *in2);
    auto agePole = [](unsigned& missed, double amount,
                      double& sl, double& tl, double& sr, double& tr) {
        if (amount > 0.) { missed = 0; return; }
        if (missed < 2048) ++missed;
        if (missed == 2048) {
            sl = tl = sr = tr = 0.;
            return;
        }
        if (quietL > 2048) { sl *= 127./128.; tl *= 127./128.; }
        if (quietR > 2048) { sr *= 127./128.; tr *= 127./128.; }
    };
";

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
        let mut source = String::from("while (--sampleFrames >= 0) {\nif (aWet > 0.0) {}\n");
        for stage in 'A'..='H' {
            for lane in ['L', 'R'] {
                writeln!(source, "previousSample{stage}{lane} = inputSample{lane}; previousTrend{stage}{lane} = trend;").unwrap();
            }
        }
        source.push('}');
        let mut missing = source.replace("if (aWet > 0.0) {", "");
        assert!(apply("Holt2", &mut missing).is_err());
        let mut missing = source.replace("previousTrendHR", "previousTrendHL");
        assert!(apply("Holt2", &mut missing).is_err());
        apply("Holt2", &mut source).unwrap();
        assert_eq!(source.matches("agePole(idle[").count(), 8);
        assert_eq!(source.matches("*= slope * level;").count(), 16);
        assert_eq!(source.matches("level *= carry(").count(), 7);
    }
}
