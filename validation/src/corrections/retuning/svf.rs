//! Reconstruct the energy of a state-variable filter from the current
//! and predicted low samples in the comparison host.
use super::{check_occurrences, replace, unique_offset};
use std::io;

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    let start = unique_offset(name, source, "while (--sampleFrames >= 0)")?;
    source.insert_str(start, PROJECTION);
    let (freq, damping) = if name == "Donut" {
        ("mFreq", "mReso")
    } else {
        ("freq", "reso")
    };
    for (index, lane) in ['L', 'R'].into_iter().enumerate() {
        let stages = if name == "Suzan" {
            &["A", "B", "C"][..]
        } else {
            &[""][..]
        };
        let transfer = if name == "Suzan" {
            format!(
                "moveState({index}, {freq}, {damping}, lowA{lane}, bandA{lane}, &lowB{lane}, &bandB{lane}, &lowC{lane}, &bandC{lane});"
            )
        } else {
            format!(
                "moveState({index}, {freq}, {damping}, low{lane}, band{lane}, nullptr, nullptr, nullptr, nullptr);"
            )
        };
        for (i, stage) in stages.iter().enumerate() {
            let low = format!("low{stage}{lane}");
            let band = format!("band{stage}{lane}");
            let driver = if *stage == "C" {
                format!("bandB{lane}")
            } else {
                band.clone()
            };
            let line = format!(
                "{low} += {freq}*{driver}; {band} += {freq}*(({damping}*inputSample{lane})-{low}-({damping}*{band}));"
            );
            let pre = if i == 0 { &transfer } else { "" };
            replace(
                name,
                source,
                &line,
                1,
                &format!("{pre}\n{line}\nreleasePair({low}, {band}, {freq});"),
            )?;
        }
    }
    check_occurrences(name, source, "moveState(", 2)
}

// Each comparison case has its own process. Rebuild the coordinates
// from two low readings. Keep the original integrator updates in place.
const PROJECTION: &str = r"
    static double lastCut[2] = {-1.,-1.}, lastDamp[2] = {};
    auto moveState = [&](int lane, double f, double d, double& l, double& b,
                         double *l2, double *b2, double *l3, double *b3) {
        const double g = lastCut[lane], e = lastDamp[lane];
        lastCut[lane] = f;
        lastDamp[lane] = d;
        if (g < 0. || (fabs(g-f) <= 0x1p-51 && fabs(e-d) <= 0x1p-51)) return;
        auto weight = [](double x, double y) {
            return sqrt(4. - x*x - 2.*x*y) * 0.5;
        };
        const double a = weight(g,e), c = weight(f,d);
        const double gain = fmin(1., fmin(c/a, sqrt(d/e)));
        auto convert = [&](double &low, double &band) {
            const double predicted = low + g*band;
            const double middle = (low+predicted)*0.5;
            band = (a*band)*gain/c;
            low = gain*middle - f*band/2.;
        };
        convert(l,b);
        if (l2) {
            convert(*l2,*b2);
            *l3 = *l2 + f*(*b2);
            *b3 *= gain;
        }
    };
    auto releasePair = [](double &l, double &b, double f) {
        if (f < 0.00002) {
            const double depth = 1. - f/0.00002;
            const double r = 1. - depth*depth/128.;
            l = fabs(l)<1e-30 ? 0. : r*l;
            b = fabs(b)<1e-30 ? 0. : r*b;
        }
        const double peak = fmax(fabs(l),fabs(b));
        if (peak>16.) { l *= 16./peak; b *= 16./peak; }
    };
";
