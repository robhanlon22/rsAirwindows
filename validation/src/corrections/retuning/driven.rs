//! Project each direct-form filter into the two delays that determine
//! its remaining response. Keep the nonlinear C++ sample loop intact.
use super::{SOLVE, check_occurrences, replace, unique_offset};
use std::{fmt::Write as _, io};

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    let (mode, trim, output, cascade) = match name {
        "XLowpass" => (
            1,
            "1/clipFactor",
            "1/compensation",
            "clipFactor/compensation",
        ),
        "XHighpass" => (2, "1.", "1.", "1."),
        "XBandpass" => (3, "1.", "1/compensation", "clipFactor/compensation"),
        "XNotch" => (4, "1.", "1.", "clipFactor"),
        "ZLowpass" => (1, "trim", "1/clipFactor", "1/clipFactor"),
        "ZHighpass" => (2, "trim", "1.", "1."),
        "ZBandpass" => (3, "trim", "1/clipFactor", "1/clipFactor"),
        "ZNotch" => (4, "trim", "1/clipFactor", "1/clipFactor"),
        _ => unreachable!("unknown driven filter"),
    };
    if name == "XBandpass" {
        let limit = "if (outSample > 1.57079633)";
        replace(
            name,
            source,
            limit,
            10,
            &format!("if (fabs(outSample) < 1.18e-23) outSample = 0.0; {limit}"),
        )?;
    }

    let start = unique_offset(name, source, "while (--sampleFrames >= 0)")?;
    let x = name.starts_with('X');
    let q = if x { "0.7071" } else { "biquadA[1]" };
    let tap = if name == "XBandpass" {
        "0."
    } else {
        "biquadA[3]"
    };
    let mut setup = String::from(SOLVE);
    writeln!(setup,
        "const double poles[] = {{biquadA[0], {q}, biquadA[2], {tap}, biquadA[4], biquadA[5], biquadA[6]}};\n\
         const Shape next({mode}, poles);\n\
         const double stageTrim = {trim}, post = {output}, send = {cascade};")
        .expect("writing to a string cannot fail");
    if name == "XHighpass" {
        setup.push_str(LIMIT);
    }
    setup.push_str(TRANSFER);

    // X starts with an unlabelled section. Z always runs A, even
    // when its dry signal is mixed back into the final output.
    let banks: &[&str] = if x {
        &["", "A", "B", "C", "D"]
    } else {
        &["A", "B", "C", "D"]
    };
    for (index, bank) in banks.iter().enumerate().rev() {
        let f = format!("biquad{bank}");
        for (i, lane) in [(7, 'L'), (11, 'R')] {
            let write = format!(
                "{f}[{}] = {f}[{i}]; {f}[{i}] = inputSample{lane}; {f}[{}] = {f}[{}];",
                i + 1,
                i + 3,
                i + 2
            );
            check_occurrences(name, &source[start..], &write, 1)?;
            writeln!(setup, "transfer({f}, {i});").expect("writing to a string cannot fail");
        }
        if index > 0 {
            writeln!(setup, "level *= ratio({}Wet);", bank.to_ascii_lowercase())
                .expect("writing to a string cannot fail");
        }
    }
    setup.push_str(
        "}\nprevious = next;\nfor (int i = 0; i < 7; ++i) last[i] = poles[i];\n\
        previousTrim = stageTrim; previousOutput = post; previousCascade = send;\n",
    );
    source.insert_str(start, &setup);
    Ok(())
}

// The limiter can move without changing the cutoff. Bring both
// previous outputs under its ceiling and retain the input/output ratio.
const LIMIT: &str = r"
    static double oldLimit = 1.;
    if (clipThreshold < oldLimit || oldLimit == 0.) {
        double target = fmin(oldLimit,clipThreshold);
        for (double *stage : {biquad,biquadA,biquadB,biquadC,biquadD}) {
            for (int i : {7,11}) {
                const double peak = fmax(fabs(stage[i+2]),fabs(stage[i+3]));
                if (target && peak <= target) continue;
                const double ratio = target ? target/peak : 0.;
                for(int j=i; j<i+4; ++j) {
                    stage[j] *= ratio;
                    if (fabs(stage[j]) < 1.18e-23) stage[j] = 0.;
                }
            }
        }
    }
    oldLimit = clipThreshold;
";

// Compare the reconstructed delays with two measured integrator responses.
const TRANSFER: &str = r"
    static double last[7]{}, previousTrim, previousOutput, previousCascade;
    if (previous.mode && previous.g != next.g) {
        double level = fmin(1., previousOutput/post) * fmin(1., stageTrim/previousTrim);
        auto ratio = [&](double w) {
            return fmin(1., (1-w+w*previousCascade) / (1-w+w*send));
        };
        auto transfer = [&](double* p, int i) {
            double one = last[3]*p[i] + last[4]*p[i+1] - last[5]*p[i+2] - last[6]*p[i+3];
            double two = last[4]*p[i] - last[6]*p[i+2];
            double first = one, second = two;
            next.move(previous, first, second, 0);
            first *= level;
            second *= level;
            if (next.mode == 2) {
                // In the high-pass, a one-ulp change before clipping can
                // move later samples by 1e-4. Check both residuals against
                // the numerical solution, then fix the rounding order for
                // the nonlinear loop.
                const double a = previous.g, b = next.g;
                const double v = a + 1/previous.q, w = b + 1/next.q;
                const double n = 1+v*v, m = 1+w*w;
                const double g0 = sqrt(1+a*a)/(1+a/previous.q+a*a)*sqrt(n);
                const double g1 = sqrt(1+b*b)/(1+b/next.q+b*b)*sqrt(m);
                const double s = fmin(1.,g1/g0)*level;
                const double quad = (two-(2*a*v/n-1)*one)/(2*a/n);
                two = s*((2*b*w/m-1)*one+(2*b/m)*quad);
                one *= s;
            } else {
                one = first;
                two = second;
            }
            const double inverse = 1./(poles[4]*poles[4]+poles[6]*poles[6]);
            const double z = two*inverse;
            p[i] = z*poles[4];
            p[i+2] = -z*poles[6];
            const double y = (one-poles[3]*p[i]+poles[5]*p[i+2])*inverse;
            p[i+1] = y*poles[4];
            p[i+3] = -y*poles[6];
            const double z1 = poles[3]*p[i]+poles[4]*p[i+1]-poles[5]*p[i+2]-poles[6]*p[i+3];
            const double z2 = poles[4]*p[i]-poles[6]*p[i+2];
            if (!(fabs(z1-first) < 1e-10 && fabs(z2-second) < 1e-10)) std::abort();
        };
";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stage_must_shift_both_direct_histories() {
        for name in ["XHighpass", "ZNotch"] {
            let mut source = String::from("while (--sampleFrames >= 0) {\n");
            for bank in ["", "A", "B", "C", "D"] {
                if bank.is_empty() && name == "ZNotch" {
                    continue;
                }
                let f = format!("biquad{bank}");
                writeln!(
                    source,
                    "{f}[8] = {f}[7]; {f}[7] = inputSampleL; {f}[10] = {f}[9];\n\
                     {f}[12] = {f}[11]; {f}[11] = inputSampleR; {f}[14] = {f}[13];"
                )
                .unwrap();
            }
            source.push('}');
            let mut missing = source.replace("biquadD[13]", "biquadC[13]");
            assert!(apply(name, &mut missing).is_err());
            apply(name, &mut source).unwrap();
            let lanes = if name == "ZNotch" { 8 } else { 10 };
            assert_eq!(source.matches("transfer(biquad").count(), lanes);
            assert_eq!(source.contains("level *= ratio(aWet)"), name == "XHighpass");
        }
    }
}
