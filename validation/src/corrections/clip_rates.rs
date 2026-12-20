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
            for side in ["pos", "neg"] {
                for ch in ["L", "R"] {
                    replace(
                        name,
                        source,
                        &format!(
                            "inputSample{ch} = (lastSample{ch} * voicing) + ({side}Threshold * inverseHardness);"
                        ),
                        1,
                        &format!(
                            "inputSample{ch} = roundCorner(lastSample{ch},{side}Threshold,{side}Target{ch});"
                        ),
                    )?;
                    replace(
                        name,
                        source,
                        &format!("{side}Target{ch} = inputSample{ch};"),
                        1,
                        "",
                    )?;
                }
            }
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
        "ADClip7" => adclip7(name, source),
        "ADClip8" => cascade(name, source),
        "ADClip9" => adclip9(name, source),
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
    check_occurrences(name, source, end, 1)?;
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
    let current = name == "OneCornerClip";
    let retarget = if name == "OneCornerClip" {
        "auto rearm=[](double x,double previous,double &target){
            if (x==previous) return;
            if (target==previous) {target=x;return;}
            const double t=fmin(1.,fabs(x-previous)*16383.);
            const double mix=t*t*(3.-2.*t);
            target=target*(1.-mix)+x*mix;
        };
        rearm(posThreshold,prevPos,posTargetL); rearm(posThreshold,prevPos,posTargetR);
        rearm(negThreshold,prevNeg,negTargetL); rearm(negThreshold,prevNeg,negTargetR);
        prevPos=posThreshold; prevNeg=negThreshold;
        auto roundCorner=[&](double previous,double threshold,double &target){
            const double drive=fmax(inverseHardness,fabs(threshold));
            if (drive<1./50000.) {
                const double depth=1.-drive/(1./50000.);
                previous=fabs(previous)<1e-30 ? 0. : previous*(1.-depth*depth/128.);
            }
            const double result=previous*voicing+threshold*inverseHardness;
            target=result;
            if (previous*threshold<=0. && threshold!=0.) {
                const double keep=consoleEngagement(inverseHardness);
                if (keep<1.) target=threshold+(result-threshold)*keep;
            }
            return result;
        };"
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
    using Pair = std::array<double, 2>;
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
        return {{inputSampleL, inputSampleR}};
    }};
    auto result = advance(channel.phases[channel.tick % frames]);
    if (period != frames) {{
        const auto candidate = advance(channel.shorter[channel.tick % (frames - 1)]);
        auto& delayed = channel.delayed;
        if ({current}) delayed = candidate;
        for (size_t j = 0; j < 2; ++j) {{
            if (delayed[j] != result[j])
                result[j] += (frames - period) * (delayed[j] - result[j]);
        }}
        delayed = candidate;
    }}
    ++channel.tick;
    inputSampleL = result[0];
    {store}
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

fn adclip7(name: &str, source: &mut String) -> io::Result<()> {
    for offset in ["offsetL1", "offsetH1"] {
        replace(name, source, &format!("{offset} *= overallscale;"), 1, "")?;
    }
    // Keep the source tap indices, converting each independently to
    // a physical age instead of rounding the base and spacing separately.
    replace(
        name,
        source,
        "if (gcount < 0 || gcount >= 11020) {gcount = 11019;}",
        1,
        "",
    )?;
    replace(name, source, "count = gcount;", 1, "count = 0;")?;
    replace(name, source, "gcount--;", 1, "")?;
    for ch in ["L", "R"] {
        replace(name, source, &format!("b{ch}[count+11020] = "), 1, "")?;
        replace(
            name,
            source,
            &format!("inputSample{ch} += (lows{ch} *"),
            1,
            &format!("inputSample{ch} += (lows{ch} * consoleEngagement(C) *"),
        )?;
    }
    let a = super::unique_offset(name, source, "if (inputGain != 1.0)")?;
    let b = super::unique_offset(name, source, "switch (mode)")?;
    let c = super::unique_offset(name, source, "//final iron bar")?;
    let code = format!(
        r"struct Phase {{
            double lastSampleL=0.,lastSampleR=0.,refclipL=.99,refclipR=.99,lowsL=0.,lowsR=0.;
            double iirLowsAL=0.,iirLowsAR=0.,iirLowsBL=0.,iirLowsBR=0.;
        }};
        struct Taps {{
            float data[20000]{{}}; size_t pos=0; double factor;
            float& operator[](int age) {{
                const size_t n=size_t(round(age*factor));
                return data[(pos+20000-n)%20000];
            }}
        }};
        static Taps bL,bR;
        static Phase visits[13];
        static size_t visit=0;
        static MenuFade fade;
        static ClipClock clock(getSampleRate(),false,13);
        clock.record(inputSampleL,inputSampleR);
        bL.factor=bR.factor=(getSampleRate()/44100.)*clock.steps;
        for(int k=0;k<clock.steps;++k) {{
            auto& [lastSampleL,lastSampleR,refclipL,refclipR,lowsL,lowsR,
                   iirLowsAL,iirLowsAR,iirLowsBL,iirLowsBR]=visits[visit++%clock.phases];
            bL.pos=bR.pos=visit%20000;
            inputSampleL=clock.values[k][0];inputSampleR=clock.values[k][1];
            highsL=highsR=0.;
            {}
            if(k+1==clock.steps) {{
                const double l=inputSampleL,r=inputSampleR;
                auto out=fade.render(mode,getSampleRate(),[&](int mode)->MenuFade::Frame {{
                    double inputSampleL=l,inputSampleR=r;
                    {}
                    return {{inputSampleL,inputSampleR}};
                }});
                inputSampleL=out[0];inputSampleR=out[1];
            }}
        }}
        ",
        &source[a..b],
        &source[b..c]
    );
    source.replace_range(a..c, &code);
    Ok(())
}

fn adclip9(name: &str, source: &mut String) -> io::Result<()> {
    replace(
        name,
        source,
        "static double previousDrive = drive;",
        1,
        "if(!previousDrive) previousDrive=drive;",
    )?;
    let begin = "switch (mode)";
    let end = "//this is our output mode switch";
    check_occurrences(name, source, begin, 2)?;
    check_occurrences(name, source, end, 2)?;
    let a = source.find(begin).expect("checked marker");
    let b = source.rfind(end).expect("checked marker");
    let route = source.rfind(begin).expect("checked marker");
    let code = format!(
        r"struct Phase {{
            double lastSampleL,lastSampleR;
            bool wasPosClipL,wasNegClipL,wasPosClipR,wasNegClipR;
            double lastDryL,lastDryR,previousDrive;
        }};
        struct Record {{double l,r,dryL,dryR,drive;}};
        struct Bank {{Phase phases[75];size_t tick;Record pending;}};
        static Bank banks[2]={{}};
        static ClipClock clock(getSampleRate());
        static MenuFade fade;
        fade.prepare(mode,getSampleRate(),banks);
        clock.record(inputSampleL,inputSampleR);
        auto run=[&](int mode,Bank& bank) {{
            Record output{{}};
            for(int k=0;k<clock.steps;++k) {{
                auto& [lastSampleL,lastSampleR,wasPosClipL,wasNegClipL,wasPosClipR,wasNegClipR,
                       lastDryL,lastDryR,previousDrive]=bank.phases[bank.tick++ % clock.phases];
                double inputSampleL=clock.values[k][0],inputSampleR=clock.values[k][1];
                const int spacing=1;
                double intermediateL[2]={{}},intermediateR[2]={{}},slewL[3]={{}},slewR[3]={{}};
                {}
                if(k==(clock.phases-1)%clock.steps) output={{inputSampleL,inputSampleR,overshootL,overshootR,delayedGain}};
            }}
            if(clock.pad) std::swap(bank.pending,output);
            auto [inputSampleL,inputSampleR,overshootL,overshootR,delayedGain]=output;
            if(delayedGain==0.) return MenuFade::Frame{{}};
            {}
            return MenuFade::Frame{{inputSampleL,inputSampleR}};
        }};
        auto output=run(fade.from,banks[0]);
        if(fade.from!=fade.to) output=fade.blend(output,run(fade.to,banks[1]));
        inputSampleL=output[0];inputSampleR=output[1];
        ",
        &source[a..route],
        &source[route..b]
    );
    source.replace_range(a..b, &code);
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
    static ClipClock clock(getSampleRate(),true);
    int phases=clock.phases, steps=clock.steps;
    int lag=(6*phases+steps-1)/steps+(steps==1?0:8);
    struct Bank {{Step raw[16];ClipPhase slots[75];size_t tick;MenuFade::Frame pending;}};
    static Bank banks[2]={{}};
    static MenuFade fade;
    static int main=0, drain=0, cursor=0;
    static double levels[40]={{}};
    int last=fade.from;
    fade.advance(mode,getSampleRate());
    if(last>=0 && last!=fade.from) main=1-main;
    if(fade.from!=fade.to) {{
        if(!drain) banks[1-main]=banks[main];
        drain=lag;
    }}
    double weight=levels[cursor];
    levels[cursor]=main ? 1.-fade.mix : fade.mix;
    cursor=(cursor+1)%lag;
    auto run=[&](int selection,Bank& bank) {{
    auto& [raw,slots,tick,pending]=bank;
    for (int i=0;i<15;++i) raw[i]=raw[i+1];
    int depth=std::max(1,selection-2);
    double gain=1.+(pow(10.,A*18./20.)-1.)/depth;
    raw[15]={{selection,depth,gain,ceiling,inputSampleL,inputSampleR}};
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
            double total=0.;
            double angle=M_PI*2600./getSampleRate();
            for(int i=0;i<16;++i) {{
                double c=1.;
                for(int j=0;j<16;++j) if(j!=i) c*=sin(angle*(t-j))/sin(angle*(i-j));
                total+=c;
                inputSampleL+=c*raw[i].l;
                inputSampleR+=c*raw[i].r;
            }}
            inputSampleL/=total;
            inputSampleR/=total;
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
    return result;
    }};
    auto result=run(fade.from,banks[main]);
    if(drain) {{
        auto other=run(fade.to,banks[1-main]);
        if(main) weight=1.-weight;
        for(int ch:{{0,1}}) result[ch]=result[ch]*(1.-weight)+other[ch]*weight;
        if(fade.from==fade.to) --drain;
    }}
    inputSampleL=result[0];
    inputSampleR=result[1];",
        &source[a..b]
    );
    source.replace_range(a..b, &code);
    Ok(())
}
