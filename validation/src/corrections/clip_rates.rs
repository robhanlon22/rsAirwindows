//! Exercise the original clipping code at each neighboring integer
//! spacing. Preserve all upstream input, gain, dither and channel types.
use super::{check_occurrences, replace, source_changed};
use std::io;

pub(super) fn applies(name: &str) -> bool {
    matches!(
        name,
        "PeaksOnly"
            | "ClipOnly"
            | "ClipOnly2"
            | "ClipOnly3"
            | "ClipSoftly"
            | "FinalClip"
            | "ADClip8"
            | "ADClip9"
    )
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    match name {
        "PeaksOnly" => allpasses(name, source),
        "OneCornerClip" => {
            replace(
                name,
                source,
                "if (overallscale > 0.0) voicing /= overallscale;",
                1,
                "",
            )?;
            timed(
                name,
                source,
                false,
                "if (inputSampleL > posTargetL)",
                "if (wet !=1.0)",
            )
        }
        "ClipOnly" => {
            replace(
                name,
                source,
                "*out1 = lastSampleL;",
                1,
                "auto correctedL = lastSampleL;",
            )?;
            replace(
                name,
                source,
                "*out2 = lastSampleR;",
                1,
                "auto correctedR = lastSampleR;",
            )?;
            replace(
                name,
                source,
                "lastSampleR = inputSampleR;",
                1,
                "lastSampleR = inputSampleR;
            inputSampleL=correctedL; inputSampleR=correctedR;
            *out1 = inputSampleL; *out2 = inputSampleR;",
            )?;
            timed(
                name,
                source,
                false,
                "if (inputSampleL > 4.0)",
                "*out1 = inputSampleL;",
            )
        }
        "ClipOnly2" => clip_only2(name, source, false),
        "ClipOnly3" => timed(name, source, false, "//begin ClipOnly3", "//end ClipOnly3"),
        "FinalClip" => timed(
            name,
            source,
            false,
            "if (inputSampleL > 4.0)",
            "//end ClipOnly2",
        ),
        "ClipSoftly" => timed(
            name,
            source,
            false,
            "double softSpeed =",
            "*out1 = inputSampleL;",
        ),
        "ADClip7" => {
            for offset in ["offsetL1", "offsetH1"] {
                replace(name, source, &format!("{offset} *= overallscale;"), 1, "")?;
            }
            // The two phases read the same previous overshoot history.
            // Commit a new magnitude only once, after phase interpolation.
            for side in ["L", "R"] {
                let write = format!(
                    "b{side}[count+11020] = b{side}[count] = std::min(overshoot{side}, 0.5 * std::numeric_limits<float>::max());"
                );
                replace(name, source, &write, 1, "")?;
            }
            replace(
                name,
                source,
                "gcount--;",
                1,
                "struct Grid {
                     const float* samples; int count; double scale;
                     float operator[](int i) const {
                         const double age=(i-count)*scale;
                         const int k=count+int(age);
                         const double a=samples[k], b=samples[k+1];
                         return float(a+(b-a)*(age-int(age)));
                     }
                 };
                 Grid bL{this->bL,count,overallscale}, bR{this->bR,count,overallscale};",
            )?;
            timed(
                name,
                source,
                false,
                "overshootL = fabs(inputSampleL) - refclipL;",
                "//final iron bar",
            )
        }
        "ADClip8" => cascade(name, source),
        "ADClip9" => {
            replace(
                name,
                source,
                "static double previousDrive = drive;",
                1,
                "if (!previousDrive) previousDrive = drive;",
            )?;
            timed(
                name,
                source,
                false,
                "double overshootL = lastDryL;",
                "//this is our output mode switch",
            )
        }
        _ => Ok(()),
    }
}

pub(super) fn clip_only2(name: &str, source: &mut String, mono: bool) -> io::Result<()> {
    timed(
        name,
        source,
        mono,
        "//begin ClipOnly2 stereo",
        "//end ClipOnly2",
    )
}

// Reference generation runs one instance at a fixed rate per process.
// Dual-mono AU references have one kernel instance per channel.
fn timed(name: &str, source: &mut String, mono: bool, begin: &str, end: &str) -> io::Result<()> {
    check_occurrences(name, source, begin, 1)?;
    check_occurrences(name, source, end, if name == "ADClip9" { 2 } else { 1 })?;
    let start = source.find(begin).expect("checked marker");
    let mut stop = source.rfind(end).expect("checked marker");
    if name == "ClipSoftly" {
        // Dither must run once on each aligned output frame.
        stop = source[start..stop]
            .find("//begin ")
            .ok_or_else(|| source_changed(name, "missing dither"))?
            + start;
    }
    if start >= stop {
        return Err(source_changed(name, "reversed clipping markers"));
    }
    let body = &source[start..stop];
    let (extra, aliases) = match name {
        "Pressure5" => ("double slew;", ", phaseSlew"),
        "ADClip7" => (
            "double refclipL=.99, refclipR=.99, lowsL, lowsR, iirLowsAL, iirLowsAR, iirLowsBL, iirLowsBR;",
            ", refclipL, refclipR, lowsL, lowsR, iirLowsAL, iirLowsAR, iirLowsBL, iirLowsBR",
        ),
        "ADClip9" => (
            "double lastDryL, lastDryR, previousDrive;",
            ", lastDryL, lastDryR, previousDrive",
        ),
        "OneCornerClip" => (
            "double posTargetL, negTargetL, posTargetR, negTargetR, prevPos, prevNeg;",
            ", posTargetL, negTargetL, posTargetR, negTargetR, prevPos, prevNeg",
        ),
        _ => ("", ""),
    };
    let rate = if mono {
        "GetSampleRate()"
    } else {
        "getSampleRate()"
    };
    let right = if mono { "0." } else { "inputSampleR" };
    let store = if mono {
        ""
    } else {
        "inputSampleR = result[1];"
    };
    let current = matches!(name, "OneCornerClip" | "ADClip7");
    let (channels, monitor, commit) =
        if name == "ADClip7" {
            (4,", overshootL, overshootR",
         "bL[count+11020]=bL[count]=std::min(result[2], .5*std::numeric_limits<float>::max());
          bR[count+11020]=bR[count]=std::min(result[3], .5*std::numeric_limits<float>::max());
          gcount--;")
        } else {
            (2, "", "")
        };
    let retarget = if name == "OneCornerClip" {
        "if (posThreshold != prevPos) prevPos = posTargetL = posTargetR = posThreshold;
         if (negThreshold != prevNeg) prevNeg = negTargetL = negTargetR = negThreshold;"
    } else {
        ""
    };
    let correction = format!(
        r"
    struct ClipPhase {{
        double lastSampleL, lastSampleR;
        bool wasPosClipL, wasNegClipL, wasPosClipR, wasNegClipR;
        {extra}
    }};
    using Pair = std::array<double, {channels}>;
    struct ClipChannel {{
        ClipPhase phases[5], shorter[4];
        Pair delayed;
        size_t tick;
    }};
    static auto* firstKernel = this;
    static ClipChannel channels[2] = {{}};
    auto& channel = channels[this != firstKernel];
    const double period = {rate} / 44100.;
    const int frames = int(ceil(period));
    const auto originalL = inputSampleL;
    const auto originalR = {right};
    auto advance = [&](ClipPhase& phase) -> Pair {{
        auto& [lastSampleL, lastSampleR, wasPosClipL, wasNegClipL, wasPosClipR, wasNegClipR{aliases}] = phase;
        auto inputSampleL = originalL;
        auto inputSampleR = originalR;
        const int spacing = 1;
        double intermediateL[2] = {{}}, intermediateR[2] = {{}};
        double slewL[3] = {{}}, slewR[3] = {{}};
        {retarget}
        {body}
        return {{inputSampleL, inputSampleR{monitor}}};
    }};
    auto result = advance(channel.phases[channel.tick % frames]);
    if (period != frames) {{
        const auto candidate = advance(channel.shorter[channel.tick % (frames - 1)]);
        auto& delayed = channel.delayed;
        if ({current}) delayed = candidate;
        for (size_t j = 0; j < {channels}; ++j) {{
            if (delayed[j] != result[j])
                result[j] += (frames - period) * (delayed[j] - result[j]);
        }}
        delayed = candidate;
    }}
    ++channel.tick;
    inputSampleL = result[0];
    {store}
    {commit}
    "
    );
    source.replace_range(start..stop, &correction);
    Ok(())
}

fn allpasses(name: &str, source: &mut String) -> io::Result<()> {
    replace(
        name,
        source,
        "int allpasstemp = 0;",
        1,
        r"int allpasstemp = 0;
    // Third-order Thiran in direct form, independent of Rust's
    // transposed state implementation.
    struct Fraction {
        double x[3]{}, y[3]{};
        double read(double input, double d) {
            const double a = (d-3.)/(d+1.);
            const double b = a*(d-2.)/(d+2.);
            const double c = b*(d-1.)/(d+3.);
            const double result = x[2]-c*input+3.*b*x[0]-3.*a*x[1]+3.*a*y[0]-3.*b*y[1]+c*y[2];
            for (int j=2; j>0; --j) {x[j]=x[j-1];y[j]=y[j-1];}
            x[0]=input; y[0]=result;
            return result;
        }
    };",
    )?;
    for (bank, ticks) in ['a', 'b', 'c', 'd'].into_iter().zip([149, 179, 191, 223]) {
        replace(
            name,
            source,
            &format!("int {bank}m = (int){ticks}.0 * overallscale;"),
            1,
            &format!("int {bank}m = int(round({ticks}.0 * overallscale))-3;"),
        )?;
        for side in ["L", "R"] {
            let tap = format!("{bank}{side}");
            let age = format!("{ticks}.0 * overallscale-{bank}m");
            replace(
                name,
                source,
                &format!("inputSample{side} -= {tap}[allpasstemp]*0.5;"),
                1,
                &format!(
                    "static Fraction lag{tap}; const auto age{tap}=lag{tap}.read({tap}[allpasstemp],{age}); inputSample{side} -= age{tap}*.5;"
                ),
            )?;
            replace(
                name,
                source,
                &format!("inputSample{side} += ({tap}[{bank}x]);"),
                1,
                &format!("inputSample{side} += age{tap};"),
            )?;
        }
    }
    Ok(())
}

fn cascade(name: &str, source: &mut String) -> io::Result<()> {
    let begin = "double overshootL = 0.0;";
    let end = "inputSampleR *= history[6].ceiling;";
    check_occurrences(name, source, begin, 1)?;
    check_occurrences(name, source, end, 1)?;
    let a = source.find(begin).expect("checked marker");
    let b = source.find(end).expect("checked marker") + end.len();
    if b <= a {
        return Err(source_changed(name, "reversed clip cascade markers"));
    }
    // Keep the source's six stages, including the original float
    // and double arithmetic. Only their sampling instants change.
    let code = format!(
        r"
    struct ClipPhase {{
        double lastSampleL[6], lastSampleR[6];
        bool wasPosClipL[6], wasNegClipL[6], wasPosClipR[6], wasNegClipR[6];
        Controls history[7]; double delayL[6], delayR[6];
    }};
    struct Step {{
        int mode, stages;
        double gain, ceiling, l, r;
        int depth() const {{return mode == 3 ? 0 : stages;}}
    }};
    static Step raw[16] = {{}};
    static ClipPhase slots[75] = {{}};
    static size_t tick = 0;
    static std::array<double,2> pending{{}};
    for (int i=0;i<15;++i) raw[i]=raw[i+1];
    raw[15]={{mode,stageSetting,inputGain,ceiling,inputSampleL,inputSampleR}};
    const double ratio=getSampleRate()/44100.;
    int phases=1,steps=1;
    double error=1.e6;
    for(int q=1;q<=17;++q) {{
        int p=int(round(q*ratio));
        double diff=fabs(double(p)/q-ratio);
        if(diff<error) {{phases=p;steps=q;error=diff;}}
        if(diff<ratio*.001) break;
    }}
    Step held=raw[steps==1?15:7];
    bool interpolate=true;
    for(auto &f:raw) if(f.depth()!=held.depth()) interpolate=false;
    int receive=(6*phases)%steps;
    std::array<double,2> result{{}};
    for(int step=0;step<steps;++step) {{
        double inputSampleL=held.l, inputSampleR=held.r;
        if(step && interpolate) {{
            inputSampleL=inputSampleR=0.;
            const double t=7.+double(step)/steps;
            for(int i=0;i<16;++i) {{
                double c=1.;
                for(int j=0;j<16;++j) if(j!=i) c*=(t-j)/(i-j);
                inputSampleL+=c*raw[i].l;
                inputSampleR+=c*raw[i].r;
            }}
        }}
        auto& [lastSampleL,lastSampleR,wasPosClipL,wasNegClipL,wasPosClipR,wasNegClipR,
               history,delayL,delayR]=slots[tick++ % phases];
        double intermediateL[2][6]={{}}, intermediateR[2][6]={{}};
        int mode=held.mode, stageSetting=held.stages, spacing=1;
        double inputGain=held.gain, ceiling=held.ceiling;
        {}
        if(step==receive) result={{inputSampleL,inputSampleR}};
    }}
    if(receive) std::swap(result,pending);
    inputSampleL=result[0];
    inputSampleR=result[1];",
        &source[a..b]
    );
    source.replace_range(a..b, &code);
    Ok(())
}
