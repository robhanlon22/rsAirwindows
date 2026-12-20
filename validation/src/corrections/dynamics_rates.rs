//! Calibrate the standalone envelope and derivative paths against the
//! original response at 44.1 kHz, independently in each precision method.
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
            | "ButterComp2"
            | "Point"
            | "Pressure6"
            | "Pressure6Mono"
            | "Pyewacket"
            | "PyewacketMono"
            | "Thunder"
            | "PodcastDeluxe"
            | "Slew4"
            | "Acceleration"
            | "Acceleration2"
            | "ToVinyl4"
            | "UnBox"
            | "Bite"
            | "Huge"
            | "Smooth"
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
        "BeziComp" | "BeziCompMono" => {
            replace(
                name,
                source,
                ")/overallscale; if (bezRez > 1.0) bezRez = 1.0;",
                1,
                "); if(bezRez>1.)bezRez=1.; bezRez/=overallscale;",
            )?;
            super::clip_rates::clip_only2(name, source, name == "BeziCompMono")?;
        }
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
        "ButterComp2" => {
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
            let marker = "double nibnobFactor = 0.0;";
            replace(name,source,marker,1,&format!("if(overallscale!=1.) {{
                  auto duration=[&](double d){{return -1./expm1(log1p(-1./(1.+d))/overallscale)-1.;}};
                  nibDiv=duration(nibDiv);nobDiv=duration(nobDiv);
                }} {marker}"))?;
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
        "Acceleration" | "ToVinyl4" => acceleration(name, source)?,
        "Acceleration2" => {
            let start = "sL[0] = inputSampleL; sR[0] = inputSampleR;";
            replace(
                name,
                source,
                start,
                1,
                &format!(
                    "{start}
                static TimedHistory flanksL,flanksR;
                sL[spacing]=flanksL.push(inputSampleL,2.*overallscale);
                sR[spacing]=flanksR.push(inputSampleR,2.*overallscale);
                sL[spacing*2]=flanksL.read(4.*overallscale);
                sR[spacing*2]=flanksR.read(4.*overallscale);"
                ),
            )?;
        }
        "UnBox" => unbox(source)?,
        "Bite" => bite(source)?,
        "Huge" | "Smooth" => derivative(name, source)?,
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
        replace(
            name,
            source,
            &first,
            1,
            &format!("static TimedHistory deriv{side}[2][4]; {first}"),
        )?;
        for (j, order) in "ABCD".chars().enumerate() {
            let value = format!("bip[bip_dv{side}{order}]");
            let expression = format!("bip[bip_pv{side}{order}]-{value}");
            replace(
                name,
                source,
                &expression,
                1,
                &format!("deriv{side}[dChannel][{j}].push({value},overallscale)-{value}"),
            )?;
        }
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
    replace(name,source,start,1,&format!("static AnalysisClock detector;
      static double prevL=0.,prevR=0.;
      static std::vector<std::array<double,4>> rates;
      rates.push_back({{thresholdOn,thresholdOff,speedOn,speedOff}});
      if (detector.tick(inputSampleL,inputSampleR,getSampleRate())){{
          const int lag=getSampleRate()==44100.?0:int(ceil(24.*getSampleRate()/44100.))+(detector.mix>0.);
          const auto [thresholdOn,thresholdOff,speedOn,speedOff]=rates.at(rates.size()-1-lag);
          prevL=swellL; prevR=swellR; {start}"))?;
    replace(name, source, "inputSampleL *= swellL;", 1, "")?;
    replace(
        name,
        source,
        "inputSampleR *= swellR;",
        1,
        "}
       inputSampleL=drySampleL*(prevL+(swellL-prevL)*detector.mix);
       inputSampleR=drySampleR*(prevR+(swellR-prevR)*detector.mix);",
    )
}

fn soft_gate(name: &str, source: &mut String) -> io::Result<()> {
    let mono = name.ends_with("Mono");
    let rate = if mono {
        "GetSampleRate()"
    } else {
        "getSampleRate()"
    };
    replace(
        name,
        source,
        "recovery /= overallscale;",
        1,
        "if(overallscale!=1.) recovery=-expm1(log1p(-recovery)/overallscale);",
    )?;
    let index = if mono {
        "static const auto* gateKernel=this;const int channel=(this!=gateKernel);"
    } else {
        "constexpr int channel=0;"
    };
    for side in if mono { "L" } else { "LR" }.chars() {
        let diff = format!("diff{side} = stored{side}[0] - stored{side}[1];");
        let decl = if side == 'L' { index } else { "" };
        replace(
            name,
            source,
            &diff,
            1,
            &format!(
                "{decl}
            static TimedHistory delayed{side}[2];
            static double state{side}[2]={{}};
            diff{side}=stored{side}[0]-delayed{side}[channel].push(stored{side}[1],overallscale-1.);
            if (gate>=1.) state{side}[channel]=stored{side}[1];"
            ),
        )?;
        let update = format!(
            "stored{side}[0] = releaseClosedGate(stored{side}[1] + (diff{side} * gate), gate);"
        );
        replace(
            name,
            source,
            &update,
            1,
            &format!(
                "if (overallscale==1.){{ {update} }}
           else {{
               double &state=state{side}[channel];
               double x=stored{side}[0];
               PoleDelay pole(state,x,gate,{rate});
               state=stored{side}[0]=state*(1.-gate)+x*gate;
           }}"
            ),
        )?;
    }
    Ok(())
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

fn derivative(name: &str, source: &mut String) -> io::Result<()> {
    if name == "Smooth" {
        replace(name, source, "chase /= overallscale;", 1, "")?;
        replace(
            name,
            source,
            "chase *= 0.083;",
            1,
            "chase *= 0.083;
            if(overallscale!=1.)chase=-expm1(log1p(-chase)/overallscale);",
        )?;
    }
    for ch in ['L', 'R'] {
        if name == "Smooth" {
            for stage in 'A'..='E' {
                let h = format!("history{stage}{ch}");
                replace(
                    name,
                    source,
                    &format!("clamp = fabs(inputSample{ch} - lastSample{stage}{ch});"),
                    1,
                    &format!(
                        "static TimedHistory {h};
                        clamp=fabs(inputSample{ch}-{h}.push(inputSample{ch},overallscale));"
                    ),
                )?;
            }
        } else {
            for n in (3..=13).step_by(2) {
                let h = format!("history{n}{ch}");
                let x = format!("outP{n}{ch}");
                replace(
                    name,
                    source,
                    &format!("double slew{n}{ch} = fabs({x} - prev{n}{ch});"),
                    1,
                    &format!(
                        "static TimedHistory {h};
                        double slew{n}{ch}=fabs({x}-{h}.push({x},overallscale));"
                    ),
                )?;
            }
            replace(name,source,&format!("inputSample{ch} = direct{ch} + ((chebyshev+prevOut{ch})*0.5);"),1,
                &format!("static TimedHistory sum{ch};
                    inputSample{ch}=direct{ch}+(chebyshev+sum{ch}.push(chebyshev,overallscale))*0.5;"))?;
        }
    }
    Ok(())
}

fn acceleration(name: &str, source: &mut String) -> io::Result<()> {
    replace(name, source, "(32/overallscale)", 1, "32.")?;
    // The source reuses overallscale for groove width after setup.
    let setup = "overallscale *= getSampleRate();";
    replace(
        name,
        source,
        setup,
        1,
        &format!("{setup} const double spacing=overallscale;"),
    )?;
    for ch in ['L', 'R'] {
        for (slot, input) in [("s", "inputSample"), ("o", "sense")] {
            let start = format!("{slot}1{ch} = {input}{ch};");
            let h = format!("history{slot}{ch}");
            replace(
                name,
                source,
                &start,
                1,
                &format!(
                    "{start}
                static TimedHistory {h};
                {slot}2{ch}={h}.push({input}{ch},spacing); {slot}3{ch}={h}.read(2.*spacing);"
                ),
            )?;
        }
        let start = format!("accumulatorSample = (ataLastOut{ch}*sense{ch})");
        replace(
            name,
            source,
            &start,
            1,
            &format!(
                "static TimedHistory output{ch};
              ataLastOut{ch}=output{ch}.push(inputSample{ch},spacing);
              {start}"
            ),
        )?;
    }
    if name == "ToVinyl4" {
        for band in ["mid", "side"] {
            replace(
                name,
                source,
                &format!("{band}Amount /= overallscale;"),
                1,
                "",
            )?;
            for stage in 'A'..='Z' {
                let state = format!("{band}Sample{stage}");
                let amount = format!("{band}Amount{stage}");
                let assignment = format!(
                    "{state} = ({state} * {band}altAmount{stage}) + (tempSample * {amount}); tempSample -= {state};"
                );
                replace(
                    name,
                    source,
                    &assignment,
                    1,
                    &format!(
                        "{{PoleDelay pole({state},tempSample,{amount},getSampleRate()); {assignment} }}"
                    ),
                )?;
            }
            let suffix = if band == "mid" { "Mid" } else { "Side" };
            for stage in ['a', 'b'] {
                let buf = format!("{stage}{suffix}");
                let line = format!("{buf}[0] = accumulatorSample = ({band}-{buf}Prev);");
                replace(
                    name,
                    source,
                    &line,
                    1,
                    &format!(
                        "static TimedHistory input{buf},velocity{buf};
                    {buf}Prev=input{buf}.push({band},spacing);
                    {line}
                    velocity{buf}.data.push_back(accumulatorSample);
                    for(int i=1;i<10;++i){buf}[i]=velocity{buf}.read(i*spacing);"
                    ),
                )?;
            }
        }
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
            const double recent{ch}=input{ch}.read(lookahead-overallscale);
            const double current{ch}=input{ch}.read(lookahead-2.*overallscale);
            const double diff{ch}=fabs((current{ch}-recent{ch})-(recent{ch}-delayed{ch}));
            {level}=overallscale==1.?({level}+diff{ch})*.9:
                {level}*decay+9.*(1.-decay)*diff{ch};
            auto store{ch}=[&](int stage,int width) {{
                auto &history=windows{ch}[stage];
                history.data.push_back(inputSample{ch});
                for(int i=0;i<width;++i)
                    slew{ch}[(slewCount+width-i)%width][stage]=history.read(i*overallscale);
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
        "dL[gcount] = fabs(inputSampleL);",
        1,
        "static WetClock supplyClock;
        static double heldL=1.,heldR=1.;
        double incomingL=fabs(inputSampleL),incomingR=fabs(inputSampleR);
        if(supplyClock.tick(incomingL,incomingR,getSampleRate())) {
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
    Ok(())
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
