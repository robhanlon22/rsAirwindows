//! Recover the phase angle from the denominator in the original C++ loop.
//! Every comparison case runs in its own process.
use super::{check_occurrences, replace, unique_offset};
use std::{fmt::Write as _, io};

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    let mut setup = String::from(PROJECTION);
    match name {
        "BiquadHiLo" => cuts(name, source, 0)?,
        "SmoothEQ" | "SmoothEQ2" => crossovers(name, source, &mut setup)?,
        "Parametric" | "BiquadStack" | "ConsoleXBuss" | "ConsoleXChannel" | "ConsoleXPre" => {
            parametric(name, source, &mut setup)?;
            // The four EQ bands occupy the first twelve slots. The buss
            // uses its own continuous cut ramps.
            if matches!(name, "ConsoleXChannel" | "ConsoleXPre") {
                cuts(name, source, 12)?;
            }
        }
        "Acceleration2" => {
            // Only the smoothing cutoff follows Limit. Each reference
            // case renders at one rate with a fresh output filter.
            for (channel, slot) in [("L", 7), ("R", 9)] {
                let marker =
                    format!("tempSample = (inputSample{channel} * biquadA[2]) + biquadA[{slot}];");
                check_occurrences(name, source, &marker, 1)?;
            }
            setup.push_str(
                "retune(0, biquadA[5], biquadA[6], biquadA[7], biquadA[8], biquadA[9], biquadA[10]);\n",
            );
        }
        "Exciter" => {
            for (channel, slot) in [("L", 7), ("R", 9)] {
                let marker = format!(
                    "double outSample{channel} = (inputSample{channel} * biquad[2]) + biquad[{slot}];"
                );
                check_occurrences(name, source, &marker, 1)?;
            }
            setup.push_str(
                "retune(0, biquad[5], biquad[6], biquad[7], biquad[8], biquad[9], biquad[10]);\n",
            );
        }
        "BiquadPlus" | "BiquadNonLin" => {
            let marker = if name == "BiquadNonLin" {
                nonlinear_taps(name, source)?;
                "double dia0 ="
            } else {
                "double tempSample = (inputSampleL * biquad[biq_a0])"
            };
            insert(name, source, marker, &stereo("biquad", 0))?;
        }
        "TapeDelay2" | "PitchDelay" => {
            transport(name, source)?;
            setup.push_str(BOUND_HEAD);
        }
        "ZRegion2" => regions(name, source, &mut setup)?,
        "Infinity" | "Infinity2" | "MatrixVerb" => reverb(name, source, &mut setup)?,
        "XRegion" | "ZRegion" | "Isolator" | "SlewSonic" | "Channel9" => {
            direct(name, source, &mut setup)?;
        }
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
        _ if name.ends_with("Amp") || matches!(name, "CrickBass" | "Dirt" | "Edge") => {
            if matches!(name, "FireAmp" | "LeadAmp") {
                insert(
                    name,
                    source,
                    "iirLowpassL = (iirLowpassL * (1.0 - toneEQ))",
                    OPEN_TONE,
                )?;
            }
            let banks = if matches!(name, "Dirt" | "Edge") {
                "ABCDEFG"
            } else {
                "ABCDEF"
            };
            for (i, suffix) in banks.chars().enumerate() {
                let bank = format!("fix{suffix}");
                let marker =
                    format!("outSample = (inputSampleL * {bank}[fix_a0]) + {bank}[fix_sL1];");
                check_occurrences(name, source, &marker, 1)?;
                setup.push_str(&stereo(&bank, i));
                if !matches!(name, "Dirt" | "Edge") {
                    bound_history(name, source, &bank, "fix", "inputSample", 64)?;
                }
            }
        }
        _ => unreachable!(),
    }
    if matches!(name, "Channel9" | "BiquadNonLin") {
        setup=setup.replace(
            "static bool active[18] = {};",
            "static FilterHistory<bool[18]> activeState; auto& active=activeState.get();",
        ).replace(
            "static double last1[18] = {}, last2[18] = {};",
            "static FilterHistory<double[18]> d1,d2; auto& last1=d1.get(); auto& last2=d2.get();",
        ).replace(
            "static double lastTaps[5][7] = {};",
            "static FilterHistory<double[5][7]> taps; auto& lastTaps=taps.get();",
        ).replace("auto retune = []","auto retune = [&]");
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

// Each group of three C++ arrays is one crossover frequency. The first
// SmoothEQ uses A–C for the high split and D–F for the low split.
fn crossovers(name: &str, source: &mut String, setup: &mut String) -> io::Result<()> {
    let banks: &[&str] = if name == "SmoothEQ" {
        &[
            "besselA", "besselB", "besselC", "besselD", "besselE", "besselF",
        ]
    } else {
        for ch in ['L', 'R'] {
            let state = format!("low{ch}IIR");
            super::super::cuts::discharge(
                name,
                source,
                &format!("{state} = ({state}*lowCoef)"),
                "(1.0-lowCoef)",
                std::iter::once(state),
            )?;
        }
        &[
            "highA", "highB", "highC", "midA", "midB", "midC", "lowA", "lowB", "lowC",
        ]
    };
    for (slot, bank) in banks.iter().enumerate() {
        setup.push_str(&stereo(bank, slot));
        let band = if name == "SmoothEQ" {
            ["treble", "mid"][slot / 3]
        } else {
            ["treble", "highmid", "lowmid"][slot / 3]
        };
        bound_history(name, source, bank, "biq", band, 16)?;
    }
    Ok(())
}

// The current output is already in outSample. Apply the Rust bound to
// both delays together before the next input, independently for each side.
fn bound_history(
    name: &str,
    source: &mut String,
    bank: &str,
    prefix: &str,
    signal: &str,
    limit: u16,
) -> io::Result<()> {
    for ch in ['L', 'R'] {
        let marker = format!(
            "{bank}[{prefix}_s{ch}2] = ({signal}{ch} * {bank}[{prefix}_a2]) - (outSample * {bank}[{prefix}_b2]);"
        );
        let bound = format!(
            r"{marker}
            {{
                auto& a = {bank}[{prefix}_s{ch}1];
                auto& b = {bank}[{prefix}_s{ch}2];
                const double peak = fmax(fabs(a), fabs(b));
                if (peak > {limit}.) {{ a *= {limit}./peak; b *= {limit}./peak; }}
            }}"
        );
        replace(name, source, &marker, 1, &bound)?;
    }
    Ok(())
}

fn parametric(name: &str, source: &mut String, setup: &mut String) -> io::Result<()> {
    let banks: &[&str] = match name {
        "BiquadStack" => &["biqs"],
        "Parametric" => &["high", "hmid", "lmid"],
        _ => &["high", "hmid", "lmid", "bass"],
    };
    let mut calls = String::new();
    for (index, bank) in banks.iter().enumerate() {
        for (i, (tap, pole)) in [('a', 'b'), ('c', 'd'), ('e', 'f')].into_iter().enumerate() {
            for side in ['L', 'R'] {
                let first = format!(
                    "{bank}[biqs_{tap}{side}1] = {bank}[biqs_{tap}{side}2] - ({bank}[biqs_temp]*{bank}[biqs_{pole}1]);"
                );
                let second = format!(
                    "{bank}[biqs_{tap}{side}2] = ({bank}[biqs_out{side}] * -{bank}[biqs_dis]) - ({bank}[biqs_temp]*{bank}[biqs_{pole}2]);"
                );
                check_occurrences(name, source, &first, 1)?;
                check_occurrences(name, source, &second, 1)?;
            }
            writeln!(calls,"retune({}, {bank}[biqs_{pole}1], {bank}[biqs_{pole}2], {bank}[biqs_{tap}L1], {bank}[biqs_{tap}L2], {bank}[biqs_{tap}R1], {bank}[biqs_{tap}R2]);",index*3+i).expect("writing to a string cannot fail");
        }
    }
    if name == "BiquadStack" {
        let start = unique_offset(name, source, "while (--sampleFrames >= 0)")?;
        let ramp = unique_offset(
            name,
            source,
            "biqs[biqs_f2] = (biqs[biqs_fA2]*buf)+(biqs[biqs_fB2]*(1.0-buf));",
        )?;
        let first = unique_offset(
            name,
            source,
            "biqs[biqs_outL] = inputSampleL * fabs(biqs[biqs_level]);",
        )?;
        if !(start < ramp && ramp < first) {
            return Err(io::Error::other(
                "BiquadStack ramp moved outside the expected interval",
            ));
        }
        source.insert_str(first, &calls);
    } else {
        setup.push_str(&calls);
    }
    Ok(())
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

fn cuts(name: &str, source: &mut String, first_slot: usize) -> io::Result<()> {
    for (offset, bank) in [(0, "highpass"), (3, "lowpass")] {
        for (i, (tap, pole)) in [('a', 'b'), ('c', 'd'), ('e', 'f')].into_iter().enumerate() {
            let first = format!(
                "{bank}[hilp_temp] = (inputSampleL*{bank}[hilp_{tap}0])+{bank}[hilp_{tap}L1];"
            );
            let call = format!(
                "retune({}, {bank}[hilp_{pole}1], {bank}[hilp_{pole}2], {bank}[hilp_{tap}L1], {bank}[hilp_{tap}L2], {bank}[hilp_{tap}R1], {bank}[hilp_{tap}R2]);\n",
                first_slot + offset + i
            );
            insert(name, source, &first, &call)?;
        }
    }
    Ok(())
}

// The two residuals are coordinates of one state. Preserve their ratio.
const BOUND_HEAD: &str = r"
    auto boundHead = [](double *filter) {
        const double peak = std::fmax(std::abs(filter[7]), std::abs(filter[8]));
        if (peak > 16.) {
            const double gain = 16. / peak;
            filter[7] *= gain;
            filter[8] *= gain;
        }
    };
";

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
        for side in ["L", "R"] {
            let filter = format!("{bank}{side}");
            let end = format!(" - (tempSample * {filter}[6]);");
            let at = unique_offset(name, source, &end)? + end.len();
            source.insert_str(at, &format!("\nboundHead({filter});"));
        }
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
    static bool active[18] = {};
    static double last1[18] = {}, last2[18] = {};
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

fn reverb(name: &str, source: &str, setup: &mut String) -> io::Result<()> {
    for (i, suffix) in "ABC".chars().enumerate() {
        let bank = format!("biquad{suffix}");
        for (channel, slot) in [("L", 7), ("R", 9)] {
            let line = format!(
                "tempSample{channel} = (inputSample{channel} * {bank}[2]) + {bank}[{slot}];"
            );
            check_occurrences(name, source, &line, 1)?;
        }
        writeln!(
            setup,
            "retune({i}, {bank}[5], {bank}[6], {bank}[7], {bank}[8], {bank}[9], {bank}[10]);"
        )
        .expect("writing to a string cannot fail");
    }
    Ok(())
}

fn direct(name: &str, source: &str, setup: &mut String) -> io::Result<()> {
    setup.push_str(DIRECT);
    if let Some(banks) = match name {
        "Isolator" => Some("ABC"),
        "SlewSonic" => Some("ABCD"),
        "Channel9" => Some("AB"),
        _ => None,
    } {
        if name == "Channel9" {
            setup.push_str(CHANNEL_FILTERS);
        }
        for (i, suffix) in banks.chars().enumerate() {
            let bank = format!("biquad{suffix}");
            for (channel, slot) in [("L", 7), ("R", 11)] {
                let line = format!(
                    "{bank}[{}] = {bank}[{slot}]; {bank}[{slot}] = inputSample{channel};",
                    slot + 1
                );
                check_occurrences(name, source, &line, 1)?;
            }
            if name == "SlewSonic" {
                let mix = ["aWet", "bWet", "cWet", "aWet"][i];
                write!(setup, "if ({mix} > 0.) ").expect("write string");
            }
            writeln!(setup, "direct({i}, {bank}, 1.);").expect("writing to a string cannot fail");
        }
        if name == "Channel9" {
            setup.push_str("}\n");
        }
    } else {
        setup.push_str(BAND_GAIN);
        setup.push_str("static Band lastBand[5] = {};\ndouble carryGain = 1.;\n");
        for (i, (suffix, amount)) in [
            ("", "1."),
            ("A", "aWet"),
            ("B", "bWet"),
            ("C", "cWet"),
            ("D", "dWet"),
        ]
        .into_iter()
        .enumerate()
        .rev()
        {
            let bank = format!("biquad{suffix}");
            for slot in [9, 13] {
                check_occurrences(name, source, &format!("{bank}[{slot}] = outSample;"), 1)?;
            }
            writeln!(setup, "
                if ({amount} > 0.) {{
                    // A newly opened band has no previously applied gain.
                    if (!active[{i}]) lastBand[{i}] = {{0., compensation{suffix}, tan(M_PI*{bank}[0])}};
                    direct({i}, {bank}, bandGain(lastBand[{i}], {{clipFactor{suffix}, compensation{suffix}, tan(M_PI*{bank}[0])}}, {amount}, carryGain));
                }} else {{
                    // Keep the last response, but track the depth-dependent
                    // drive applied to the preceding bands.
                    lastBand[{i}].drive=clipFactor{suffix};
                }}").expect("writing to a string cannot fail");
        }
    }
    Ok(())
}

// Channel9 suspends the two ultrasonic filters in its first three
// modes. A menu fork copies the elapsed bypass along with its taps.
const CHANNEL_FILTERS: &str = r"
    struct Age { int off=0,quiet[2]={},missed[2]={}; };
    static FilterHistory<Age> ages;
    auto& age=ages.get();
    const bool enabled=biquadA[0]<.49999;
    for(int ch=0;ch<2;++ch) {
        if(fabs(*inputs[ch])>=1.18e-23) age.quiet[ch]=0;
        else if(age.quiet[ch]<2048) ++age.quiet[ch];
        else if(!enabled && age.missed[ch]<2048) ++age.missed[ch];
    }
    if(!enabled) age.off=std::min(2048,age.off+1);
    if(enabled) {
        for(int i=0;i<2 && age.off;++i) {
            double* bank=i==0 ? biquadA : biquadB;
            if(age.off>=2048) {
                std::fill(bank+7,bank+15,0.);
                active[i]=false;
            } else if(active[i]) {
                const double d=last1[i]*last1[i]-4.*last2[i];
                const double radius=d>0. ? .5*(fabs(last1[i])+sqrt(d)) : sqrt(last2[i]);
                for(int ch=0;ch<2;++ch) if(age.missed[ch]) {
                    const double gain=pow(radius,age.missed[ch]);
                    for(int j=7+4*ch;j<11+4*ch;++j) {
                        bank[j]*=gain;
                        if(fabs(bank[j])<1.18e-23) bank[j]=0.;
                    }
                }
            }
        }
        age.off=age.missed[0]=age.missed[1]=0;
";

// Reconstruct the response to two silent samples using the previous
// coefficients. Solve the new two-tap representation for both channels.
const DIRECT: &str = r"
    static double lastTaps[5][7] = {};
    auto direct = [&](int i,double* bank,double level) {
        auto* old=lastTaps[i];
        if (active[i] && level==1. && old[5]==bank[5] && old[6]==bank[6]) return;
        auto read = [&](double *p) {
            const double a = old[3]*p[0]+old[4]*p[1]-old[5]*p[2]-old[6]*p[3];
            const double b = old[4]*p[0]-old[6]*p[2];
            return std::make_pair(a,b);
        };
        auto l=read(bank+7), r=read(bank+11);
        const bool used=active[i];
        retune(i,bank[5],bank[6],l.first,l.second,r.first,r.second);
        for(int j=3; j<=6; ++j) old[j]=bank[j];
        if (!used) return;
        const double norm=bank[4]*bank[4]+bank[6]*bank[6];
        auto write = [&](double* p,double a,double b) {
            const double x=level*b/norm;
            p[0]=x*bank[4];
            p[2]=-x*bank[6];
            const double y=(level*a-bank[3]*p[0]+bank[5]*p[2])/norm;
            p[1]=y*bank[4];
            p[3]=-y*bank[6];
        };
        write(bank+7,l.first,l.second);
        write(bank+11,r.first,r.second);
    };
";

// Compute the band overlap by driving the previous analog response
// at the new center. Scale all later stages before updating any sample.
fn regions(name: &str, source: &mut String, setup: &mut String) -> io::Result<()> {
    setup.push_str(BAND_GAIN);
    setup.push_str(
        r"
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

const BAND_GAIN: &str = r"
    struct Band { double drive, scale, center; };
    auto bandGain = [](Band& previous, Band now, double amount, double& carryGain) {
        const Band old = previous;
        previous = now;
        if (old.scale==0.) return 1.;
        const double u = old.center * now.center;
        const double v = 0.7071*(old.center*old.center-now.center*now.center);
        const double match = u/hypot(u,v);
        const double level = carryGain*match*fmin(1.,now.scale/old.scale);
        const double before = fmax(1., match*old.drive/old.scale);
        const double ratio = (1.-amount+amount*before)/(1.-amount+amount*now.drive/now.scale);
        carryGain *= fmin(1.,ratio);
        return level;
    };
";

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
        if (stageMix[i] == 0.) {
            lastBand[i].drive = now.drive;
            continue;
        }
        // No previous signal passes through an unused band.
        if (!active[i]) lastBand[i] = {0., now.scale, now.center};
        const double level = bandGain(lastBand[i], now, stageMix[i], carryGain);
        for (auto tap : {biq_sL1,biq_sL2,biq_sR1,biq_sR2}) bandState[i][tap] *= level;
    }
";
