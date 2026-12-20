//! Compare calibrated oscillators with the original equations, evaluating
//! only the control state or envelope on its documented time grid.
use super::replace;
use std::io;

pub(super) fn applies(name: &str) -> bool {
    matches!(
        name,
        "Noise"
            | "Dubly3"
            | "TremoSquare"
            | "Hombre"
            | "Flutter"
            | "Flutter2"
            | "Average"
            | "GrooveWear"
            | "CrunchyGrooveWear"
    )
}
pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    match name {
        "Noise" => replace(
            name,
            source,
            "if (decay == 0.001) decay = 0.1;",
            1,
            "{ double x=fmin(1.,D*100.);
               decay += (.1-decay)*(1.-x)*(1.-x)*(1.+2.*x); }",
        ),
        "Dubly3" => emphasis(name, source),
        "Average" | "AverMatrix" | "GrooveWear" | "CrunchyGrooveWear" => averages(name, source),
        "Galactic" | "Galactic3" => replace(
            name,
            source,
            "vibM += (oldfpd*drift);",
            1,
            "if(oldfpd==429496.7295) oldfpd=0.4294967295;
            vibM += (oldfpd*drift);",
        ),
        "GalacticVibe" | "Flutter" | "Flutter2" => playback(name, source),
        "Hombre" => hombre(source),
        "PocketVerbs" => {
            for ch in ['L', 'R'] {
                replace(
                    name,
                    source,
                    &format!("wetness *= peak{ch};"),
                    1,
                    "wetness = 1.;",
                )?;
            }
            pocket_modes(source)
        }
        "SoftClock" | "SoftClock2" | "SoftClock3" => clock(name, source),
        "TremoSquare" => {
            replace(
                name,
                source,
                "pow(A,4) / (50.0*overallscale)",
                1,
                "pow(A,4)*882.",
            )?;
            replace(
                name,
                source,
                "osc += increment; if (osc > 1.0) osc = 0.0;",
                1,
                "static bool started=false;
                 osc+=started?increment:increment*overallscale;
                 started=true;
                 if (osc >= getSampleRate()) osc -= getSampleRate();",
            )?;
            replace(name, source, "osc < 0.5", 4, "osc/getSampleRate() < 0.5")
        }
        "AutoPan" => pan(source),
        "RingModulator" | "RingModulatorMono" => {
            let quantities = if name.ends_with("Mono") {
                &[""][..]
            } else {
                &["L", "R"]
            };
            replace(name, source, ",5)/overallscale;", quantities.len(), ",5);")?;
            for ch in quantities {
                let x = format!("sinePos{ch} += inc{ch}");
                let remaining = if ch.is_empty() {
                    "nSampleFrames"
                } else {
                    "sampleFrames"
                };
                replace(
                    name,
                    source,
                    &x,
                    1,
                    &format!(
                        "sinePos{ch} += (!interpolate && {remaining}+1==inFramesToProcess ? inc{ch} : inc{ch}/overallscale)"
                    ),
                )?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

// Preserve both pole memories and reconstruct the one-design-sample
// offset in each dynamic pre-emphasis/de-emphasis tap pair.
fn emphasis(name: &str, source: &mut String) -> io::Result<()> {
    replace(name, source, "/overallscale;", 2, ";")?;
    for (stage, weight) in [("Enc", "1.152"), ("Dec", "1.372")] {
        for channel in ['L', 'R'] {
            let suffix = format!("{stage}{channel}");
            let input = format!("inputSample{channel}");
            let freq = format!("iir{stage}Freq");
            let low = format!("iir{suffix}");
            let gain = format!("comp{suffix}");
            let start = format!("{low} = (");
            replace(
                name,
                source,
                &start,
                1,
                &format!("PoleDelay low{suffix}({low},{input},{freq},getSampleRate()); {start}"),
            )?;
            replace(
                name,
                source,
                &format!("highPart += avg{suffix}; avg{suffix} = ({input}-{low})*{weight};"),
                1,
                &format!(
                    "static TimedHistory prior{suffix};
                prior{suffix}.data.push_back(({input}-{low})*{weight});
                highPart += prior{suffix}.head(overallscale,overallscale);"
                ),
            )?;
            let start = format!("{gain} = (");
            replace(
                name,
                source,
                &start,
                1,
                &format!(
                    "PoleDelay gain{suffix}({gain},dubly,{freq},getSampleRate(),false); {start}"
                ),
            )?;
        }
    }
    Ok(())
}

fn clock(name: &str, source: &mut String) -> io::Result<()> {
    replace(
        name,
        source,
        "overallscale *= getSampleRate();",
        1,
        "overallscale = 1.;",
    )?;
    replace(name, source, "getSampleRate()*60.0", 1, "44100.*60.0")?;
    replace(name, source, "getSampleRate() * 60.0", 1, "44100. * 60.0")?;
    replace(
        name,
        source,
        "barPos += units;",
        1,
        "static double left=44100.-getSampleRate(), prior=0.;
         left-=44100.;
         if(left<0.){
             left+=getSampleRate();
             prior=inc;
             barPos += units;",
    )?;
    replace(
        name,
        source,
        "sin(sinePos)*inc",
        1,
        "sin(renderPhase)*renderAmplitude",
    )?;
    let wrap = "if (sinePos > 6.283185307179586) sinePos -= 6.283185307179586;";
    replace(
        name,
        source,
        wrap,
        1,
        &format!(
            "{wrap}
        }}
        double fraction=left/getSampleRate();
        double renderAmplitude=inc+(prior-inc)*fraction;
        double renderPhase=sinePos-inc*fraction;"
        ),
    )
}

fn pan(source: &mut String) -> io::Result<()> {
    let name = "AutoPan";
    replace(
        name,
        source,
        "(pow(A,4)*0.01)/overallscale;",
        1,
        "pow(A,4)*0.01;",
    )?;
    replace(
        name,
        source,
        "rate += (oldfpd*drift);",
        1,
        "static double left=44100.-getSampleRate(), prior=0.;
         static uint32_t motionSeed=fpdL;
         left-=44100.;
         if(left<0.){
             left+=getSampleRate();
             prior=rate;
             rate += (oldfpd*drift);",
    )?;
    replace(
        name,
        source,
        "(fpdL*0.0000000000618)",
        2,
        "(motionSeed*0.0000000000618)",
    )?;
    replace(
        name,
        source,
        "rate = 0.0;",
        1,
        "rate = 0.0; prior-=6.283185307179586;",
    )?;
    replace(
        name,
        source,
        "inputSampleL *= (sin(rate)",
        1,
        "motionSeed ^= motionSeed<<13;
         motionSeed ^= motionSeed>>17;
         motionSeed ^= motionSeed<<5;
         }
         double panAngle=rate+(prior-rate)*(left/getSampleRate());
         static TapFade angle;
         angle.select(offset,0.,getSampleRate());
         inputSampleL *= (sin(panAngle)",
    )?;
    replace(
        name,
        source,
        "sin(rate+offset)",
        1,
        "angle.blend([&](double x){return sin(panAngle+x);})",
    )
}

fn playback(name: &str, source: &mut String) -> io::Result<()> {
    use super::unique_offset;
    replace(
        name,
        source,
        "overallscale *= getSampleRate();",
        1,
        "overallscale=1.;",
    )?;
    let (begin,end,update)=match name{
        "GalacticVibe"=>(
            "vibM += (oldfpd*drift);","//predelay that applies vibrato",
            "if(oldfpd==429496.7295) oldfpd=0.4294967295;
            vibM+=oldfpd*drift;
            if(vibM>2.*M_PI){vibM=0.; oldfpd=0.4294967295+motion.seedL*6.18e-11;}
            motion.move(256.-(sin(vibM)+1.)*127.,256.-(sin(vibM+M_PI/2.)+1.)*127.);"
        ),
        "Flutter"=>(
            "if (gcount < 0 || gcount > 999) gcount = 999;", "gcount--;",
            "double offset=depth+depth*pow(rateof,2)*sin(sweep);
             rateof=rateof*(1.-fluttertrim)+nextmax*fluttertrim;
             sweep+=rateof*fluttertrim;
             if(sweep>=2.*M_PI){sweep-=M_PI;nextmax=0.24+motion.seedL/double(UINT32_MAX)*0.74;}
             motion.move(offset,offset);"
        ),
        _=>(
            "if (gcount < 0 || gcount > 999) gcount = 999;", "gcount--;",
            "auto offset=[&](double &sweep,double &speed,uint32_t seed){
                double x=flutDepth+flutDepth*sin(sweep);
                sweep+=speed*flutFrequency;
                if(sweep>2.*M_PI){sweep-=2.*M_PI;speed=0.24+seed/double(UINT32_MAX)*0.74;}
                return x;};
             motion.move(offset(sweepL,nextmaxL,motion.seedL),offset(sweepR,nextmaxR,motion.seedR));"
        )
    };
    let i = unique_offset(name, source, begin)?;
    let j = unique_offset(name, source, end)? + end.len();
    let gain = match name {
        "Flutter" => "1.",
        "Flutter2" => {
            replace(name, source, "if (wet !=1.0) {", 1, "if (false) {")?;
            "wet"
        }
        _ => {
            replace(name, source, "if (wet != 1.0) {", 1, "if (false) {")?;
            "wet"
        }
    };
    source.replace_range(
        i..j,
        &format!(
            "static NativeHead motion;
        if(motion.advance(inputSampleL,inputSampleR,getSampleRate(),fpdL,fpdR)){{{update}}}
        motion.schedule(getSampleRate(),{gain});
        inputSampleL=motion.read(0,getSampleRate());
        inputSampleR=motion.read(1,getSampleRate());"
        ),
    );
    Ok(())
}

fn hombre(source: &mut String) -> io::Result<()> {
    use super::unique_offset;
    let name = "Hombre";
    let i = unique_offset(name, source, "slide = (slide * 0.9997)+(target*0.0003);")?;
    let end = "gcount--;";
    let j = unique_offset(name, source, end)? + end.len();
    source.replace_range(
        i..j,
        "static double left=0.;
        static TimedHistory nearL,nearR;
        static TapFade taps;
        left-=44100.;
        if(left<0.){left+=getSampleRate();slide=slide*0.9997+target*0.0003;}
        offsetA=pow(slide,2.)*77.+3.2;
        offsetB=3.85*offsetA+41.;
        taps.select(floor(offsetA),floor(offsetB),getSampleRate());
        auto tilt=[&](double sample, TimedHistory &track){
            track.data.push_back(sample);
            auto read=[&](double n){const double k=(1./44100.)*getSampleRate();return track.preciseHead(n*k,k);};
            auto mix=[&](int i){
                double a=taps.x[i],b=taps.y[i];
                double near=read(a)*0.391+read(a+1.)+read(a+2.)*0.391;
                double far=read(b)*0.918+read(b+7.)+read(b+14.)*0.918;
                return (sample+near*0.274-far*0.629)/4.;
            };
            if(taps.a==taps.b)return mix(taps.a);
            return mix(taps.a)*(1.-taps.mix)+mix(taps.b)*taps.mix;
        };
        inputSampleL=tilt(inputSampleL,nearL);
        inputSampleR=tilt(inputSampleR,nearR);",
    );
    Ok(())
}

// Keep the upstream accumulation order, including the twenty velocity
// samples. Rust can telescope their sum into the two oldest taps.
fn averages(name: &str, source: &mut String) -> io::Result<()> {
    use super::unique_offset;
    if name == "AverMatrix" {
        let start = unique_offset(name, source, "for (int x = 8; x >= 0; x--) {")?;
        let end = unique_offset(name, source, "bL[0][y] = previousPoleL")?;
        source.replace_range(
            start..end,
            "static TimedHistory l[11],r[11];
        l[y].data.push_back(inputSampleL);
        r[y].data.push_back(inputSampleR);
        for(int j=1;j<10;++j){
            bL[j][y]=l[y].averageTap(j,getSampleRate());
            bR[j][y]=r[y].averageTap(j,getSampleRate());
        }
        ",
        );
        return Ok(());
    }
    for ch in ['L', 'R'] {
        if name == "Average" {
            let start = unique_offset(name, source, &format!("b{ch}[9] = b{ch}[8];"))?;
            let end = unique_offset(name, source, &format!("b{ch}[0] = accumulatorSample{ch}"))?;
            source.replace_range(
                start..end,
                &format!(
                    "static TimedHistory track{ch};
                track{ch}.data.push_back(inputSample{ch});
                for(int i=1;i<10;++i)b{ch}[i]=track{ch}.averageTap(i,getSampleRate());
                "
                ),
            );
            continue;
        }
        for stage in ['a', 'b', 'c', 'd'] {
            let tap = format!("{stage}Mid{ch}");
            let start = unique_offset(name, source, &format!("{tap}[19] = {tap}[18];"))?;
            let end = unique_offset(name, source, &format!("{tap}[0] = accumulatorSample{ch}"))?;
            source.replace_range(start..end,&format!("static TimedHistory track{ch};
                track{ch}.data.push_back(inputSample{ch});
                {stage}MidPrev{ch}=track{ch}.averageTap(1,getSampleRate());
                for(int i=1;i<20;++i)
                    {tap}[i]=track{ch}.averageTap(i,getSampleRate())-track{ch}.averageTap(i+1,getSampleRate());
                "));
        }
    }
    Ok(())
}

// Use both original switch bodies for each mode. Only the cursors, the
// slots they are about to write and the adjacent taps can change during
// this frame. Restore them before the second run, then blend the writes.
fn pocket_modes(source: &mut String) -> io::Result<()> {
    super::blocks(
        "PocketVerbs",
        source,
        "switch (verbtype)\n\t\t{",
        2,
        |side, body| {
            use std::fmt::Write;
            let ch = ['L', 'R'][side];
            let mut cursors = String::new();
            let mut values = String::new();
            for letter in 'A'..='Z' {
                let lane = format!("{letter}{ch}");
                write!(cursors, "&alp{lane},&out{lane},").expect("write to string");
                write!(values, "&a{lane}[alp{lane}],&o{lane}[out{lane}],")
                    .expect("write to string");
                for tap in 1..=6 {
                    write!(values, "&d{lane}[{tap}],").expect("write to string");
                }
            }
            Ok(format!(
                r"{{
            static SettingFade mode;
            mode.follow(verbtype,44100.);
            auto process=[&](int verbtype){{
                switch(verbtype) {{ {body} }}
            }};
            if(mode.a==mode.b) process(mode.a);
            else {{
                int* index[] = {{{cursors}}};
                double* slot[] = {{&inputSample{ch},{values}}};
                int starts[sizeof(index)/sizeof(*index)];
                double before[sizeof(slot)/sizeof(*slot)], first[sizeof(slot)/sizeof(*slot)];
                for(size_t i=0;i<std::size(index);++i)starts[i]=*index[i];
                for(size_t i=0;i<std::size(slot);++i)before[i]=*slot[i];
                process(mode.a);
                for(size_t i=0;i<std::size(index);++i)*index[i]=starts[i];
                for(size_t i=0;i<std::size(slot);++i){{
                    first[i]=*slot[i]; *slot[i]=before[i];
                }}
                process(mode.b);
                for(size_t i=0;i<std::size(slot);++i)
                    *slot[i]=first[i]*(1.-mode.mix)+*slot[i]*mode.mix;
            }}
        }}"
            ))
        },
    )
}
