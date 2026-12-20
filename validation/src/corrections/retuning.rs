//! Correct the temporary comparison hosts at the original filter stages.
//! The upstream profile always retains the original coefficient ramps.
mod classic;
mod driven;
mod feedback;
mod holt;
mod mid_bump;
mod svf;

use super::{check_occurrences, replace, unique_offset};
use std::{fmt::Write as _, io};

pub(super) enum Filter {
    Isolator,
    Console,
    Shelves,
    Preponderant,
    Classic,
    Driven,
    Holt,
    Svf,
    Feedback,
    MidBump,
    HeadBump,
}

pub(super) fn filter(name: &str) -> Option<Filter> {
    match name {
        "DubSub2" | "ToTape7" | "ToTape8" | "ToTape9" | "ToTape7Mono" | "ToTape8Mono"
        | "ToTape9Mono" => Some(Filter::HeadBump),
        "MidBump" | "ConsoleR" | "ConsoleRMono" => Some(Filter::MidBump),
        "Isolator2" | "Isolator3" => Some(Filter::Isolator),
        "ConsoleHBuss" | "ConsoleXBuss" => Some(Filter::Console),
        "Baxandall" | "Baxandall2" | "Baxandall3" | "DubPlate2" => Some(Filter::Shelves),
        "Holt" | "Holt2" | "Weight" => Some(Filter::Holt),
        "Acceleration2" | "Parametric" | "BiquadStack" | "ConsoleXChannel" | "ConsoleXPre"
        | "Exciter" | "BiquadHiLo" | "BiquadPlus" | "BiquadNonLin" | "PitchDelay"
        | "TapeDelay2" | "ZRegion2" | "BigAmp" | "FireAmp" | "LeadAmp" | "LilAmp" | "MidAmp"
        | "GrindAmp" | "CrickBass" | "YBandpass" | "YLowpass" | "YHighpass" | "YNotch"
        | "YNotBandpass" | "YNotLowpass" | "YNotHighpass" | "YNotNotch" | "ZBandpass2"
        | "ZHighpass2" | "ZLowpass2" | "ZNotch2" | "Dirt" | "Edge" | "Infinity" | "Infinity2"
        | "MatrixVerb" | "Isolator" | "XRegion" | "ZRegion" | "SlewSonic" | "Channel9"
        | "SmoothEQ" | "SmoothEQ2" => Some(Filter::Feedback),
        "Dattorro" | "Donut" | "Suzan" => Some(Filter::Svf),
        "Preponderant" => Some(Filter::Preponderant),
        "Biquad" | "BiquadDouble" | "BiquadTriple" | "BiquadStereo" | "BiquadOneHalf" => {
            Some(Filter::Classic)
        }
        "XLowpass" | "XHighpass" | "XBandpass" | "XNotch" | "ZLowpass" | "ZHighpass"
        | "ZBandpass" | "ZNotch" => Some(Filter::Driven),
        _ => None,
    }
}

impl Filter {
    pub(super) fn apply(self, name: &str, source: &mut String) -> io::Result<()> {
        let mut setup = String::new();
        match self {
            Self::Shelves => shelves(name, source, &mut setup)?,
            Self::Holt => return holt::apply(name, source),
            Self::Svf => return svf::apply(name, source),
            Self::HeadBump => return head_bump(name, source),
            Self::MidBump => return mid_bump::apply(name, source),
            Self::Feedback => return feedback::apply(name, source),
            Self::Driven => return driven::apply(name, source),
            Self::Classic => return classic::apply(name, source),
            Self::Preponderant => preponderant(name, source, &mut setup)?,
            Self::Isolator | Self::Console => {
                setup.push_str(RAMP);
                if matches!(self, Self::Isolator) {
                    isolator(name, source, &mut setup)?;
                } else {
                    console(name, source, &mut setup)?;
                    if name == "ConsoleXBuss" {
                        feedback::apply(name, source)?;
                    }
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
    static FilterHistory<Shape> priorShape;
    auto& previous=priorShape.get();
";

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

// The C++ filters use bank A when flip is set and B otherwise.
// A single-sample block only reaches the first bank.
fn phase_guard(first: bool) -> &'static str {
    if first {
        "if (sampleFrames>1 || (sampleFrames==1 && flip)) {"
    } else {
        "if (sampleFrames>1 || (sampleFrames==1 && !flip)) {"
    }
}

fn shelves(name: &str, source: &str, setup: &mut String) -> io::Result<()> {
    check_occurrences(name, source, "flip = !flip;", 1)?;
    setup.push_str(SHELF);
    for (band, kind) in [("treble", "H"), ("bass", "L")] {
        check_occurrences(name, source, &format!("double {band}Gain ="), 1)?;
        for bank in ['A', 'B'] {
            setup.push_str(phase_guard(bank == 'A'));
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
            setup.push('}');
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

// Keep the original coefficient math. Decode the two integrators from
// each prior band-pass and re-encode them using the new center frequency.
fn head_bump(name: &str, source: &mut String) -> io::Result<()> {
    let start = unique_offset(name, source, "hdbA[hdb_freq] =")?;
    let last = "hdbB[hdb_b2] = (1.0 - K / hdbB[hdb_reso] + K * K) * norm;";
    let end = unique_offset(name, source, last)? + last.len();
    check_occurrences(name, source, "oldHeadA", 0)?;
    let mut save = String::new();
    let mut restore = String::new();
    for bank in ["A", "B"] {
        writeln!(
            save,
            "const double oldHead{bank} = hdb{bank}[hdb_freq], gain{bank} = hdb{bank}[hdb_a0];"
        )
        .expect("write string");
        writeln!(
            restore,
            r"
        if (gain{bank} > 0.0 && oldHead{bank} != hdb{bank}[hdb_freq]) {{
            const double before = tan(M_PI * oldHead{bank});
            const double after = tan(M_PI * hdb{bank}[hdb_freq]);
            auto moveHead = [&](double &x, double &y) {{
                const double band = (x-y)*before/(2.0*gain{bank});
                const double low = -(x+y)/(2.0*gain{bank});
                x = hdb{bank}[hdb_a0]*(band/after-low);
                y = -hdb{bank}[hdb_a0]*(band/after+low);
            }};"
        )
        .expect("write string");
        let sides = if name.ends_with("Mono") { "L" } else { "LR" };
        for side in sides.chars() {
            writeln!(
                restore,
                "            moveHead(hdb{bank}[hdb_s{side}1], hdb{bank}[hdb_s{side}2]);"
            )
            .expect("write string");
        }
        restore.push_str("        }\n");
    }
    source.insert_str(end, &restore);
    source.insert_str(start, &save);
    Ok(())
}
