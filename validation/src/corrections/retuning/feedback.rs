//! Recover the phase angle from the denominator in the original C++ loop.
//! Every comparison case runs in its own process.
use super::{check_occurrences, replace, unique_offset};
use std::io;

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    let mut setup = String::from(PROJECTION);
    match name {
        "BiquadHiLo" => cuts(name, source)?,
        "BiquadPlus" | "BiquadNonLin" => {
            let marker = if name == "BiquadNonLin" {
                nonlinear_taps(name, source)?;
                "double dia0 ="
            } else {
                "double tempSample = (inputSampleL * biquad[biq_a0])"
            };
            insert(name, source, marker, &stereo("biquad", 0))?;
        }
        "TapeDelay2" | "PitchDelay" => transport(name, source)?,
        "ZRegion2" => regions(name, source, &mut setup)?,
        _ if name.starts_with('Y') => {
            let marker = "temp = (inputSampleL * biquad[biq_a0]) + biquad[biq_sL1];";
            insert(name, source, marker, &stereo("biquad", 0))?;
        }
        _ if name.starts_with('Z') => {
            for (i, suffix) in "ABCD".chars().enumerate() {
                let bank = format!("biquad{suffix}");
                band(name, source, &bank, i)?;
            }
        }
        _ if name.ends_with("Amp") || name == "CrickBass" => {
            if matches!(name, "FireAmp" | "LeadAmp") {
                insert(
                    name,
                    source,
                    "iirLowpassL = (iirLowpassL * (1.0 - toneEQ))",
                    OPEN_TONE,
                )?;
            }
            for (i, suffix) in "ABCDEF".chars().enumerate() {
                let bank = format!("fix{suffix}");
                let marker =
                    format!("outSample = (inputSampleL * {bank}[fix_a0]) + {bank}[fix_sL1];");
                check_occurrences(name, source, &marker, 1)?;
                setup.push_str(&stereo(&bank, i));
            }
        }
        _ => unreachable!(),
    }
    insert(name, source, "while (--sampleFrames >= 0)", &setup)
}

fn insert(name: &str, source: &mut String, marker: &str, body: &str) -> io::Result<()> {
    let offset = unique_offset(name, source, marker)?;
    source.insert_str(offset, body);
    Ok(())
}

fn stereo(bank: &str, slot: usize) -> String {
    let tag = if bank.starts_with("fix") {
        "fix"
    } else {
        "biq"
    };
    format!(
        "retune({slot}, {bank}[{tag}_b1], {bank}[{tag}_b2], {bank}[{tag}_sL1], {bank}[{tag}_sL2], {bank}[{tag}_sR1], {bank}[{tag}_sR2]);\n"
    )
}

fn band(name: &str, source: &mut String, bank: &str, slot: usize) -> io::Result<()> {
    let marker = format!("outSample = (inputSampleL * {bank}[biq_a0]) + {bank}[biq_sL1];");
    insert(name, source, &marker, &stereo(bank, slot))
}

fn nonlinear_taps(name: &str, source: &mut String) -> io::Result<()> {
    let polarity = "if (type == 1) dia2 = -dia2;";
    replace(name, source, polarity, 2, "")?;
    for (lane, declaration) in [("L", "double "), ("R", "")] {
        replace(
            name,
            source,
            &format!("{declaration}dia2 = dia0; //if lowpass, use this in both places"),
            1,
            &format!(
                "{declaration}dia2 = std::clamp(biquad[biq_a2] * fabs(1.0+inputSample{lane}*nonLin), -1., 1.);"
            ),
        )?;
    }
    Ok(())
}

fn cuts(name: &str, source: &mut String) -> io::Result<()> {
    for (offset, bank) in [(0, "highpass"), (3, "lowpass")] {
        for (i, (tap, pole)) in [('a', 'b'), ('c', 'd'), ('e', 'f')].into_iter().enumerate() {
            let first = format!(
                "{bank}[hilp_temp] = (inputSampleL*{bank}[hilp_{tap}0])+{bank}[hilp_{tap}L1];"
            );
            let call = format!(
                "retune({}, {bank}[hilp_{pole}1], {bank}[hilp_{pole}2], {bank}[hilp_{tap}L1], {bank}[hilp_{tap}L2], {bank}[hilp_{tap}R1], {bank}[hilp_{tap}R2]);\n",
                offset + i
            );
            insert(name, source, &first, &call)?;
        }
    }
    Ok(())
}

fn transport(name: &str, source: &mut String) -> io::Result<()> {
    for (i, (bank, input)) in [("regenFilter", "newSample"), ("outFilter", "inputSampleL")]
        .into_iter()
        .enumerate()
    {
        let prefix = if i == 0 { "double " } else { "" };
        let marker = format!("{prefix}tempSample = ({input} * {bank}L[2]) + {bank}L[7];");
        let call = format!(
            "retune({i}, {bank}L[5], {bank}L[6], {bank}L[7], {bank}L[8], {bank}R[7], {bank}R[8]);\n"
        );
        insert(name, source, &marker, &call)?;
    }
    Ok(())
}

// Both channels share the opening rate in the two power stages.
const OPEN_TONE: &str = r"
    static double position = B;
    position = fmin(B, position + 1. / (0.008 * samplerate));
    toneEQ = (position / samplerate) * 22050.;
";

const PROJECTION: &str = r"
    static bool active[6] = {};
    static double last1[6] = {}, last2[6] = {};
    auto retune = [](int i, double b1, double b2,
                     double &l1, double &l2, double &r1, double &r2) {
        const double p = last1[i], q = last2[i];
        last1[i] = b1;
        last2[i] = b2;
        if (!active[i]) {active[i] = true; return;}
        if (fabs(p-b1) <= 0x1p-51 && fabs(q-b2) <= 0x1p-51) return;
        const double from = acos(p / (1.+q)), to = acos(b1 / (1.+b2));
        const double duration = sqrt((1.-b2*b2)/(1.-q*q));
        const double gain = cos((to-from)*0.5) * fmin(1., duration);
        auto project = [&](double &first, double &second) {
            double other = (second-first*cos(from))/sin(from);
            second = gain*(first*cos(to) + other*sin(to));
            first *= gain;
        };
        project(l1,l2);
        project(r1,r2);
    };
";

// Compute the band overlap by driving the previous analog response
// at the new center. Scale all later stages before updating any sample.
fn regions(name: &str, source: &mut String, setup: &mut String) -> io::Result<()> {
    use std::fmt::Write as _;
    setup.push_str(
        r"
    struct Band { double drive, scale, center; };
    static Band regionEnd[5] = {}, lastBand[5] = {};
    Band regionStart[5] = {};
    const Band nextBand[5] = {
    ",
    );
    let mut mapping = String::new();
    for (i, suffix) in ["", "A", "B", "C", "D"].into_iter().enumerate() {
        let bank = format!("biquad{suffix}");
        band(name, source, &bank, i)?;
        writeln!(
            setup,
            "{{clipFactor{suffix}, compensation{suffix}, tan(M_PI * {bank}[biq_freq])}},"
        )
        .expect("writing to a string cannot fail");
        writeln!(mapping,"const double clipFactor{suffix} = currentBand[{i}].drive, compensation{suffix} = currentBand[{i}].scale;").expect("writing to a string cannot fail");
    }
    setup.push_str(
        r"
    };
    for (int i=0;i<5;++i) {
        regionStart[i] = regionEnd[i].scale ? regionEnd[i] : nextBand[i];
        regionEnd[i] = nextBand[i];
    }
    ",
    );
    let trim = "if (inTrim != 1.0) {inputSampleL *= inTrim; inputSampleR *= inTrim;}";
    insert(name, source, trim, &format!("{LEVELS}{mapping}"))?;
    check_occurrences(name, source, "retune(", 5)
}

const LEVELS: &str = r"
    const double stageMix[5] = {1., aWet, bWet, cWet, dWet};
    double *bandState[5] = {biquad, biquadA, biquadB, biquadC, biquadD};
    Band currentBand[5];
    double carryGain = 1.;
    for (int i=4;i>=0;--i) {
        const auto start = regionStart[i], end = regionEnd[i];
        auto at = [&](double a,double b){return a==b ? b : a*temp + b*(1.-temp);};
        const Band now = {at(start.drive,end.drive), at(start.scale,end.scale), at(start.center,end.center)};
        currentBand[i] = now;
        const Band old = lastBand[i];
        lastBand[i] = now;
        if (old.scale==0.) continue;
        const double u = old.center * now.center;
        const double v = 0.7071*(old.center*old.center-now.center*now.center);
        const double match = u/hypot(u,v);
        const double level = carryGain*match*fmin(1.,now.scale/old.scale);
        for (auto tap : {biq_sL1,biq_sL2,biq_sR1,biq_sR2}) bandState[i][tap] *= level;
        const double amount = stageMix[i];
        const double before = fmax(1., match*old.drive/old.scale);
        const double ratio = (1.-amount+amount*before)/(1.-amount+amount*now.drive/now.scale);
        carryGain *= fmin(1.,ratio);
    }
";
