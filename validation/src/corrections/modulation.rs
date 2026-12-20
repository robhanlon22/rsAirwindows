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
    if name == "Vibrato" {
        return vibrato(name, source);
    }
    if name == "StereoChorus" {
        stereo_chorus(source)?;
    }
    if name == "Doublelay" {
        replace(
            name,
            source,
            "inputSampleL += feedbackL*feedbackDirect;",
            1,
            "static PitchFeedback loopL,loopR;
            feedbackL=loopL.delayed(feedbackL,getSampleRate());
            feedbackR=loopR.delayed(feedbackR,getSampleRate());
            static ControlRamp resend;
            double fb=resend.follow(D,int(getSampleRate()*0.002));
            double direct=fb*0.6180339887498949, cross=fb*(1.-0.6180339887498949);
            inputSampleL += feedbackL*feedbackDirect;",
        )?;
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
            const double x{channel} = ac{channel}*direct + ac{other}*cross;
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
    physical_air(name, source)?;
    // Preserve the original clock updates and head positions.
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
    host_voices(name, source)
}

// Keep the original eight heads and mirrored addressing. At host
// rate the one-second delay and its splice buffers need more storage.
fn host_voices(name: &str, source: &mut String) -> io::Result<()> {
    replace(
        name,
        source,
        "overallscale *= getSampleRate();",
        1,
        "overallscale = 1.;",
    )?;
    check_occurrences(name, source, "int width = 2300;", 1)?;
    check_occurrences(name, source, "double adjust = 1100;", 1)?;
    replace(
        name,
        source,
        "for(count = 0; count < 8; count++) {positionL[count] += speedL; positionR[count] += speedR;}",
        1,
        "const double stepL=1.+(speedL-1.)/motionScale, stepR=1.+(speedR-1.)/motionScale;
         for(count=0;count<8;count++){positionL[count]+=stepL;positionR[count]+=stepR;}",
    )?;
    if name == "Doublelay" {
        replace(
            name,
            source,
            "if (dcount < 1 || dcount > 48005) dcount = 48005;",
            1,
            "static double dL[192001]={},dR[192001]={};
            if (dcount < 1 || dcount > 192000) dcount = 192000;",
        )?;
        replace(name, source, "(int)(48000.0*delayTrim)", 2, "44099")?;
        for ch in ['L', 'R'] {
            let read = format!(
                "inputSample{ch} = d{ch}[count+delay{ch}-((count+delay{ch}>48005)?48005:0)];"
            );
            replace(name,source,&read,1,&format!("
                static SettingFade tap{ch};
                tap{ch}.follow(delay{ch},getSampleRate());
                auto read{ch}=[&](int age) {{
                    return TimedHistory::precise(age*motionScale,motionScale,[&](int i){{
                        return d{ch}[(count+i-1)%192000+1];
                    }});
                }};
                inputSample{ch}=read{ch}(tap{ch}.a)*(1.-tap{ch}.mix)+read{ch}(tap{ch}.b)*tap{ch}.mix;"))?;
        }
    }
    Ok(())
}

const ARM: &str = r"
            static int elapsed[2] = {};
            static double mix[2] = {-1, -1};
            const int window = int(round(adjust*motionScale));
            for (int side = 0; side < 2; ++side) {
                if (elapsed[side]) continue;
                const int head = side ? activeR : activeL;
                const int writer = side ? lastcountR : lastcountL;
                const double *pos = side ? lastpositionR : lastpositionL;
                double *score = side ? trackingR : trackingL;
                const double speed = side ? stepR : stepL;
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
                const double *heads=side ? positionR : positionL;
                static TimedHistory recorded[2];
                static double movement[2]={};
                movement[side]=fmin(width,movement[side]+fabs((side?stepR:stepL)-1.));
                auto &line=recorded[side];
                line.data.push_back(p[writer]);
                auto read=[&](int age){return line.preciseHead(age*motionScale,motionScale);};
                // Read the two adjacent, curvature-corrected tap centers.
                // At age two the next triplet would straddle the writer.
                auto tap=[&](int age,double f) {
                    const double a=read(age), b=read(age-1), c=read(age-2);
                    const double q=(a-b-(b-c))/50.;
                    const double r=age==2 ? q : (b-c-(c-read(age-3)))/50.;
                    return .5*(a*(1-f)+b+c*f-(q*(1-f)+r*f));
                };
                for(int i=0;i<8;++i){
                    if (i!=head && (!elapsed[side] || score[i]<0.)) continue;
                    int age=(writer-int(heads[i])+width)%width;
                    const double fraction=heads[i]-floor(heads[i]);
                    if(age>=2) {
                        taps[i]=tap(age,fraction);
                        if(i==head) mix[side]=-1;
                    } else {
                        const double span=fmax(std::numeric_limits<float>::epsilon(),movement[side])/width;
                        const double t=age==0 ? fmin(1.,fraction/span) : 0.;
                        const double target=32*t*t*(3.-2.*t);
                        double level=i==head ? mix[side] : -1.;
                        if(level<0.) level=target;
                        else level+=std::clamp(target-level,-1./motionScale,1./motionScale);
                        if(i==head) mix[side]=level;
                        const double recent=tap(2,1.);
                        const double old=tap(width+age,fraction);
                        taps[i]=recent*(1.-level/32.)+old*(level/32.);
                    }
                }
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
                    const double t = double(tick-window)/window;
                    const double gain = t*t*(3-2*t);
                    y = y*(1-gain) + taps[next]*gain;
                }
                if (tick == window*2) { head = next; tick = 0; }
                else if (tick) ++tick;
                if (side) inputSampleR = y; else inputSampleL = y;
            }";

fn emphasis(name: &str, source: &mut String, mut ramp: String) -> io::Result<()> {
    ramp.push_str(
        "double gain=(9.*overallscale)/(8.+overallscale);
                   double decay=(8.-overallscale)/(8.+overallscale);",
    );
    for ch in ['L', 'R'] {
        let old = format!("airFactor{ch} = airPrev{ch} - inputSample{ch};");
        let begin = if ch == 'L' { ramp.as_str() } else { "" };
        replace(
            name,
            source,
            &old,
            1,
            &format!("{begin} airFactor{ch} = (airPrev{ch}-inputSample{ch})*gain;"),
        )?;
    }
    replace(name, source, "*= 7.0/9.0;", 4, "*= decay;")?;
    Ok(())
}

fn physical_air(name: &str, source: &mut String) -> io::Result<()> {
    let start = unique_offset(name, source, "airFactorL = airPrevL - inputSampleL;")?;
    let end = unique_offset(name, source, "inputSampleR += airFactorR;")?
        + "inputSampleR += airFactorR;".len();
    let old = source
        .get(start..end)
        .ok_or_else(|| source_changed(name, "Vibrato emphasis"))?;
    check_occurrences(name, old, "*= 7.0/9.0;", 4)?;
    let head = "double motionScale=(1./44100.)*getSampleRate();
        if (motionScale==1.) {";
    // Check integer ratios against independent polyphase recurrences.
    // For other ratios use an all-pass section before 7/9 feedback.
    let tail = "} else {
        static double bank[2][6]={},out[2][2]={};
        auto emphasize=[&](double x, int ch) {
            const int n=int(motionScale);
            double *u=bank[ch],*y=out[ch];
            for (int i=5;i>0;--i) u[i]=u[i-1];
            double sample=u[n];
            const double fraction=motionScale-n;
            if(fraction<1./1024.) sample=u[n]*(1.-fraction)+u[n+1]*fraction;
            else {
                const int k=n-1;
                const double w=2.*M_PI*11520./getSampleRate(), v=2.*M_PI*19200./getSampleRate();
                const double p=sin(w)/tan(w*(motionScale-k)/2.);
                const double q=sin(v)/tan(v*(motionScale-k)/2.);
                const double r=(p-q)/(cos(w)-cos(v));
                const double a=1.-2./(1.+r), b=(q-r*cos(v))*(1.-a);
                u[0]=16.*x/9.;
                sample=a*u[k]+b*u[k+1]+u[k+2]-b*y[0]-a*y[1];
                if(!k)sample/=1.+a*7./9.;
            }
            y[1]=y[0]; y[0]=sample;
            u[0]=(16.*x-7.*sample)/9.;
            return sample;
        };
        inputSampleL=emphasize(inputSampleL,0);
        inputSampleR=emphasize(inputSampleR,1);
    }";
    source.replace_range(start..end, &format!("{head}{old}{tail}"));
    Ok(())
}

fn vibrato(name: &str, source: &mut String) -> io::Result<()> {
    physical_air(name, source)?;
    let start = unique_offset(
        name,
        source,
        "if (gcount < 1 || gcount > 8192) {gcount = 8192;}",
    )?;
    let end = unique_offset(name, source, "if (sweep > tupi)")?;
    let old = source
        .get(start..end)
        .ok_or_else(|| source_changed(name, "Vibrato sweep"))?;
    for marker in ["pL[count+2] *", "pR[count+2] *", "sweepB += speedB;"] {
        check_occurrences(name, old, marker, 1)?;
    }
    source.replace_range(
        start..end,
        r"static TapFade depthFade;
        static TimedHistory motionL,motionR;
        static double phase[2]={sweep,sweep};
        depthFade.select(depth,speed,getSampleRate());
        if(depthFade.start)phase[depthFade.b]=phase[depthFade.a];
        const double step=speedB/motionScale;
        const double fm=speedB*depthB*(sin(step/2)/sin(speedB/2))*sin(sweepB+(step-speedB)/2);
        auto offset=[&](int i) {
            double d=depthFade.x[i];
            double x=d+d*sin(phase[i]);
            phase[i]+=depthFade.y[i]/motionScale+fm;
            if(phase[i]>tupi)phase[i]-=tupi;
            if(phase[i]<0.)phase[i]+=tupi;
            return x;
        };
        const double a=offset(depthFade.a);
        const double b=depthFade.a==depthFade.b?a:offset(depthFade.b);
        auto readVibrato = [&](TimedHistory &history, double x) {
            history.data.push_back(x);
            double wet=history.curved(a,motionScale)*0.5;
            if(depthFade.a==depthFade.b)return wet;
            return wet*(1.-depthFade.mix)+history.curved(b,motionScale)*0.5*depthFade.mix;
        };
        inputSampleL=readVibrato(motionL,inputSampleL);
        inputSampleR=readVibrato(motionR,inputSampleR);
        sweepB += step; ",
    );
    Ok(())
}

pub(super) fn chorus(name: &str, source: &mut String) -> io::Result<()> {
    let ensemble = name == "Ensemble";
    let mut ramp = String::from(
        "static TapFade motion;
         static ControlRamp first,second;
         int span=int(0.002*getSampleRate());
         double tone=first.follow(",
    );
    ramp.push_str(if ensemble {
        "brighten,span),level=second.follow(wet,span); double brighten=tone,wet=level;"
    } else {
        "speed,span),level=second.follow(wet,span); double speed=tone,wet=level;"
    });
    emphasis(name, source, ramp)?;
    for ch in ['L', 'R'] {
        let d = format!("d{ch}");
        let f = if ensemble {
            "floffset"
        } else {
            "(offset-floor(offset))"
        };
        let old = format!("(({d}[count]-{d}[count+1])-({d}[count+1]-{d}[count+2]))/50");
        let next = format!("(({d}[count+1]-{d}[count+2])-({d}[count+2]-{d}[count+3]))/50");
        replace(
            name,
            source,
            &old,
            if name == "ChorusEnsemble" { 4 } else { 1 },
            &format!("(({old})*(1.-{f})+({next})*{f})"),
        )?;
    }
    if ensemble {
        return voices(name, source);
    }
    // Wet controls the modulation span as well as the final level.
    // The fixture applies the latter on the host return.
    replace(name, source, "if (wet !=1.0) {", 1, "if (false) {")?;
    replace(
        name,
        source,
        "speed *= overallscale;",
        1,
        "speed /= overallscale;",
    )?;
    replace(
        name,
        source,
        "int loopLimit = (int)(totalsamples * 0.499);",
        1,
        "int loopLimit = 36000;",
    )?;
    replace(name, source, " * loopLimit * ", 1, " * 8176. * ")?;
    let start = unique_offset(
        name,
        source,
        if name == "Chorus" {
            "offset = range +"
        } else {
            "offset = start[0] +"
        },
    )?;
    let end = unique_offset(name, source, "sweep += speed;")?;
    let mut body = source[start..end].to_owned();
    if name == "Chorus" {
        replace(
            name,
            &mut body,
            "count += (int)floor(offset);",
            1,
            "offset=offset*overallscale+(overallscale-1.)*0.5;
             count=gcount+1+(int)floor(offset);",
        )?;
    } else {
        replace(
            name,
            &mut body,
            "offset = std::max(1.0, offset);",
            4,
            "offset = std::max(1.0, offset);
             offset=(offset-1.)*overallscale+(overallscale-1.)*0.5+1.;",
        )?;
    }
    blend(
        source,
        start,
        end,
        &format!(
            "motion.select(range,modulation,getSampleRate());
         auto render = [&](int i) {{
             double range=motion.x[i],modulation=motion.y[i];
             double start[]={{range,range*2,range*3,range*4}};
             {body}
         }};"
        ),
        "",
    );
    Ok(())
}

fn voices(name: &str, source: &mut String) -> io::Result<()> {
    replace(name, source, "spd *= overallscale;", 1, "")?;
    let setup = unique_offset(name, source, "for(count = 1; count <= taps; count++)")?;
    let end = unique_offset(name, source, "while (--sampleFrames")?;
    let mut init = source[setup..end].to_owned();
    replace(
        name,
        &mut init,
        "spd / (1 + (count/taps))",
        1,
        "(spd/overallscale) / (1 + (count/taps))",
    )?;
    source.replace_range(setup..end, "");
    let start = unique_offset(
        name,
        source,
        "for(ensemble = 1; ensemble <= taps; ensemble++)",
    )?;
    let stop = unique_offset(name, source, "if (wet !=1.0) {")?;
    let mut body = source[start..stop].to_owned();
    replace(
        name,
        &mut body,
        "floffset = offset-floor(offset);",
        1,
        "offset=offset*overallscale+(overallscale-1.)*0.5; floffset=offset-floor(offset);",
    )?;
    replace(name, &mut body, "gcount--;", 1, "")?;
    blend(
        source,
        start,
        stop,
        &format!(
            "const double directL=tempL,directR=tempR;
         static double phase[2][49];
         if (motion.a<0) for(int j=1;j<=48;++j) phase[0][j]=sweep[j];
         motion.select(taps,spd,getSampleRate());
         if (motion.start) for(int j=1;j<=48;++j) phase[motion.b][j]=phase[motion.a][j];
         auto render = [&](int i) {{
             double taps=motion.x[i],spd=motion.y[i];
             double hapi=M_PI/taps,depth=0.002/spd;
             double tempL=directL,tempR=directR;
             auto& sweep=phase[i];
             {init}
             {body}
         }};"
        ),
        "gcount--;",
    );
    Ok(())
}

fn blend(source: &mut String, start: usize, end: usize, render: &str, after: &str) {
    source.replace_range(
        start..end,
        &format!(
            "{render}
         render(motion.a);
         if (motion.mix>0.) {{
             double a=inputSampleL,b=inputSampleR;
             render(motion.b);
             inputSampleL=inputSampleL*motion.mix+a*(1.-motion.mix);
             inputSampleR=inputSampleR*motion.mix+b*(1.-motion.mix);
         }}
         {after}
        "
        ),
    );
}

fn stereo_chorus(source: &mut String) -> io::Result<()> {
    let name = "StereoChorus";
    replace(
        name,
        source,
        "int cycleEnd = floor(overallscale);",
        1,
        "int cycleEnd=1;",
    )?;
    replace(
        name,
        source,
        "cycle++;",
        1,
        "static ParallelCorrection<2> converter(getSampleRate());
        converter.origin=converter.half;
        if(converter.capture(inputSampleL,inputSampleR,{0.,0.},{A,B})){
            static ControlRamp lfo; static TapFade heads;
            double target=pow(0.32+(float(converter.controls[0])/6),10);
            double depth=(float(converter.controls[1])/60)/target;
            heads.select(depth,0.,44100.);
            double speed=lfo.follow(target,88);
            cycle++;",
    )?;
    for (ch, init) in [('L', "double "), ('R', "")] {
        let offset = format!("{init}offset = depth + (depth * sin(sweep{ch}));");
        let i = unique_offset(name, source, &offset)?;
        let tail = format!("p{ch}[count+2]))/50);");
        let j = unique_offset(name, source, &tail)? + tail.len();
        check_occurrences(name, &source[i..j], "count += (int)floor(offset);", 1)?;
        let code=format!("auto read{ch}=[&](double depth){{
            double offset=depth+depth*sin(sweep{ch});
            int index=gcount+int(floor(offset));
            double f=offset-floor(offset);
            auto endpoint=[&](int k){{
                int64_t a=p{ch}[k], b=p{ch}[k+1], c=p{ch}[k+2];
                return a+b-((a-b)-(b-c))/50;
            }};
            return int64_t(endpoint(index)*(1.-f)+endpoint(index+1)*f)/16776704.;
        }};
        inputSample{ch}=read{ch}(heads.x[heads.a])*(1.-heads.mix)+read{ch}(heads.x[heads.b])*heads.mix;");
        source.replace_range(i..j, &code);
        replace(
            name,
            source,
            &format!("inputSample{ch} = ((double)(temp{ch}/16776704.0));"),
            1,
            "",
        )?;
    }
    let marker = if source.contains("//begin 32 bit stereo") {
        "//begin 32 bit stereo"
    } else {
        "//begin 64 bit stereo"
    };
    replace(
        name,
        source,
        marker,
        1,
        &format!(
            "converter.wet.push_back({{inputSampleL,inputSampleR}});
        }}
        double unusedL,unusedR;
        converter.output(inputSampleL,inputSampleR,unusedL,unusedR);
        {marker}"
        ),
    )
}
