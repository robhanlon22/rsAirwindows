//! Keep delays and crossovers in design samples in the generated C++.
//! Match each edit inside one precision method before publishing either.
use super::{blocks, check_occurrences, replace, source_changed, unique_offset};
use std::{fmt::Write as _, io};

const CURVATURE: &[&str] = &[
    "Hype",
    "Console8BussHype",
    "Console8ChannelHype",
    "Console8SubHype",
    "Console8BussIn",
    "Console8ChannelIn",
    "Console8SubIn",
    "Console8LiteBuss",
    "Console8LiteChannel",
];
const DRAWS: &[&str] = &[
    "VinylDither",
    "HighGlossDither",
    "SpatializeDither",
    "PaulDither",
    "PaulWide",
    "TapeDither",
    "DoublePaul",
    "BuildATPDF",
    "Ditherbox",
];
const TAPE: &[&str] = &["ToTape9", "ToTape9Mono"];

pub(super) fn applies(name: &str) -> bool {
    DRAWS.contains(&name)
        || CURVATURE.contains(&name)
        || TAPE.contains(&name)
        || matches!(
            name,
            "Console0Channel"
                | "Console0Buss"
                | "Console7Buss"
                | "Console7Cascade"
                | "Console7Channel"
                | "Console7Crunch"
                | "ConsoleMCChannel"
                | "ConsoleMDChannel"
                | "ConsoleLAChannel"
                | "Hull2"
                | "ResEQ"
                | "ResEQ2"
                | "ToneSlant"
                | "ToTape5"
                | "PurestEcho"
                | "ADT"
                | "CStrip"
                | "Pear"
                | "Pear2"
                | "PearEQ"
                | "PearLiteEQ"
                | "FatEQ"
                | "DeNoise"
                | "ConsoleLABuss"
                | "ConsoleMCBuss"
                | "SubTight"
        )
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    if matches!(
        name,
        "ConsoleLAChannel" | "ConsoleLABuss" | "ConsoleMCChannel" | "ConsoleMCBuss" | "SubTight"
    ) {
        bass(name, source)?;
    }
    if matches!(name, "Console0Buss" | "Console0Channel") {
        for tap in ["AL", "AR", "BL", "BR"] {
            let channel = &tap[1..];
            let x = format!("inputSample{channel}");
            replace(
                name,
                source,
                &format!("{x} = ({x} + avg{tap}) * 0.5; avg{tap} = temp;"),
                1,
                &format!(
                    "static MciHistory h{tap}; {x}=h{tap}.average({x},getSampleRate(),false);"
                ),
            )?;
        }
        return Ok(());
    }
    if matches!(
        name,
        "Console7Buss" | "Console7Cascade" | "Console7Channel" | "Console7Crunch"
    ) {
        return replace(
            name,
            source,
            "if (chasespeed > sampleFrames) chasespeed = sampleFrames;",
            1,
            "chasespeed = 64.0;",
        );
    }
    if DRAWS.contains(&name) {
        return draws(name, source);
    }
    if CURVATURE.contains(&name) {
        return curvature(name, source);
    }
    if TAPE.contains(&name) {
        return tape(name, source);
    }
    match name {
        "ConsoleMCChannel" | "ConsoleMDChannel" | "ConsoleLAChannel" => {
            let la = name == "ConsoleLAChannel";
            if la {
                hull(name, source)?;
            } else {
                peak(name, source)?;
            }
            if name == "ConsoleMCChannel" {
                treble(name, source)?;
            }
            // The other switch belongs to the peak loop, replaced above.
            blocks(name, source, "switch (cycleEnd)\n\t{", 1, |_, body| {
                check_occurrences(name, body, "freqMid =", 2)?;
                Ok(String::new())
            })?;
            if !la {
                check_occurrences(name, source, "freqTreble * bass", 8)?;
                span(
                    name,
                    source,
                    "double slew = ((bassL - pearA[0])",
                    "pearA[15] = slew;",
                    "double slew=0.;
                    static MciHistory bodyL,bodyR;
                    bassL=bodyL.body(bassL,getSampleRate());
                    bassR=bodyR.body(bassR,getSampleRate());",
                )?;
            }
            console_poles(name, source, "B", "freqMid", 5)
        }
        "Hull2" => hull(name, source),
        "ResEQ2" => peak(name, source),
        "ToneSlant" => tone_slant(name, source),
        "ToTape5" => tape5(name, source),
        "PurestEcho" => echo(name, source),
        "ADT" => doubling(name, source),
        "CStrip" => strip_shift(name, source),
        "ResEQ" => {
            replace(name, source, "/= overallscale;", 8, "/= 1.;")?;
            for ch in ["L", "R"] {
                let marker = format!("b{ch}[0] = inputSample{ch};");
                replace(
                    name,
                    source,
                    &marker,
                    1,
                    &format!(
                        "{marker}
                    static TimedHistory fir{ch};
                    fir{ch}.data.push_back(inputSample{ch});
                    for(int i=1;i<=59;++i) b{ch}[i]=fir{ch}.read(i*overallscale);"
                    ),
                )?;
            }
            Ok(())
        }
        "Pear" | "Pear2" => {
            let f = if name == "Pear" {
                replace(name, source, "(10-(A*10.0))+cycleEnd", 1, "(10-(A*10.0))")?;
                "freq"
            } else {
                "di"
            };
            for (ch, p, s) in [("L", "x", "x+1"), ("R", "x+2", "x+3")] {
                let x = format!("inputSample{ch}");
                let from = format!("pear[{p}] = {x} = ");
                let to = format!("pear[{s}] = slew;");
                span(
                    name,
                    source,
                    &from,
                    &to,
                    &format!("{x} = timedPear({x},{f},getSampleRate(),pear[{p}],pear[{s}]);"),
                )?;
            }
            Ok(())
        }
        "PearEQ" | "PearLiteEQ" | "FatEQ" | "DeNoise" => {
            let spacing = if name == "FatEQ" { " + " } else { "+" };
            replace(
                name,
                source,
                &format!("sqrt(overallscale){spacing}(overallscale*0.5)"),
                1,
                "1.5",
            )?;
            let count = if matches!(name, "PearEQ" | "DeNoise") {
                5
            } else {
                3
            };
            for bank in "ABCDE".chars().take(count) {
                let band = format!("pear{bank}");
                for (ch, p, s) in [("L", "x", "x+1"), ("R", "x+2", "x+3")] {
                    let sample = format!("{band}[fig{ch}]");
                    span(
                        name,
                        source,
                        &format!("{band}[slew] = (({sample}-"),
                        &format!("{band}[{s}] = {band}[slew];"),
                        &format!(
                            "{sample}=timedPear({sample},{band}[freq],getSampleRate(),{band}[{p}],{band}[{s}]);"
                        ),
                    )?;
                }
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

fn span(name: &str, source: &mut String, start: &str, end: &str, code: &str) -> io::Result<()> {
    let i = unique_offset(name, source, start)?;
    let j = unique_offset(name, source, end)?;
    if j <= i {
        return Err(source_changed(name, end));
    }
    source.replace_range(i..j + end.len(), code);
    Ok(())
}

fn draws(name: &str, source: &mut String) -> io::Result<()> {
    if matches!(name, "HighGlossDither" | "SpatializeDither" | "Ditherbox") {
        let frames = "while (--sampleFrames >= 0)";
        replace(name,source,frames,1,&format!(
            "static uint64_t signFrame=0;
             auto tick=[&](uint64_t i){{return i==0 || floor(double(i)*44100./getSampleRate())!=floor(double(i-1)*44100./getSampleRate());}};
             {frames}"))?;
        replace(
            name,
            source,
            "flip = !flip;",
            1,
            "if(tick(++signFrame)) flip = !flip;",
        )?;
    }
    if matches!(name, "HighGlossDither" | "Ditherbox") {
        replace(
            name,
            source,
            "Position += 1;",
            1,
            "if(tick(signFrame)) Position += 1;",
        )?;
    }
    for c in ['L', 'R'] {
        if matches!(name, "SpatializeDither" | "Ditherbox") {
            let subtract = format!("contingentRnd -= contingentErr{c}*omegaConstant;");
            replace(
                name,
                source,
                &subtract,
                1,
                &format!(
                    "static Draws fractions{c};
                contingentErr{c}=fractions{c}.previous(getSampleRate()); {subtract}"
                ),
            )?;
            let store = format!("contingentErr{c} = absSample - floor(absSample);");
            replace(
                name,
                source,
                &store,
                1,
                &format!("{store} fractions{c}.values.push_back(contingentErr{c});"),
            )?;
        }
        if matches!(name, "VinylDither" | "Ditherbox") {
            let head = format!("ns{c}[0] += absSample;");
            replace(
                name,
                source,
                &head,
                1,
                &format!(
                    "static Draws vinyl{c}[18];
                for(int j=0;j<16;++j) ns{c}[j]=vinyl{c}[j].previous(getSampleRate());
                NSOdd{c}=vinyl{c}[16].previous(getSampleRate());
                prev{c}=vinyl{c}[17].previous(getSampleRate()); {head}"
                ),
            )?;
            let tail = format!("prev{c} = floor(absSample) - inputSample{c};");
            replace(
                name,
                source,
                &tail,
                1,
                &format!(
                    "{tail}
                for(int j=0;j<16;++j) vinyl{c}[j].values.push_back(ns{c}[j]);
                vinyl{c}[16].values.push_back(NSOdd{c}); vinyl{c}[17].values.push_back(prev{c});"
                ),
            )?;
        }
        if name == "Ditherbox" {
            let read = format!("inputSample{c} -= noiseShaping{c};");
            replace(
                name,
                source,
                &read,
                1,
                &format!("noiseShaping{c}=outer{c}.previous(getSampleRate()); {read}"),
            )?;
            let write = format!("noiseShaping{c} += inputSample{c} - drySample{c};");
            replace(
                name,
                source,
                &write,
                1,
                &format!("{write} outer{c}.values.push_back(noiseShaping{c});"),
            )?;
        }
    }
    if name == "Ditherbox" {
        replace(
            name,
            source,
            "while (--sampleFrames >= 0)",
            1,
            "static Draws outerL,outerR; while (--sampleFrames >= 0)",
        )?;
    }
    for ch in ["L", "R"] {
        if name == "PaulWide" {
            let old = format!("double dither{ch} = currentDither;");
            replace(
                name,
                source,
                &old,
                1,
                &format!(
                    "{old} static Draws wide{ch};
                previousDither{ch}=wide{ch}.push(currentDither,1,getSampleRate());"
                ),
            )?;
            let last = format!("previousDither{ch} = currentDither;");
            replace(
                name,
                source,
                &last,
                if ch == "L" { 3 } else { 2 },
                &format!("{last} wide{ch}.values.back()=currentDither;"),
            )?;
        }
        if matches!(name, "PaulDither" | "TapeDither" | "Ditherbox") {
            let delays: &[(&str, i32)] = match name {
                "Ditherbox" => &[("lastSample@", 1), ("ns@[4]", 4)],
                "TapeDither" => &[("previousDither4@", 4)],
                _ => &[("previousDither@", 1)],
            };
            for &(position, lag) in delays {
                let previous = position.replace('@', ch);
                let sequence = format!("draws{ch}{lag}");
                replace(
                    name,
                    source,
                    &format!("inputSample{ch} -= {previous};"),
                    1,
                    &format!(
                        "static Draws {sequence};
                    inputSample{ch} -= {sequence}.push(currentDither{ch},{lag},getSampleRate());"
                    ),
                )?;
            }
        }
        if matches!(name, "BuildATPDF" | "DoublePaul" | "Ditherbox") {
            let bank = if name == "Ditherbox" { "ns" } else { "b" };
            let line = format!("{bank}{ch}[0] = (double(fpd{ch})/UINT32_MAX);");
            replace(
                name,
                source,
                &line,
                1,
                &format!(
                    "{line} static Draws fir{ch};
                fir{ch}.values.push_back({bank}{ch}[0]);
                for(int i=1;i<10;++i) {bank}{ch}[i]=fir{ch}.at(i,getSampleRate());"
                ),
            )?;
        }
    }
    if name == "Ditherbox" {
        // Keep Vinyl feedback and random FIR taps independent.
        let a = unique_offset(name, source, "case 5:")?;
        let b = unique_offset(name, source, "case 7:")?;
        if b <= a {
            return Err(source_changed(name, "dither order"));
        }
        let body = source[a..b]
            .replace("nsL[", "paulL[")
            .replace("nsR[", "paulR[");
        let updated = body.replace(
            "case 5:",
            "case 5: static double paulL[10]={}, paulR[10]={};",
        );
        source.replace_range(a..b, &updated);
    }
    Ok(())
}

fn tape5(name: &str, source: &mut String) -> io::Result<()> {
    replace(name, source, "if (depth != 0.0) {", 1, "{")?;
    for ch in ["L", "R"] {
        check_occurrences(name, source, &format!("e{ch}[hcount] = HeadBump{ch};"), 1)?;
        replace(
            name,
            source,
            &format!("d{ch}[count+2] * (offset-floor(offset))"),
            1,
            &format!("d{ch}[count+2] * (2.*(offset-floor(offset))*(1.-(offset-floor(offset))))"),
        )?;
    }
    // Run three copies of the original circular delay independently.
    // The Rust version factors out the feedback shared by lengths 0 and 1.
    span(
        name,
        source,
        "allpasstemp = hcount - 1;",
        "HeadBumpR += (eR[hcount]);",
        r"
        static double linesL[3][3]{}, linesR[3][3]{};
        static int cursor[3]{};
        static SettingFade mode;
        mode.follow(maxdelay,getSampleRate());
        double outL[3],outR[3];
        for(int n=0;n<3;++n) {
            int write=cursor[n], read=write>0?write-1:n;
            linesL[n][write]=HeadBumpL-linesL[n][read]*fpOld;
            linesR[n][write]=HeadBumpR-linesR[n][read]*fpOld;
            outL[n]=linesL[n][write]+linesL[n][read];
            outR[n]=linesR[n][write]+linesR[n][read];
            cursor[n]=read;
        }
        HeadBumpL=outL[mode.a]*(1.-mode.mix)+outL[mode.b]*mode.mix;
        HeadBumpR=outR[mode.a]*(1.-mode.mix)+outR[mode.b]*mode.mix;
        inputSampleL*=fpOld;
        inputSampleR*=fpOld;
    ",
    )
}

fn strip_shift(name: &str, source: &mut String) -> io::Result<()> {
    blocks(name, source, "if (engageTiming)\n\t\t{", 1, |_, body| {
        for ch in ["L", "R"] {
            check_occurrences(name, body, &format!("p{ch}[count+far]*farLevel"), 1)?;
        }
        Ok("static TimedHistory timingL,timingR;
            static TapFade lag;
            lag.select(offset,0.,getSampleRate());
            auto shiftInput = [&](TimedHistory &history, double x) {
                history.data.push_back(x);
                return lag.blend([&](double distance) {
                    double n=floor(distance), f=distance-n;
                    return history.read(n*compscale)*(1.-f)+history.read((n+1)*compscale)*f;
                });
            };
            inputSampleL=shiftInput(timingL,inputSampleL);
            inputSampleR=shiftInput(timingR,inputSampleR);"
            .into())
    })
}

fn echo(name: &str, source: &mut String) -> io::Result<()> {
    for ch in ["L", "R"] {
        for tap in 1..=4 {
            check_occurrences(name, source, &format!("d{ch}[gcount+position{tap}]"), 1)?;
        }
    }
    span(
        name,
        source,
        "if (gcount < 0 || gcount > loopLimit) gcount = loopLimit;",
        "gcount--;",
        "static TimedHistory echoL,echoR;
         static TapFade heads;
         heads.select(loopLimit*time,0.,getSampleRate());
         const double taps[4]={tap1,tap2,tap3,tap4};
         const double scale=(1./44100.)*getSampleRate();
         auto echoes=[&](TimedHistory &history,double x) {
            history.data.push_back(x*tapsTrim);
            return gainTrim*x+heads.blend([&](double span) {
                double sum=0.;
                for (int i=3; i>=0; --i) {
                    double age=span*(i+1)/4., center=floor(age), f=age-center;
                    double sides=history.preciseHead(fmax(0.,center-1)*scale,scale)*(1.-f)
                                +history.preciseHead((center+1)*scale,scale)*f;
                    sum += (history.preciseHead(center*scale,scale)+sides)*taps[i];
                }
                return sum;
            });
         };
         inputSampleL=echoes(echoL,inputSampleL);
         inputSampleR=echoes(echoR,inputSampleR);",
    )
}

fn doubling(name: &str, source: &mut String) -> io::Result<()> {
    replace(
        name,
        source,
        "if (gain > 0) {inputSampleL /= gain; inputSampleR /= gain;}",
        1,
        "if (gain > 0) {inputSampleL /= gain; inputSampleR /= gain;}
         else {
             if (inputSampleL != 0.) inputSampleL = copysign(1.2533141373155,inputSampleL);
             if (inputSampleR != 0.) inputSampleR = copysign(1.2533141373155,inputSampleR);
         }",
    )?;
    for voice in ["A", "B"] {
        check_occurrences(
            name,
            source,
            &format!("offset{voice} = ((offset{voice}*999.0)+target{voice})/1000.0;"),
            1,
        )?;
        check_occurrences(name, source, &format!("floor(offset{voice})"), 2)?;
    }
    span(
        name,
        source,
        "if (fabs(offsetA - targetA) > 1000) offsetA = targetA;",
        "minusB = 1.0 - fractionB;",
        "static TapFade headA,headB;
         headA.chase(targetA,getSampleRate()); headB.chase(targetB,getSampleRate());",
    )?;
    span(
        name,
        source,
        "if (gcount < 1 || gcount > 4800) {gcount = 4800;}",
        "gcount--;",
        "static TimedHistory adtL,adtR;
         const double scale=(1./44100.)*getSampleRate();
         auto returnVoices=[&](TimedHistory &history,double sample) {
            history.data.push_back(sample);
            auto tap=[&](double age){return history.curved(age,scale);};
            return headA.blend(tap)*intensityA+headB.blend(tap)*intensityB;
         };
         double totalL=returnVoices(adtL,inputSampleL);
         double totalR=returnVoices(adtR,inputSampleR);",
    )
}

fn curvature(name: &str, source: &mut String) -> io::Result<()> {
    for step in [4, 2, 1] {
        blocks(
            name,
            source,
            &format!("if (cycleEnd == {step}) {{"),
            1,
            |_, body| {
                for ch in ["L", "R"] {
                    check_occurrences(name, body, &format!("soft{ch}[0] = inputSample{ch};"), 1)?;
                }
                if step != 1 {
                    return Ok(String::new());
                }
                Ok("static TimedHistory curveL,curveR;
                const double interval=getSampleRate()/48000.;
                softL[0]=inputSampleL; softR[0]=inputSampleR;
                softL[4]=curveL.push(softL[0],interval);
                softR[4]=curveR.push(softR[0],interval);
                softL[8]=curveL.read(2.*interval);
                softR[8]=curveR.read(2.*interval);"
                    .into())
            },
        )?;
    }
    Ok(())
}

fn tape(name: &str, source: &mut String) -> io::Result<()> {
    if name == "ToTape9" {
        // Preserve both speed sequences. A speed change must not
        // consume a random draw belonging to the clipper.
        let marker = "if (flutDepth > 0.0) {";
        replace(
            name,
            source,
            marker,
            1,
            &format!("static uint32_t clipL=fpdL,clipR=fpdR; {marker}"),
        )?;
        for ch in ['L', 'R'] {
            let seed = format!("clip{ch}");
            let marker = format!("noise = 1.0-((double(fpd{ch})/UINT32_MAX)*0.076);");
            let update = format!(
                "noise = 1.0-((double({seed})/UINT32_MAX)*0.076);
                {seed} ^= {seed} << 13; {seed} ^= {seed} >> 17; {seed} ^= {seed} << 5;"
            );
            replace(name, source, &marker, 1, &update)?;
        }
    }
    let spacing = if name.starts_with("ToTape9") {
        "slewsing"
    } else {
        "spacing"
    };
    let lanes = if name.ends_with("Mono") { "L" } else { "LR" };
    let stages = if name.ends_with("Buss") { 1 } else { 2 };
    for size in [31, 15, 7, 3, 1] {
        blocks(
            name,
            source,
            &format!("if ({spacing} > {size}) {{"),
            stages,
            |index, body| {
                if size != 1 {
                    return Ok(String::new());
                }
                let bank = if index == 0 { "avg" } else { "post" };
                let mut code = String::new();
                // The reference AU has two instances of one kernel method.
                // Each needs independent before, after and slew histories.
                let (suffix, lane) = if lanes == "L" {
                    if index == 0 {
                        code.push_str("static const auto *firstKernel=this; const int channelIndex=int(this!=firstKernel);");
                    }
                    ("[2]", "[channelIndex]")
                } else {
                    ("", "")
                };
                for ch in lanes.chars() {
                    let x = format!("darkSample{ch}");
                    check_occurrences(name, body, &format!("{bank}2{ch}[avgPos%2] = {x};"), 1)?;
                    let history = format!("delay{bank}{ch}");
                    write!(
                        code,
                        "static TimedHistory {history}{suffix};
                     {x}=({history}{lane}.push({x},overallscale)+{x})*0.5;"
                    )
                    .expect("write to string");
                    if index == 0 && stages == 2 {
                        write!(
                            code,
                            "static TimedHistory prior{ch}{suffix};
                        lastDark{ch}=prior{ch}{lane}.push({x},overallscale);"
                        )
                        .expect("write to string");
                    }
                }
                Ok(code)
            },
        )?;
    }
    if stages == 2 {
        for ch in lanes.chars() {
            let expression = format!("fabs(lastDark{ch}-inputSample{ch})*0.12");
            replace(
                name,
                source,
                &format!("{expression}*overallscale"),
                1,
                &expression,
            )?;
        }
    }
    Ok(())
}

fn peak(name: &str, source: &mut String) -> io::Result<()> {
    replace(
        name,
        source,
        "int maxMPeak = (amountMPeak*63.0)+1;",
        1,
        "const double lengthMPeak=1.+floorDepth(amountMPeak*63.);
         int maxMPeak=int(ceil(lengthMPeak));",
    )?;
    let header = "for (int x = 0; x < maxMPeak; x++) {";
    blocks(name, source, header, 2, |i, body| {
        if i == 0 {
            check_occurrences(name, body, "sin(((double)x*freqMPeak)*4.0)", 1)?;
            check_occurrences(name, body, "cos((double)x*freqMPeak)", 1)?;
            return Ok(format!(
                "{header}
                double phase=x*freqMPeak, wave=cos(phase);
                if (phase < M_PI_4) {{
                    double s=sin(phase*4.);
                    wave=s+(wave-s)*(1.-consoleEngagement(1.-phase/M_PI_4));
                }}
                f[x]=wave*freqMPeak*sin((lengthMPeak-x)/lengthMPeak*M_PI_2);
            }}"
            ));
        }
        check_occurrences(name, body, "int y = x*cycleEnd;", 1)?;
        Ok("static ShortFir<64> peak;
            midMPeakL = mpkL[mpc]; midMPeakR = mpkR[mpc];
            peak.render(midMPeakL,midMPeakR,getSampleRate(),freqMPeak,amountMPeak,maxMPeak,
                [&](int i) {return i ? f[i]*amountMPeak : std::min(1.,1.5-amountMPeak);});"
            .into())
    })?;
    let input = if name == "ResEQ2" {
        "inputSample"
    } else {
        "mid"
    };
    for ch in ["L", "R"] {
        let target = format!("{input}{ch}");
        replace(
            name,
            source,
            &format!(
                "{target} = (midMPeak{ch}*amountMPeak)+((1.5-amountMPeak>1.0)?{target}:{target}*(1.5-amountMPeak));"
            ),
            1,
            &format!("{target} = midMPeak{ch};"),
        )?;
    }
    Ok(())
}

fn tone_slant(name: &str, source: &mut String) -> io::Result<()> {
    blocks(
        name,
        source,
        "for (int count = overallscale; count >= 0; count--) {",
        1,
        |_, body| {
            check_occurrences(name, body, "bL[count+1] = bL[count];", 1)?;
            check_occurrences(name, body, "bR[count+1] = bR[count];", 1)?;
            Ok(String::new())
        },
    )?;
    span(
        name,
        source,
        "bL[0] = accumulatorSampleL = drySampleL = inputSampleL;",
        "inputSampleR += (correctionSampleR * applySlant);",
        "static ShortFir<100,true> tilt;
        tilt.render(inputSampleL,inputSampleR,getSampleRate(),overallscale,applySlant,
            int(ceil(overallscale)), [&](int i) {
                return i ? -2.*f[i]*applySlant : 1.+(1.-2.*f[0])*applySlant;
            });",
    )
}

fn console_poles(
    name: &str,
    source: &mut String,
    bank: &str,
    frequency: &str,
    count: usize,
) -> io::Result<()> {
    let calibration = if name == "ConsoleLAChannel" {
        ""
    } else {
        "*0.5"
    };
    let time = if name == "ConsoleLAChannel" {
        ""
    } else {
        "*(44100./96000.)"
    };
    for i in 0..count * 2 {
        let ch = if i % 2 == 0 { 'L' } else { 'R' };
        let p = format!("pear{bank}[{}]", 2 * i);
        let s = format!("pear{bank}[{}]", 2 * i + 1);
        let sample = format!("bass{ch}");
        span(
            name,
            source,
            &format!("{p} = {sample} = "),
            &format!("{s} = slew;"),
            &format!(
                "{sample}=timedPear({sample},{frequency}{calibration},getSampleRate(){time},{p},{s});"
            ),
        )?;
    }
    Ok(())
}

fn hull(name: &str, source: &mut String) -> io::Result<()> {
    let split = name == "Hull2";
    if split {
        replace(
            name,
            source,
            "x = 0;\n\t\twhile (x < 3)",
            1,
            "int x = 0;\n\t\twhile (x < 3)",
        )?;
        replace(
            name,
            source,
            "0.125/cycleEnd",
            1,
            "(overallscale==1.?0.125:-expm1(log1p(-0.125)/overallscale))",
        )?;
    }
    let var = if split { "midSample" } else { "bass" };
    let end = "while (x < hullp+40+limit) {";
    let start = unique_offset(name, source, "hullp--;")?;
    let last = unique_offset(name, source, end)?;
    if last <= start {
        return Err(source_changed(name, end));
    }
    source.replace_range(start..last, "");
    blocks(name, source, end, 1, |_, body| {
        check_occurrences(name, body, "0.125 * divisor", 2)?;
        Ok(format!(
            "static TimedHistory hullStages[3][2];
            double {var}L=inputSampleL, {var}R=inputSampleR;
            for(auto &stage:hullStages){{
                {var}L=stage[0].hull({var}L,overallscale);
                {var}R=stage[1].hull({var}R,overallscale);
            }}"
        ))
    })
}

fn treble(name: &str, source: &mut String) -> io::Result<()> {
    blocks(
        name,
        source,
        "if (overallscale > 1.1) {",
        2,
        |index, body| {
            let mut code = String::new();
            let bank = if index == 0 { 'A' } else { 'C' };
            for ch in ["L", "R"] {
                let x = format!("treble{ch}");
                check_occurrences(name, body, &format!("avg{bank}{ch} = {x};"), 1)?;
                if index == 0 {
                    check_occurrences(name, body, &format!("avgB{ch} = {x};"), 1)?;
                }
                write!(
                    code,
                    "static MciHistory t{bank}{ch};
                    {x}=t{bank}{ch}.average({x},getSampleRate(),{index}==0);"
                )
                .expect("write to string");
            }
            Ok(code)
        },
    )
}

fn bass(name: &str, source: &mut String) -> io::Result<()> {
    let (trim, banks) = match name {
        "ConsoleMCBuss" => ("0.001", "ABCD"),
        "ConsoleMCChannel" => ("0.0046999", "AB"),
        "SubTight" => ("pow((A*0.3)+(pow(B,2)*0.2),subStages)", "x"),
        _ => ("0.0011", "ABC"),
    };
    let (level, clock) = if name.starts_with("ConsoleMC") {
        ("*(44100./96000.)", "(getSampleRate()/96000.)")
    } else {
        ("", "overallscale")
    };
    let interval = if name == "SubTight" {
        "/overallscale"
    } else {
        " / overallscale"
    };
    replace(
        name,
        source,
        &format!("double subTrim = {trim}{interval};"),
        1,
        &format!("double subTrim = {trim}{level};"),
    )?;
    for bank in banks.chars() {
        for ch in ["L", "R"] {
            let state = if bank == 'x' {
                format!("sub{ch}[x]")
            } else {
                format!("sub{bank}{ch}")
            };
            let x = format!("subSample{ch}");
            span(
                name,
                source,
                &format!("{x} = ({state}+(sin({state}-{x})*scale))"),
                &format!("{state} = {x}*scale;"),
                &format!("{x}=timedBass({x},scale,{clock},{state});"),
            )?;
        }
    }
    Ok(())
}
