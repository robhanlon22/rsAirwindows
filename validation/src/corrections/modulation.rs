//! Check the modulation filters and moving heads using the original two
//! filter banks and forward, mirrored buffers.
//! Each reference process runs one precision at one rate.
use super::{check_occurrences, replace, source_changed, unique_offset};
use std::io;

pub(super) fn applies(name: &str) -> bool {
    matches!(
        name,
        "Chorus"
            | "ChorusEnsemble"
            | "Doublelay"
            | "Ensemble"
            | "GlitchShifter"
            | "StereoChorus"
            | "StereoDoubler"
            | "TripleSpread"
            | "Vibrato"
    )
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    // Keep both alternating accumulators in C++. Damping each independently
    // prevents either from leaking into the other mid-update.
    for channel in ['L', 'R'] {
        for (bank, other) in [("Odd", "Even"), ("Even", "Odd")] {
            let x = format!("air{bank}{channel}");
            let y = format!("air{other}{channel}");
            let old = format!("{x} = ({x} - (({x} - {y})/256.0)) / 1.0001;");
            let new = format!("{x} *= 7.0/9.0; if (fabs({x}) < 1.18e-23) {x} = 0;");
            replace(name, source, &old, 1, &new)?;
        }
    }
    if name == "Doublelay" {
        for (channel, other) in [('L', 'R'), ('R', 'L')] {
            let old = format!("inputSample{channel} += feedback{channel}*feedbackDirect;");
            let new = format!(
                r"
            static double dc{channel} = 0;
            const double slope{channel} = 10.0*M_PI*cycleEnd/getSampleRate();
            dc{channel} = dc{channel}*(1-slope{channel}) + feedback{channel}*slope{channel};
            const double ac{channel} = feedback{channel}-dc{channel};"
            );
            replace(name, source, &old, 1, &new)?;
            let old = format!("inputSample{channel} += feedback{other}*feedbackCross;");
            let new = format!(
                r"
            const double x{channel} = ac{channel}*feedbackDirect + ac{other}*feedbackCross;
            inputSample{channel} += fabs(x{channel}) <= 0.5 ? x{channel} : copysign(1.0-0.25/fabs(x{channel}), x{channel});"
            );
            replace(name, source, &old, 1, &new)?;
        }
    }
    if matches!(name, "Doublelay" | "StereoDoubler") {
        detune(name, source)?;
    }
    Ok(())
}

fn detune(name: &str, source: &mut String) -> io::Result<()> {
    // Preserve the original clock updates, head positions and tap equations.
    let start = unique_offset(name, source, "gplusL = gcountL+(int)adjust;")?;
    let wrap = unique_offset(name, source, "if (positionL[count] > width)")?;
    let heads = "for(count = 0; count < 8; count++)";
    let arm = source
        .get(start..wrap)
        .and_then(|s| s.rfind(heads))
        .ok_or_else(|| source_changed(name, "missing head wrap"))?;
    for side in ['L', 'R'] {
        let active = format!("tracking{side}[active{side}] = 1.0;");
        check_occurrences(name, &source[start..start + arm], &active, 2)?;
    }
    source.replace_range(start..start + arm, ARM);

    let write = "pR[bcountR+width] = pR[bcountR] = inputSampleR;";
    replace(
        name,
        source,
        write,
        1,
        &format!("{write}\n            pL[0] = pL[width]; pR[0] = pR[width];"),
    )?;

    let start = unique_offset(name, source, "if (trackingL[activeL] > 0.0)")?;
    let end = if name == "Doublelay" {
        "else inputSampleR = tempR[activeR];"
    } else {
        "{inputSampleR = tempR[activeR];}"
    };
    let stop = unique_offset(name, source, end)? + end.len();
    let splice = source
        .get(start..stop)
        .ok_or_else(|| source_changed(name, "missing splice"))?;
    for side in ['L', 'R'] {
        check_occurrences(
            name,
            &source[..start],
            &format!("temp{side}[count] /= 2;"),
            1,
        )?;
        check_occurrences(
            name,
            splice,
            &format!("active{side} = bestsplice{side};"),
            1,
        )?;
    }
    source.replace_range(start..stop, SPLICE);
    Ok(())
}

const ARM: &str = r"
            static int elapsed[2] = {};
            static int mix[2] = {-1, -1};
            static double previous[2] = {};
            const double retired[] = {pL[lastcountL%width+1], pR[lastcountR%width+1]};
            const int window = int(adjust);
            for (int side = 0; side < 2; ++side) {
                if (elapsed[side]) continue;
                const int head = side ? activeR : activeL;
                const int writer = side ? lastcountR : lastcountL;
                const double *pos = side ? lastpositionR : lastpositionL;
                double *score = side ? trackingR : trackingL;
                const double speed = side ? speedR : speedL;
                const double sign = speed > 1 ? 1 : -1;
                double gap = sign * (pos[head] - writer);
                if (gap < 0) gap += width;
                if (gap >= width-adjust || gap+fabs(speed-1) < width-adjust) continue;
                elapsed[side] = 1;
                for (int i = 0; i < 8; ++i) {
                    double offset = sign * (pos[i]-pos[head]);
                    if (offset >= 0) offset -= width;
                    score[i] = offset >= -adjust ? 0 : -1;
                }
            }
            ";

const SPLICE: &str = r"
            for (int side = 0; side < 2; ++side) {
                int &head = side ? activeR : activeL;
                int &next = side ? bestspliceR : bestspliceL;
                const int writer = side ? bcountR : bcountL;
                const double *p = side ? pR : pL;
                double *score = side ? trackingR : trackingL;
                double *taps = side ? tempR : tempL;
                const double position = side ? positionR[head] : positionL[head];
                const double fraction = position-floor(position);
                const int first = int(position) ? int(position) : width;
                const bool at = first == writer;
                if (at || first%width + 1 == writer) {
                    // Reconstruct the old triplet using the two overwritten
                    // slots. Read the newest triplet backwards in the mirror.
                    const auto tap = [](double a, double b, double c, double f) {
                        return (a*(1-f)+b+c*f-((a-b)-(b-c))/50)/2;
                    };
                    const double old = at
                        ? tap(retired[side], p[first+1], p[first+2], fraction)
                        : tap(previous[side], retired[side], p[first+2], fraction);
                    const double *now = p+writer+width;
                    const double recent = tap(now[0], now[-1], now[-2], 0);
                    const int target = at && fraction ? 32 : 0;
                    int &level = mix[side];
                    if (level < 0) level = target;
                    else if (level != target) level += target ? 1 : -1;
                    taps[head] = (recent*(32-level) + old*level)/32;
                } else mix[side] = -1;
                previous[side] = retired[side];
                double y = taps[head];
                int &tick = elapsed[side];
                if (tick && tick <= window) {
                    double best = -1;
                    for (int i = 0; i < 8; ++i) {
                        if (score[i] < 0) continue;
                        score[i] += fmax(0, 0.5-fabs(taps[i]-y));
                        if (score[i] > best) { best = score[i]; next = i; }
                    }
                } else if (tick) {
                    const double t = (tick-window)/adjust;
                    const double gain = t*t*(3-2*t);
                    y = y*(1-gain) + taps[next]*gain;
                }
                if (tick == window*2) { head = next; tick = 0; }
                else if (tick) ++tick;
                if (side) inputSampleR = y; else inputSampleL = y;
            }";
