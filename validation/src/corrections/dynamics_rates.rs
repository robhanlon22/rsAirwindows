//! Calibrate the standalone envelope and derivative paths against the
//! original responses at their design rates, independently in each precision method.
use super::{replace, unique_offset};
use std::{fmt::Write as _, io};

pub(super) fn applies(name: &str) -> bool {
    matches!(
        name,
        "BeziComp"
            | "BeziCompMono"
            | "Compresaturator"
            | "PurestSquish"
            | "Podcast"
            | "Desk"
            | "Desk4"
            | "TubeDesk"
            | "TransDesk"
            | "PowerSag"
            | "PowerSag2"
            | "Recurve"
            | "curve"
            | "curvemono"
            | "Pop3"
            | "Pop3Mono"
            | "ButterComp"
            | "ButterComp2"
            | "Point"
            | "Pressure6"
            | "Pressure6Mono"
            | "Pyewacket"
            | "PyewacketMono"
            | "Thunder"
            | "PodcastDeluxe"
            | "Slew4"
            | "SlewSonic"
            | "Slew"
            | "Sinew"
            | "GuitarConditioner"
            | "UnBox"
            | "Bite"
            | "Dynamics"
            | "DynamicsMono"
            | "DigitalBlack"
            | "ContentHideD"
            | "Swell"
            | "SoftGate"
            | "SoftGateMono"
            | "Dynamics2"
            | "Dynamics2Mono"
            | "Dynamics3"
            | "Dynamics3Mono"
            | "Dynamics4"
            | "Dynamics4Mono"
    )
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    match name {
        "BeziComp" | "BeziCompMono" => bezi(name, source)?,
        "Compresaturator" => compresaturator(name, source)?,
        "PurestSquish" => squish(name, source)?,
        "Podcast" => replace(
            name,
            source,
            "5. / getSampleRate()",
            10,
            "-expm1(log1p(-5./44100.)*44100./getSampleRate())",
        )?,
        "Desk" | "Desk4" | "TubeDesk" | "TransDesk" => desk(name, source)?,
        "PowerSag" => supply(name, source)?,
        "PowerSag2" => supply_two(source)?,
        "curve" | "curvemono" | "Recurve" => {
            let rate = if name == "curvemono" {
                "GetSampleRate()"
            } else {
                "getSampleRate()"
            };
            let ch = if name == "curvemono" { "" } else { "L" };
            let marker = format!("inputSample{ch} *= gain;");
            replace(
                name,
                source,
                &marker,
                1,
                &format!(
                    "const double before=gain;
                    recover_gain.step=44100./{rate}; {marker}"
                ),
            )?;
            replace(
                name,
                source,
                "recover_gain.update(",
                1,
                "if(gain>1./128.&&recover_gain.step!=1.)
                    gain=before+(gain-before)*recover_gain.step; recover_gain.update(",
            )?;
        }
        "Pop3" | "Pop3Mono" => {
            replace(name, source, "*overallscale);", 3, ");")?;
            let marker = if name == "Pop3" {
                "while (--sampleFrames >= 0)"
            } else {
                "while (nSampleFrames-- > 0)"
            };
            replace(
                name,
                source,
                marker,
                1,
                &format!(
                    "if(overallscale!=1.) {{
                for(double *p:{{&compAttack,&compRelease,&gateRelease}})
                    *p=-expm1(log1p(-*p)/overallscale);
            }} {marker}"
                ),
            )?;
        }
        "ButterComp" | "ButterComp2" => {
            for (ch, input) in [('L', "in1"), ('R', "in2")] {
                let marker = format!("if (inputSample{ch} > 0)");
                let gain = |polarity| {
                    if name == "ButterComp2" {
                        format!("(flip ? controlA{polarity}{ch} : controlB{polarity}{ch})")
                    } else {
                        format!("controlA{polarity}{ch}")
                    }
                };
                replace(
                    name,
                    source,
                    &marker,
                    1,
                    &format!(
                        "static uint64_t quiet{ch}=0;
                     quiet{ch}=fabs(*{input})<1.18e-23 ? quiet{ch}+1 : 0;
                     if (A==0.) {{
                         for (double *value : {{&targetpos{ch}, &targetneg{ch}, &{pos}, &{neg}}}) {{
                             const double diff=*value-1.;
                             *value=fabs(diff)<1.e-12 ? 1. : 1.+diff*pow(127./128.,1./overallscale);
                         }}
                     }} else if (quiet{ch}>uint64_t(2048*overallscale)) {{
                         {pos}={pos}*divisor+fmin(1.,calcpos{ch})*remainder;
                         {neg}={neg}*divisor+fmin(1.,calcneg{ch})*remainder;
                     }} else {marker}",
                        pos = gain("pos"),
                        neg = gain("neg")
                    ),
                )?;
            }
            if name == "ButterComp" {
                return Ok(());
            }
            for ch in ['L', 'R'] {
                replace(
                    name,
                    source,
                    &format!("lastOutput{ch} = inputSample{ch};"),
                    1,
                    &format!(
                        "static TimedHistory previous{ch};
                        lastOutput{ch}=previous{ch}.push(inputSample{ch},overallscale-1.);"
                    ),
                )?;
            }
        }
        "Point" => {
            replace(name, source, "nibDiv /= overallscale;", 1, "")?;
            let marker = "inputSampleL *= gaintrim;";
            replace(
                name,
                source,
                marker,
                1,
                &format!(
                    "static std::array<double,4> detector[9]={{}};
                 static double previous=0.;
                 static unsigned cursor=0;
                 const double amount=B*2.-1., lag=overallscale*2.;
                 if(previous!=0. && previous!=amount) {{
                     const double keep=fmax(0.,amount/previous);
                     if(keep<1.) for(auto& p:detector) {{
                         p[1]=p[0]+(p[1]-p[0])*keep;
                         p[3]=p[2]+(p[3]-p[2])*keep;
                     }}
                 }}
                 previous=amount;
                 const unsigned age=unsigned(lag);
                 auto p=detector[(cursor+9-age)%9], q=detector[(cursor+8-age)%9];
                 for(int i=0;i<4;++i)p[i]+=(q[i]-p[i])*(lag-age);
                 nibAL=nibBL=p[0]; nobAL=nobBL=p[1];
                 nibAR=nibBR=p[2]; nobAR=nobBR=p[3];
                 {marker}"
                ),
            )?;
            let marker = "fpFlip = !fpFlip;";
            replace(
                name,
                source,
                marker,
                1,
                &format!(
                    "detector[cursor]={{fpFlip?nibAL:nibBL, fpFlip?nobAL:nobBL,
                  fpFlip?nibAR:nibBR, fpFlip?nobAR:nobBR}};
                 cursor=(cursor+1)%9;
                 {marker}"
                ),
            )?;
        }
        "Thunder" => replace(
            name,
            source,
            "(0.01/EQ)+1.0",
            1,
            "(0.01/(0.0275/44100.*32000.))+1.",
        )?,
        "Pressure6" | "Pressure6Mono" => pressure6(name, source)?,
        "Pyewacket" | "PyewacketMono" => rectifier(name, source)?,
        "PodcastDeluxe" => podcast_deluxe(name, source)?,
        "Slew4" => slew4(source)?,
        "SlewSonic" => {
            for ch in ['L', 'R'] {
                let sample = format!("inputSample{ch}");
                let positive = format!("if ({sample} > 1.0) {sample} = 1.0;");
                let before = format!(
                    "static double prior{ch}=0.;
                    const double headroom{ch}=M_PI/4.+(1.-M_PI/4.)/
                        (1.+3.75*prior{ch}+1.25*prior{ch}*prior{ch});
                    prior{ch}=aWet>0.?fmax(fabs({sample})-1., prior{ch}*exp(-1./24.)):0.;
                    if(prior{ch}<std::numeric_limits<double>::epsilon())prior{ch}=0.;
                    {positive}"
                );
                replace(name, source, &positive, 1, &before)?;
                replace(
                    name,
                    source,
                    &format!("if ({sample} < -1.0) {sample} = -1.0;"),
                    1,
                    &format!(
                        "if ({sample} < -1.0) {sample} = -1.0;
                    {sample}*=1.-aWet*(1.-headroom{ch});"
                    ),
                )?;
            }
        }
        "Slew" | "Sinew" | "GuitarConditioner" => crossings(name, source)?,
        "UnBox" => unbox(source)?,
        "Bite" => bite(source)?,
        "Dynamics" | "DynamicsMono" | "DigitalBlack" => zero_crossing(name, source)?,
        "ContentHideD" => content_hide(name, source)?,
        "Swell" => swell(name, source)?,
        "SoftGate" | "SoftGateMono" => soft_gate(name, source)?,
        "Dynamics2" | "Dynamics2Mono" => {
            replace(name, source, " / overallscale;", 2, ";")?;
            replace(
                name,
                source,
                "(0.25/overallscale)",
                1,
                "(1.-pow(0.75,1./overallscale))",
            )?;
            replace(
                name,
                source,
                "bezRez = fmin(fmax(bezRez,0.0001),1.0);",
                1,
                "const double gateLoss=fmax(sloRez*sloRez,0.00001)/overallscale;
               bezRez=fmin(fmax(bezRez,0.0001),1.)/overallscale;
               sloRez/=overallscale;",
            )?;
            replace(
                name,
                source,
                "fmax(sloRez*sloRez,0.00001/overallscale)",
                1,
                "gateLoss",
            )?;
        }
        "Dynamics3" | "Dynamics3Mono" | "Dynamics4" | "Dynamics4Mono" => {
            replace(name, source, "4.0)/overallscale,0.000", 2, "4.0),0.000")?;
            let divisor = "(2.0/pow(overallscale,0.5-((overallscale-1.0)*0.0375)))";
            replace(name, source, divisor, 2, "2.")?;
            let division = "bezRez = 0.99999999 / stepped;";
            replace(
                name,
                source,
                division,
                1,
                &format!("stepped = int(round(stepped*overallscale)); {division}"),
            )?;
            replace(
                name,
                source,
                "sloRez /= 2.;",
                1,
                "sloRez /= 2.*overallscale;",
            )?;
            if name.starts_with("Dynamics4") {
                original_peak(name, source)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn original_peak(name: &str, source: &mut String) -> io::Result<()> {
    let mono = name.ends_with("Mono");
    let prefix = if mono { "UInt32" } else { "VstInt32" };
    let start = unique_offset(name, source, &format!("{prefix} nPrescanFrames ="))?;
    let last = "//this is the prescan for Dynamics4";
    let end = unique_offset(name, source, last)? + last.len();
    source.replace_range(start..end, "");
    let peak = if mono {
        "fabs(inputSampleL)"
    } else {
        "fmax(fabs(inputSampleL),fabs(inputSampleR))"
    };
    let marker = "//begin Trim";
    let index = if mono {
        "static const auto* originalKernel=this;const int dChannel=int(this!=originalKernel);"
    } else {
        "constexpr int dChannel=0;"
    };
    replace(
        name,
        source,
        marker,
        1,
        &format!("double highestSample={peak}; {index}"),
    )?;
    for side in if mono { "A" } else { "AB" }.chars() {
        let first = format!("bip[bip_dv{side}A] = bip_delta");
        let last = "(fabs(bip_dvE)*0.0206));";
        let i = unique_offset(name, source, &first)?;
        let end = i
            + source[i..]
                .find(last)
                .ok_or_else(|| super::source_changed(name, last))?
            + last.len();
        let x = if side == 'A' {
            "inputSampleL"
        } else {
            "inputSampleR"
        };
        source.replace_range(i..end,&format!("static TimedCompensation shape{side}[2]; {x}=shape{side}[dChannel].apply(bip_delta,{x},overallscale);"));
    }
    Ok(())
}

fn zero_crossing(name: &str, source: &mut String) -> io::Result<()> {
    let mono = name.ends_with("Mono");
    if name != "DigitalBlack" {
        replace(
            name,
            source,
            "double release = 0.028331119964586;",
            1,
            "double release = 0.028331119964586/overallscale;",
        )?;
        replace(
            name,
            source,
            "double absmax = 220.9;",
            1,
            "double absmax = 220.;",
        )?;
        replace(
            name,
            source,
            "divisor /= overallscale;",
            1,
            "if (overallscale!=1.) divisor=-expm1(log1p(-divisor)/overallscale);",
        )?;
    }
    let gate = match name {
        "DigitalBlack" => "if (inputSampleL > 0) {",
        "Dynamics" => "if (drySampleL > 0.0)",
        _ => "if (drySample > 0.0)",
    };
    let loop_body = unique_offset(name, source, gate)?;
    let decl = if mono {
        "static const auto* originalKernel=this;
        static double ages[2]={};
        double& ZeroCross=ages[int(this!=originalKernel)];"
    } else {
        "static double ZeroCrossL=0., ZeroCrossR=0.;"
    };
    source.insert_str(loop_body, decl);
    for ch in if mono { &[""][..] } else { &["L", "R"][..] } {
        replace(
            name,
            source,
            &format!("ZeroCross{ch} += 1;"),
            1,
            &format!("ZeroCross{ch} += 1./overallscale;"),
        )?;
    }
    Ok(())
}

fn content_hide(name: &str, source: &mut String) -> io::Result<()> {
    replace(
        name,
        source,
        "demotimer -= (1.0/overallscale);",
        1,
        "static double sample=0.,ticks=0.;
        double position=sample++*44100.;
        bool tick=position>=ticks*getSampleRate();
        if (tick) {++ticks;demotimer-=1.;}
        const double timer=demotimer-(position-(ticks-1.)*getSampleRate())/getSampleRate();",
    )?;
    for marker in [
        "if (demotimer < 441.0) duck = 1.0 - (demotimer/441.0);",
        "if (demotimer > 44100.0) duck = ((demotimer-44100.0)/441.0);",
    ] {
        replace(
            name,
            source,
            marker,
            1,
            &marker.replace("demotimer", "timer"),
        )?;
    }
    let shift = "fpd ^= fpd << 13; fpd ^= fpd >> 17; fpd ^= fpd << 5;";
    replace(name, source, shift, 1, &format!("if(tick){{{shift}}}"))
}

fn swell(name: &str, source: &mut String) -> io::Result<()> {
    replace(name, source, ")/overallscale;", 2, ");")?;
    let start = "if (fabs(inputSampleL) > thresholdOn";
    replace(name,source,start,1,&format!("static AlignedDetector<3> detector;
      static std::vector<std::array<double,5>> rates;
      rates.push_back({{thresholdOn,thresholdOff,speedOn,speedOff,wet}});
      if (detector.tick(inputSampleL,inputSampleR,getSampleRate())){{
          const int lag=getSampleRate()==44100.?0:int(ceil(24.*getSampleRate()/44100.))+(detector.mix>0.);
          const auto [thresholdOn,thresholdOff,speedOn,speedOff,wet]=rates.at(rates.size()-1-lag);
          {start}"))?;
    replace(name, source, "inputSampleL *= swellL;", 1, "")?;
    replace(
        name,
        source,
        "inputSampleR *= swellR;",
        1,
        "detector.record({swellL,swellR,wet});
       }
       const auto [leftGain,rightGain,wet]=detector.aligned(drySampleL,drySampleR,getSampleRate());
       inputSampleL=drySampleL*leftGain;
       inputSampleR=drySampleR*rightGain;",
    )
}

fn soft_gate(name: &str, source: &mut String) -> io::Result<()> {
    let mono = name.ends_with("Mono");
    let (rate, index, left, right) = if mono {
        (
            "GetSampleRate()",
            "static const auto* first=this;const int channel=(this!=first); double paired=0.;",
            "inputSample",
            "paired",
        )
    } else {
        (
            "getSampleRate()",
            "constexpr int channel=0;",
            "inputSampleL",
            "inputSampleR",
        )
    };
    replace(name, source, "recovery /= overallscale;", 1, "")?;
    for side in if mono { "L" } else { "LR" }.chars() {
        let update = format!(
            "stored{side}[0] = releaseClosedGate(stored{side}[1] + (diff{side} * gate), gate);"
        );
        replace(
            name,
            source,
            &update,
            1,
            &format!(
                "if(gate>=.00002) {{ {update} }}
            else {{
                double state=stored{side}[1];
                PoleDelay pole(state,stored{side}[0],gate,44100.);
                stored{side}[0]=state*(1.-gate)+stored{side}[0]*gate;
            }}"
            ),
        )?;
    }
    let start = "storedL[1] = storedL[0];";
    replace(
        name,
        source,
        start,
        1,
        &format!(
            r"
        {index}
        static AlignedDetector<1,true> gates[2];
        auto& detector=gates[channel];
        detector.settings.push_back({{threshold,recovery,baseline}});
        if(detector.tick({left},{right},{rate})) {{
            const auto [threshold,recovery,baseline]=detector.at({rate});
            const double invrec=1.-recovery;
            {start}"
        ),
    )?;
    let mut host = String::new();
    for (i, x) in [left, right]
        .iter()
        .take(if mono { 1 } else { 2 })
        .enumerate()
    {
        write!(
            host,
            r"
            {{
                double& memory=state[channel][{i}];
                if(level>=1.) memory={x};
                else {{
                    PoleDelay pole(memory,{x},level,{rate});
                    memory=memory*(1.-level)+{x}*level;
                    {x}={x}*level+memory*(1.-level);
                }}
            }}"
        )
        .expect("writing a string cannot fail");
    }
    let output = "if (gate < 1)";
    replace(
        name,
        source,
        output,
        1,
        &format!(
            r"
            detector.record({{fmin(1.,gate)}});
        }}
        if({rate}!=44100.) {{
            const auto [level]=detector.aligned({left},{right},{rate});
            static double state[2][2]={{}};
            {host}
        }} else {output}"
        ),
    )
}

fn bite(source: &mut String) -> io::Result<()> {
    let name = "Bite";
    replace(
        name,
        source,
        "overallscale *= getSampleRate();",
        1,
        "overallscale*=44100.;
        const double scale=getSampleRate()/44100.;",
    )?;
    for ch in ['L', 'R'] {
        let start = format!("midA = sampleA{ch} - sampleE{ch};");
        let mut taps = format!(
            "static TimedHistory history{ch};
            history{ch}.data.push_back(sampleA{ch});\n"
        );
        for (i, id) in ('A'..='I').enumerate() {
            writeln!(
                taps,
                "sample{id}{ch}=history{ch}.read(ceil(4.*scale)+({i}.-4.)*scale);"
            )
            .expect("write to string");
        }
        replace(name, source, &start, 1, &format!("{taps}{start}"))?;
    }
    Ok(())
}

fn unbox(source: &mut String) -> io::Result<()> {
    let name = "UnBox";
    replace(
        name,
        source,
        "(unbox*0.00052)/overallscale",
        1,
        "(unbox*0.00052)",
    )?;
    for ch in ['L', 'R'] {
        for (stage, x, n) in [
            ('a', "inputSample", 5),
            ('b', "inputSample", 5),
            ('c', "accumulatorSample", 10),
        ] {
            let buf = format!("{stage}{ch}");
            let marker = format!("{buf}[0] = {x}{ch};");
            replace(name,source,&marker,1,&format!("{marker} static TimedHistory h{buf};
                 h{buf}.data.push_back({buf}[0]); for(int i=1;i<{n};++i){buf}[i]=h{buf}.read(i*overallscale);"))?;
        }
        for stage in ['A', 'B'] {
            let state = format!("iirSample{stage}{ch}");
            let a = format!("accumulatorSample{ch}");
            let start = format!("{state} = ({state} * (1 - iirAmount))");
            replace(
                name,
                source,
                &start,
                1,
                &format!("{{ PoleDelay pole({state},{a},iirAmount,getSampleRate()); {start}"),
            )?;
            let end = format!("{a} -= {state};");
            replace(name, source, &end, 1, &format!("{end} }}"))?;
        }
    }
    Ok(())
}

fn crossings(name: &str, source: &mut String) -> io::Result<()> {
    // Retain each processor's threshold law, history and output
    // handling. Split only a velocity reversal within one interval.
    for ch in ['L', 'R'] {
        if name == "Sinew" {
            let marker = format!("inputSample{ch} = lastSinew{ch} = temp;");
            replace(
                name,
                source,
                &marker,
                1,
                &format!(
                    "static double start{ch}=0.; temp=crossing(start{ch},inputSample{ch},lastSinew{ch},sinew,temp); {marker}"
                ),
            )?;
            continue;
        }
        for (lane, value, bound) in if name == "Slew" {
            &[("", "outputSample", "threshold")][..]
        } else {
            &[("T", "treble", "threshTreble"), ("B", "bass", "threshBass")][..]
        } {
            let marker = format!("lastSample{lane}{ch} = {value}{ch};");
            replace(
                name,
                source,
                &marker,
                1,
                &format!(
                    "static double start{lane}{ch}=0.; {value}{ch}=crossing(start{lane}{ch},inputSample{ch},lastSample{lane}{ch},{bound},{value}{ch}); {marker}"
                ),
            )?;
        }
    }
    Ok(())
}

fn slew4(source: &mut String) -> io::Result<()> {
    let name = "Slew4";
    replace(
        name,
        source,
        "*8.0*overallscale;",
        1,
        "*8.;
        const double decay=pow(0.9,1./overallscale);
        const double lookahead=ceil(2.*overallscale);",
    )?;
    for ch in ['L', 'R'] {
        let level = format!("sustainSlew{ch}");
        let mark = format!(
            "{level} += fabs((inputSample{ch}-secondSample{ch})-(secondSample{ch}-thirdSample{ch}));"
        );
        replace(
            name,
            source,
            &mark,
            1,
            &format!(
                "
            static TimedHistory input{ch}, windows{ch}[10];
            const double delayed{ch}=input{ch}.push(inputSample{ch},lookahead);
            static double previous{ch}=0.;
            const double recent{ch}=input{ch}.averageTap(1,getSampleRate(),true);
            const double older{ch}=input{ch}.averageTap(2,getSampleRate(),true);
            const double curvature{ch}=fabs((inputSample{ch}-recent{ch})-(recent{ch}-older{ch}));
            const double fraction{ch}=lookahead-2.*overallscale;
            const double diff{ch}=curvature{ch}*(1.-fraction{ch})+previous{ch}*fraction{ch};
            previous{ch}=curvature{ch};
            {level}=overallscale==1.?({level}+diff{ch})*.9:
                {level}*decay+9.*(1.-decay)*diff{ch};
            auto store{ch}=[&](int stage,int width) {{
                auto &history=windows{ch}[stage];
                history.data.push_back(inputSample{ch});
                for(int i=0;i<width;++i)
                    slew{ch}[(slewCount+width-i)%width][stage]=history.averageTap(i,getSampleRate(),true);
            }};"
            ),
        )?;
        replace(
            name,
            source,
            &format!(
                "{level} = {level} < std::numeric_limits<double>::min() / 0.9 ? 0.0 : {level} * 0.9; inputSample{ch} = thirdSample{ch};"
            ),
            1,
            &format!(
                "if({level}<std::numeric_limits<double>::min()){level}=0.;
                inputSample{ch}=delayed{ch};"
            ),
        )?;
        // Preserve the original full, partial and warm-only branches,
        // their distinct gains and summation order.
        for width in (2..=20).step_by(2) {
            for (index, n) in [('y', 2), ('z', 1)] {
                replace(
                    name,
                    source,
                    &format!("slew{ch}[slewCount%{width}][{index}] = inputSample{ch};"),
                    n,
                    &format!("store{ch}({index},{width});"),
                )?;
            }
        }
    }
    Ok(())
}

fn bezi(name: &str, source: &mut String) -> io::Result<()> {
    let mono = name == "BeziCompMono";
    let (rate, channel) = if mono {
        (
            "GetSampleRate()",
            "static const auto* first=this; const int ch=this!=first; double inputSampleR=0.;",
        )
    } else {
        ("getSampleRate()", "constexpr int ch=0;")
    };
    replace(
        name,
        source,
        ")/overallscale; if (bezRez > 1.0)",
        1,
        "); if (bezRez > 1.0)",
    )?;
    let start = unique_offset(name, source, "double drySampleL = inputSampleL;")?;
    let end = unique_offset(name, source, "//begin ClipOnly2 stereo")?;
    let body = &source[start..end];
    let projection = format!(
        r"
        {channel}
        using Bank=ParallelCorrection<4>;
        static Bank pair[2]={{Bank({rate}),Bank({rate})}};
        Bank& bank=pair[ch];
        bank.origin=bank.half;
        static std::vector<Bank::Frame> audio[2];
        static std::vector<double> levels[2];
        if(bank.capture(inputSampleL,inputSampleR,{{inputSampleL,inputSampleR}},
                        {{bezCThresh,bezMakeUp,bezRez,wet}})) {{
            const auto [bezCThresh,bezMakeUp,bezRez,wet]=bank.controls;
            audio[ch].push_back({{inputSampleL,inputSampleR}});
            {body}
            bank.wet.push_back({{inputSampleL,inputSampleR}});
            double level=(1.-fmin(CBAL*bezCThresh,1.))*bezMakeUp;
            if(wet<1.) level=level*wet+(1.-wet);
            levels[ch].push_back(level);
        }}
        double dl,dr;
        bank.output(inputSampleL,inputSampleR,dl,dr);
        if(bank.half) {{
            double age=(bank.half*44100.-bank.phase)/{rate};
            int tick=int(levels[ch].size())-1-int(age);
            if(!levels[ch].empty()) {{
                tick=std::max(0,tick);
                double a=levels[ch][tick], b=tick?levels[ch][tick-1]:a;
                double gain=a+(b-a)*(age-int(age));
                auto program=Bank::at(audio[ch],50,1.,age);
                inputSampleL+=gain*(dl-program[0]);
                inputSampleR+=gain*(dr-program[1]);
            }}
        }}
        "
    );
    source.replace_range(start..end, &projection);
    super::clip_rates::clip_only2(name, source, mono)
}

fn pressure6(name: &str, source: &mut String) -> io::Result<()> {
    replace(name, source, "+92.0)*overallscale;", 1, "+92.0);")?;
    let marker = "if (fabs(inputSample) > threshold)";
    replace(
        name,
        source,
        marker,
        1,
        &format!("const double beforeComp=muComp,beforeSpeed=muSpd; {marker}"),
    )?;
    let clamp = "muComp = fmax(fmin(muComp,1.0),threshold);";
    replace(
        name,
        source,
        clamp,
        1,
        &format!("if(overallscale!=1.)muComp=beforeComp+(muComp-beforeComp)/overallscale; {clamp}"),
    )?;
    let update = "((muSpd*(muSpd-1.0))+(fabs(inputSample*adjSpd)))/muSpd";
    replace(
        name,
        source,
        update,
        1,
        &format!("(overallscale==1.?({update}):beforeSpeed+(({update})-beforeSpeed)/overallscale)"),
    )
}

fn rectifier(name: &str, source: &mut String) -> io::Result<()> {
    let mono = name.ends_with("Mono");
    let index = if mono {
        "static const auto* originalKernel=this;const int index=int(this!=originalKernel);"
    } else {
        "constexpr int index=0;"
    };
    replace(
        name,
        source,
        "blurdry = 1.0 - maxblur;",
        1,
        &format!("blurdry = 1.0 - maxblur; {index}"),
    )?;
    for ch in if mono { &[""][..] } else { &["L", "R"][..] } {
        let start = format!("bridgerectifier = ((lastrectifier{ch}*maxblur)");
        replace(
            name,
            source,
            &start,
            1,
            &format!(
                "static TimedHistory blur{ch}[2];
               lastrectifier{ch}=blur{ch}[index].push(temprectifier,overallscale); {start}"
            ),
        )?;
    }
    Ok(())
}

fn podcast_deluxe(name: &str, source: &mut String) -> io::Result<()> {
    for (i, width) in [23, 19, 17, 13, 11].into_iter().enumerate() {
        let stage = i + 1;
        for ch in ['L', 'R'] {
            let sample = format!("inputSample{ch}");
            let line = format!("d{stage}{ch}");
            let marker = format!("{sample} -= {line}[allpasstemp]*outallpass;");
            replace(
                name,
                source,
                &marker,
                1,
                &format!(
                    "{{
                static TimedHistory history;
                static double previous=0.;
                const double delay={width}.*overallscale,whole=round(delay), lag=delay-whole+1.;
                const double a=(1.-lag)/(1.+lag);
                previous=history.read(whole-1.)+a*(history.read(whole-2.)-previous);
                if(fabs(previous)<std::numeric_limits<double>::min())previous=0.;
                {line}[allpasstemp]=previous; {marker}
                history.data.push_back({sample}); }}"
                ),
            )?;
        }
    }
    Ok(())
}

fn supply(name: &str, source: &mut String) -> io::Result<()> {
    if name != "PowerSag" {
        replace(
            name,
            source,
            "(int)(depthA * overallscale)",
            1,
            "int(depthA)",
        )?;
    }
    let span = match name {
        "Desk4" => 4900,
        "TransDesk" => 9,
        "TubeDesk" => 2450,
        _ => 4000,
    };
    let marker = "const bool resized = offsetA != previousWindow && previousWindow != 0;";
    replace(
        name,
        source,
        marker,
        1,
        &format!(
            "static WetClock supplyClock;
        static double heldL=1.,heldR=1.;
        double incomingL=fabs(inputSampleL)*intensity, incomingR=fabs(inputSampleR)*intensity;
        const bool tick=supplyClock.tick(incomingL,incomingR,getSampleRate());
        {marker} if(tick){{"
        ),
    )?;
    for ch in ['L', 'R'] {
        let before = if ch == 'L' { "" } else { "if(tick){" };
        let d = format!("d{ch}[gcount+{span}] = d{ch}[gcount] = ");
        replace(
            name,
            source,
            &format!("{d}fabs(inputSample{ch})*intensity;"),
            1,
            &format!("{before}{d}incoming{ch};"),
        )?;
        let clamp = if name == "Desk4" {
            format!("clamp{ch}")
        } else {
            "clamp".to_owned()
        };
        let end = format!("if ({clamp} < 0.5) {{{clamp} = 0.5;}}");
        let start = unique_offset(name, source, &format!("{d}incoming{ch};"))?;
        let index = source[start..]
            .find(&end)
            .ok_or_else(|| super::source_changed(name, &end))?
            + start
            + end.len();
        source.insert_str(index, &format!("held{ch}={clamp};}} {clamp}=held{ch};"));
    }
    replace(name, source, "gcount--;", 1, "if(tick)gcount--;")
}

fn supply_two(source: &mut String) -> io::Result<()> {
    let name = "PowerSag2";
    replace(
        name,
        source,
        "int offset = (int)(depth * 16383) + 1;",
        1,
        "const int request = (int)(depth * 16383) + 1;",
    )?;
    replace(
        name,
        source,
        "dL[gcount] = fabs(inputSampleL);",
        1,
        "static WetClock supplyClock;
        static MenuFade window;
        static double heldL=1.,heldR=1.,nextL,nextR;
        double incomingL=fabs(inputSampleL),incomingR=fabs(inputSampleR);
        if(supplyClock.tick(incomingL,incomingR,getSampleRate())) {
            window.advance(request,44100.);
            const int offset=window.from;
            if(window.from!=window.to) {
                nextL=incomingL; nextR=incomingR;
                for(int i=1;i<window.to;++i) {
                    nextL+=dL[(gcount+i)%16385];
                    nextR+=dR[(gcount+i)%16385];
                }
                nextL=fmin(nextL,window.to)/sqrt(window.to);
                nextR=fmin(nextR,window.to)/sqrt(window.to);
            }
            dL[gcount]=incomingL;",
    )?;
    replace(
        name,
        source,
        "dR[gcount] = fabs(inputSampleR);",
        1,
        "dR[gcount]=incomingR;",
    )?;
    let end = "if (controlR < 0.0) controlR = 0.0;";
    replace(
        name,
        source,
        end,
        1,
        &format!("{end} heldL=controlL/sqrt(offset); heldR=controlR/sqrt(offset); }}"),
    )?;
    for ch in ['L', 'R'] {
        replace(
            name,
            source,
            &format!("(control{ch} / sqrt(offset))"),
            1,
            &format!("held{ch}"),
        )?;
    }
    replace(
        name,
        source,
        "double burst = inputSampleL * heldL;",
        1,
        "auto read=[&](double heldL,double heldR){
            double inputSampleL=drySampleL,inputSampleR=drySampleR;
            double drySampleL=inputSampleL,drySampleR=inputSampleR;
            double burst = inputSampleL * heldL;",
    )?;
    let end = "inputSampleR = drySampleR - (difference * wet);";
    replace(
        name,
        source,
        end,
        1,
        &format!(
            "{end}
            return MenuFade::Frame{{inputSampleL,inputSampleR}};
        }};
        auto frame=read(heldL,heldR);
        if (window.from!=window.to) {{
            const auto other=read(nextL,nextR);
            const double mix=window.mix*window.mix*(3.-2.*window.mix);
            for(int ch=0;ch<2;++ch) frame[ch]=frame[ch]*(1.-mix)+other[ch]*mix;
        }}
        inputSampleL=frame[0]; inputSampleR=frame[1];"
        ),
    )
}

fn desk(name: &str, source: &mut String) -> io::Result<()> {
    if name != "Desk" {
        supply(name, source)?;
    }
    for line in [
        "slewgain *= overallscale;",
        "prevslew *= overallscale;",
        "balanceB /= overallscale;",
    ] {
        replace(name, source, line, 1, "")?;
    }
    replace(name, source, "(128.0 * overallscale)", 2, "128.")?;
    // Evaluate the two adjacent feedback histories separately. Desk4
    // rectifies both channels together. The fixed circuits interleave.
    let variable = name == "Desk4";
    let groups = if variable {
        &["LR"][..]
    } else {
        &["L", "R"][..]
    };
    for lanes in groups {
        let right = if lanes.ends_with('L') { 'L' } else { 'R' };
        let left = if lanes.starts_with('L') { 'L' } else { 'R' };
        let start = unique_offset(name, source, &format!("inputSample{left} = fmin(rail,"))?;
        let start = source[..start]
            .rfind('{')
            .ok_or_else(|| super::source_changed(name, "rail"))?;
        let marker = format!("lastOutSample{right} = inputSample{right};");
        let end = unique_offset(name, source, &marker)? + marker.len();
        let mut before = String::from(
            "{ const int whole=int(overallscale); const double blend=overallscale-whole;",
        );
        let mut restore = String::new();
        let mut save = String::new();
        let mut output = String::new();
        for ch in lanes.chars() {
            let slew = if variable {
                format!("slew{ch}")
            } else {
                "slew".to_owned()
            };
            write!(
                before,
                "static double history{ch}[5][3]={{}};
                const double in{ch}=inputSample{ch};
                double mix{ch}=0., diff{ch}=0., slope{ch}=0.;
                for(int i=4;i>0;--i)for(int j=0;j<3;++j)history{ch}[i][j]=history{ch}[i-1][j];
                history{ch}[0][0]=lastSample{ch};
                history{ch}[0][1]=lastOutSample{ch};
                history{ch}[0][2]=lastSlew{ch};
            "
            )
            .expect("write to string");
            write!(
                restore,
                "inputSample{ch}=in{ch};
                lastSample{ch}=history{ch}[lag][0];lastOutSample{ch}=history{ch}[lag][1];
                slope{ch}+=weight*history{ch}[lag][2];"
            )
            .expect("write to string");
            write!(
                save,
                "mix{ch}+=weight*inputSample{ch};diff{ch}+=weight*{slew};"
            )
            .expect("write to string");
            write!(
                output,
                "lastSlew{ch}=slope{ch};inputSample{ch}=lastOutSample{ch}=mix{ch};{slew}=diff{ch};"
            )
            .expect("write to string");
        }
        let body = &source[start..end];
        source.replace_range(
            start..end,
            &format!(
                "{before}
            for(int k=0;k<=(blend>0.);++k) {{
               const int lag=whole-1+k;
               const double weight=k?blend:1.-blend;
               {restore} {body} {save}
            }} {output} }}"
            ),
        );
    }
    if variable {
        for ch in ['L', 'R'] {
            replace(
                name,
                source,
                &format!("lastSlew{ch} = slew{ch};"),
                1,
                &format!(
                    "lastSlew{ch} = fabs(slew{ch})<=2.?slew{ch}:copysign(4.-4./fabs(slew{ch}),slew{ch});"
                ),
            )?;
        }
        replace(
            name,
            source,
            "const double edge = fabs(delayed) <= 2.0 ? delayed : copysign(4.0 - 4.0 / fabs(delayed), delayed);",
            2,
            "const double edge=delayed;",
        )?;
    }
    Ok(())
}

fn squish(name: &str, source: &mut String) -> io::Result<()> {
    replace(
        name,
        source,
        "overallscale *= getSampleRate();",
        1,
        "overallscale = 1.;",
    )?;
    let start = "if (muMakeupGainL != 1.0)";
    replace(name,source,start,1,&format!("static AnalysisClock detector;
        static double prevL=1.,prevR=1.,gainL=1.,gainR=1.;
        static std::vector<std::array<double,4>> rates;
        rates.push_back({{muMakeupGainL,muMakeupGainR,threshold,iirAmount}});
        if (detector.tick(inputSampleL,inputSampleR,getSampleRate())) {{
            const int lag=getSampleRate()==44100.?0:int(ceil(24.*getSampleRate()/44100.))+(detector.mix>0.);
            const auto [muMakeupGainL,muMakeupGainR,threshold,iirAmount]=rates.at(rates.size()-1-lag);
            prevL=gainL; prevR=gainR; {start}"))?;
    for lane in 'A'..='E' {
        for side in ['L', 'R'] {
            let estimate = format!("iirSample{lane}{side}");
            let marker = format!("{estimate} = ({estimate} * (1 - iirAmount))");
            replace(
                name,
                source,
                &marker,
                1,
                &format!(
                    "{{
                static double weight=0.;
                const double next=fmin(1.,2048.*iirAmount);
                if(next<weight){{
                    {estimate}*=pow(next/weight,3);
                    if(fabs({estimate})<1.18e-23){estimate}=0.;
                }}
                weight=next;
            }}{marker}"
                ),
            )?;
        }
    }
    let after = "fpFlip = !fpFlip;";
    replace(
        name,
        source,
        after,
        1,
        &format!(
            "{after}
            gainL=mergedCoefficientsL;gainR=mergedCoefficientsR;
        }}
        inputSampleL=drySampleL*muMakeupGainL*(prevL+(gainL-prevL)*detector.mix)*outMakeupGainL;
        inputSampleR=drySampleR*muMakeupGainR*(prevR+(gainR-prevR)*detector.mix)*outMakeupGainR;"
        ),
    )
}

fn compresaturator(name: &str, source: &mut String) -> io::Result<()> {
    let start = "if (dCount < 1 || dCount > 5000)";
    replace(
        name,
        source,
        start,
        1,
        &format!(
            "static WetClock clock;
        static uint32_t widthL=fpdL,widthR=fpdR;
        const double gainL=inputgain/fmax(1.,1.+padFactorL/lastWidthL*satComp);
        const double gainR=inputgain/fmax(1.,1.+padFactorR/lastWidthR*satComp);
        double magL=fabs(*in1),magR=fabs(*in2);
        if (clock.tick(magL,magR,getSampleRate())){{
            inputSampleL=magL<1.18e-23?widthL*1.18e-17:magL;
            inputSampleR=magR<1.18e-23?widthR*1.18e-17:magR;
            {start}"
        ),
    )?;
    for (ch, i) in [('L', 1), ('R', 2)] {
        replace(
            name,
            source,
            &format!("quiet{ch} && d{ch}[dCount]==0."),
            1,
            &format!("quiet{ch} && fabs(d{ch}[dCount])<1.e-18"),
        )?;
        replace(
            name,
            source,
            &format!("double(fpd{ch})"),
            1,
            &format!("double(width{ch})"),
        )?;
        replace(
            name,
            source,
            &format!("idle{ch}=(fabs(*in{i})"),
            1,
            &format!("idle{ch}=(mag{ch}"),
        )?;
    }
    replace(
        name,
        source,
        "dCount--;",
        1,
        "dCount--;
            auto advance=[](uint32_t& seed){seed ^= seed<<13;seed ^= seed>>17;seed ^= seed<<5;};
            advance(widthL);advance(widthR);
        }
        auto shape=[](double x){return copysign(sin(fmin(1.57079633,fabs(x))),x);};
        inputSampleL=shape(drySampleL*gainL);inputSampleR=shape(drySampleR*gainR);",
    )
}

/// Console4 calls the target gain. Later consoles use inputgain.
pub(super) fn chase(name: &str, source: &mut String, design_hz: u32) -> io::Result<()> {
    let target = match name {
        "Console4Buss" | "Console4Channel" => "gain",
        "PurestGain" | "PurestFade" => "targetgain",
        _ => "inputgain",
    };
    let start = "chasespeed *= 0.9999;";
    let end = format!("gainchase = (((gainchase*chasespeed)+{target})/(chasespeed+1.0));");
    let a = unique_offset(name, source, start)?;
    let b = unique_offset(name, source, &end)? + end.len();
    if b <= a {
        return Err(super::source_changed(name, start));
    }
    let block = &source[a..b];
    unique_offset(name, block, "chasespeed -= 0.01;")?;
    unique_offset(name, block, "if (chasespeed < 350.0) chasespeed = 350.0;")?;
    source.replace_range(
        a..b,
        &format!(
            "if(getSampleRate()=={design_hz}.){{{block}}}else{{
        const double dt={design_hz}./getSampleRate();
        chasespeed=fmax(350.,(chasespeed+100.)*pow(.9999,dt)-100.);
        gainchase+=({target}-gainchase)*-expm1(-log1p(1./chasespeed)*dt);
    }}"
        ),
    );
    Ok(())
}
