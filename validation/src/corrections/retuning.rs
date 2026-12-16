//! Correct the temporary comparison hosts at the original filter stages.
//! The upstream profile always retains the original coefficient ramps.
mod classic;

use super::{check_occurrences, replace, unique_offset};
use std::{fmt::Write as _, io};

pub(super) enum Filter {
    Isolator,
    Console,
    Shelves,
    Preponderant,
    Classic,
}

pub(super) fn filter(name: &str) -> Option<Filter> {
    match name {
        "Isolator2" | "Isolator3" => Some(Filter::Isolator),
        "ConsoleHBuss" | "ConsoleXBuss" => Some(Filter::Console),
        "Baxandall" | "Baxandall2" | "Baxandall3" | "DubPlate2" => Some(Filter::Shelves),
        "Preponderant" => Some(Filter::Preponderant),
        "Biquad" | "BiquadDouble" | "BiquadTriple" | "BiquadStereo" | "BiquadOneHalf" => {
            Some(Filter::Classic)
        }
        _ => None,
    }
}

impl Filter {
    pub(super) fn apply(self, name: &str, source: &mut String) -> io::Result<()> {
        let mut setup = String::new();
        match self {
            Self::Shelves => shelves(name, source, &mut setup)?,
            Self::Classic => return classic::apply(name, source),
            Self::Preponderant => preponderant(name, source, &mut setup)?,
            Self::Isolator | Self::Console => {
                setup.push_str(RAMP);
                if matches!(self, Self::Isolator) {
                    isolator(name, source, &mut setup)?;
                } else {
                    console(name, source, &mut setup)?;
                }
                let ramp = "double temp = (double)sampleFrames/inFramesToProcess;";
                replace(
                    name,
                    source,
                    ramp,
                    1,
                    &format!("{ramp} const double weight = temp;"),
                )?;
            }
        }
        let start = unique_offset(name, source, "while (--sampleFrames >= 0)")?;
        source.insert_str(start, &setup);
        Ok(())
    }
}

// Independently solve both trapezoidal sections at each sample. Interpolate
// their answers. Rust instead interpolates a precomputed transition matrix.
// Every reference case runs a single instance in a new process.
const RAMP: &str = r"
    struct FilterRamp {
        struct Pole { double g, q; };
        struct Result { double out, band, low; };
        Pole previous{}, current{};

        void tune(double frequency, double q) {
            previous = current;
            current = {tan(M_PI * frequency), q};
            if (previous.g == 0) previous = current;
        }

        double run(double x, double& band, double& low, double w, bool high) const {
            auto solve = [&](Pole p) {
                const double unit = sqrt(1.0 + p.g * p.g);
                const double b = band * unit, l = low * unit;
                const double hp = (x - l - (p.g + 1.0 / p.q) * b)
                                / (1.0 + p.g / p.q + p.g * p.g);
                const double bp = b + p.g * hp;
                const double lp = l + p.g * bp;
                return Result{high ? hp : lp, (2*bp-b)/unit, (2*lp-l)/unit};
            };
            const auto a = solve(previous), b = solve(current);
            band = w*a.band + (1-w)*b.band;
            low = w*a.low + (1-w)*b.low;
            return w*a.out + (1-w)*b.out;
        }
    };
";

fn isolator(name: &str, source: &mut String, setup: &mut String) -> io::Result<()> {
    let banks: &[&str] = match name {
        "Isolator3" => &["hiquad", "biquad"],
        _ => &["biquad"],
    };
    for prefix in banks {
        for stage in 'A'..='G' {
            let f = format!("{prefix}{stage}");
            writeln!(
                setup,
                "static FilterRamp {f}Ramp; {f}Ramp.tune({f}[biq_freq], {f}[biq_reso]);"
            )
            .expect("writing to a string cannot fail");
            for ch in ['L', 'R'] {
                let x = format!("inputSample{ch}");
                let old = format!(
                    "outSample = ({x} * {f}[biq_a0]) + {f}[biq_s{ch}1];\n\t\t\
                    {f}[biq_s{ch}1] = ({x} * {f}[biq_a1]) - (outSample * {f}[biq_b1]) + {f}[biq_s{ch}2];\n\t\t\
                    {f}[biq_s{ch}2] = ({x} * {f}[biq_a2]) - (outSample * {f}[biq_b2]);"
                );
                let new = format!(
                    "outSample = {f}Ramp.run({x}, {f}[biq_s{ch}1], {f}[biq_s{ch}2], weight, false);"
                );
                replace(name, source, &old, 1, &new)?;
            }
        }
    }
    Ok(())
}

fn console(name: &str, source: &mut String, setup: &mut String) -> io::Result<()> {
    for (f, high) in [("highpass", true), ("lowpass", false)] {
        for (a, b, q) in [
            ('a', 'b', "1.93185165"),
            ('c', 'd', "0.70710678"),
            ('e', 'f', "0.51763809"),
        ] {
            let k = if name == "ConsoleHBuss" { "biqK" } else { "K" };
            check_occurrences(
                name,
                source,
                &format!("{f}[hilp_{b}B2] = (1.0 - {k} / {q} + {k} * {k}) * norm;"),
                1,
            )?;
            writeln!(
                setup,
                "static FilterRamp {f}{a}; {f}{a}.tune({f}[hilp_freq], {q});"
            )
            .expect("writing to a string cannot fail");
            for ch in ['L', 'R'] {
                let x = format!("inputSample{ch}");
                let old = format!(
                    "{f}[hilp_temp] = ({x}*{f}[hilp_{a}0])+{f}[hilp_{a}{ch}1];\n\t\t\t\
                    {f}[hilp_{a}{ch}1] = ({x}*{f}[hilp_{a}1])-({f}[hilp_temp]*{f}[hilp_{b}1])+{f}[hilp_{a}{ch}2];\n\t\t\t\
                    {f}[hilp_{a}{ch}2] = ({x}*{f}[hilp_{a}0])-({f}[hilp_temp]*{f}[hilp_{b}2]);"
                );
                let new = format!(
                    "{f}[hilp_temp] = {f}{a}.run({x}, {f}[hilp_{a}{ch}1], {f}[hilp_{a}{ch}2], weight, {high});"
                );
                replace(name, source, &old, 1, &new)?;
            }
        }
    }
    Ok(())
}

// The non-ramped shelves keep the original transposed biquad. At each
// boundary, convert the sum and difference of its two states to the new
// units. Q is fixed. Only increases need a correction for the output gain.
const SHELF: &str = r"
    struct Shelf {
        double g=0, scale=0, gain=0;
        void tune(double frequency, double q, double level, double& z1, double& z2) {
            const double k=tan(M_PI * frequency);
            const double unit=sqrt(1+k*k)/(1+k/q+k*k);
            if (g > 0 && (g != k || level > gain)) {
                double ratio=0.5*unit/scale;
                if (level > gain) ratio *= gain/level;
                const double sum=ratio*(z1+z2)*k/g;
                const double diff=ratio*(z1-z2);
                z1=sum+diff;
                z2=sum-diff;
            }
            g=k;
            scale=unit;
            gain=level;
        }
    };
";

fn shelves(name: &str, source: &str, setup: &mut String) -> io::Result<()> {
    setup.push_str(SHELF);
    for (band, kind) in [("treble", "H"), ("bass", "L")] {
        check_occurrences(name, source, &format!("double {band}Gain ="), 1)?;
        for bank in ['A', 'B'] {
            for ch in ['L', 'R'] {
                let id = format!("{band}{bank}{ch}");
                let [frequency, q, z1, z2] = if matches!(name, "Baxandall" | "Baxandall2") {
                    [0, 1, 7, 8].map(|i| format!("{id}[{i}]"))
                } else {
                    [
                        "freq",
                        "reso",
                        &format!("s{ch}{bank}1"),
                        &format!("s{ch}{bank}2"),
                    ]
                    .map(|field| format!("bax{kind}[bax_{field}]"))
                };
                for state in [&z1, &z2] {
                    check_occurrences(name, source, &format!("{state} = (inputSample{ch} *"), 1)?;
                }
                writeln!(
                     setup,
                     "static Shelf {id}Shelf; {id}Shelf.tune({frequency}, {q}, {band}Gain, {z1}, {z2});"
                )
                    .expect("writing to a string cannot fail");
            }
        }
    }
    Ok(())
}

// Solve the original three center frequencies directly. Rust prepares a
// transition matrix once per block. Here each sample runs the integrators.
fn preponderant(name: &str, source: &mut String, setup: &mut String) -> io::Result<()> {
    setup.push_str(
        r"
    auto bandpass = [](double x, double* filter, int slot) {
        const double g = tan(M_PI * filter[0]), q = filter[1];
        const double unit = sqrt((1.0 + g*g) * q);
        double& band = filter[slot];
        double& low = filter[slot + 1];
        const double b = band * unit, l = low * unit;
        const double hp = (x - l - (g + 1.0/q) * b) / (1.0 + g/q + g*g);
        const double bp = b + g*hp, lp = l + g*bp;
        band = (2*bp - b) / unit;
        low = (2*lp - l) / unit;
        return bp / q;
    };
    ",
    );
    for band in ['A', 'B', 'C'] {
        let f = format!("biquad{band}");
        for (ch, slot, next) in [('L', 7, 8), ('R', 9, 10)] {
            let input = format!("inputSample{ch}");
            let temp = format!("tempSample{ch}");
            let old = format!(
                "{temp} = ({input} * {f}[2]) + {f}[{slot}];\n\t\t\
                 {f}[{slot}] = -({temp} * {f}[5]) + {f}[{next}]; //BANDPASS form\n\t\t\
                 {f}[{next}] = ({input} * {f}[4]) - ({temp} * {f}[6]);"
            );
            let new = format!("{temp} = bandpass({input}, {f}, {slot});");
            replace(name, source, &old, 1, &new)?;
        }
    }
    Ok(())
}
