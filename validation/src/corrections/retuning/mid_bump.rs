//! Transport the two MidBump delays using the old and new pole angles.
//! The console processors change tuning on the smoothing clock.
use super::{check_occurrences, replace, unique_offset};
use std::{fmt::Write as _, io};

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    let console = name != "MidBump";
    let sides = if name == "ConsoleRMono" { "L" } else { "LR" };
    let start = if console {
        "if (bezier[bezierHigh] != bezier[bezierHigh_A])"
    } else {
        "while (--sampleFrames >= 0)"
    };
    let mut save = String::new();
    let mut calls = String::from(PROJECT);
    for (band, label, taps, last) in [
        ("high", "High", 5, "C"),
        ("mid", "Mid", 6, "D"),
        ("low", "Low", 7, "E"),
    ] {
        let (f, q) = if console {
            (
                format!("bezier[bezier{label}F]"),
                format!("bezier[bezier{label}Q]"),
            )
        } else {
            (format!("{band}F"), format!("{band}Q"))
        };
        if console {
            // Keep the level curve and the original control clock. Normalize
            // against the smoothed poles just before mixing either channel.
            let level = if label == "Mid" { "Hmid" } else { label };
            let target = format!("bezier[bezier{level}_A]");
            replace(
                name,
                source,
                &format!(
                    "sqrt((pow({target},3.0)/bezier[bezier{label}F_A])/bezier[bezier{label}Q_A])"
                ),
                1,
                &format!("sqrt(pow({target},3.0))"),
            )?;
            let step = if label == "High" {
                format!("(oversample ? 2.0*{f} : {f})")
            } else {
                f.clone()
            };
            writeln!(
                calls,
                "const double {band}Gain=bezier[bezier{level}]/sqrt({step}*{q});"
            )
            .expect("write string");
            for side in sides.chars() {
                let tap = format!("mbp[mbp_{band}{last}{side}]");
                replace(
                    name,
                    source,
                    &format!("{tap}*bezier[bezier{level}]"),
                    1,
                    &format!("{tap}*{band}Gain"),
                )?;
            }
        }
        // The plain MidBump host runs a single stereo instance per process.
        // Mono AU kernels read their own previous smoothed tuning instead.
        let storage = if console { "const" } else { "static" };
        writeln!(save, "{storage} double old{label}F={f}, old{label}Q={q};").expect("write string");
        for side in sides.chars() {
            let first = format!("mbp_{band}N{side}");
            let marker = format!("mbp[{first}] = {f}*mbp[mbp_{band}O{side}] + mbp[{first}];");
            check_occurrences(name, source, &marker, if band == "high" { 2 } else { 1 })?;
            writeln!(calls,"static_assert(mbp_{band}{last}{side} - {first} + 1 == {taps});\nproject(&mbp[{first}], {taps}, old{label}F, old{label}Q, {f}, {q});").expect("write string");
        }
        if !console {
            writeln!(calls, "old{label}F={f}; old{label}Q={q};").expect("write string");
        }
    }
    let before = unique_offset(name, source, start)?;
    if console {
        let after = unique_offset(name, source, "double mbpSample = inputSampleL;")?;
        if after <= before {
            return Err(io::Error::other("missing ConsoleR control interval"));
        }
        source.insert_str(after, &calls);
    } else {
        save.push_str(&calls);
    }
    source.insert_str(before, &save);
    Ok(())
}

const PROJECT: &str = r"
    auto project=[](double *h,int count,double oldF,double oldQ,double f,double q){
        if (oldF==f && oldQ==q) return;
        const double from=acos(oldF/(2.-oldQ)-1.), to=acos(f/(2.-q)-1.);
        const double loss=sqrt(q*(2.-q)/(oldQ*(2.-oldQ)));
        const double carry=cos((to-from)*.5)*fmin(1.,loss);
        const double other=(h[0]+h[1]*(1.+cos(from)))/sin(from);
        h[0]=carry*(other*sin(to)-h[1]*(1.+cos(to)));
        h[1]*=carry;
        const double makeup=fmin(1.,sqrt(f*q/(oldF*oldQ)));
        for(int i=0;i<count;++i) h[i]*=makeup;
    };
";
