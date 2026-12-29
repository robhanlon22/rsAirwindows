//! Retain the pinned delay networks. Change their sample clock and
//! transition between integer settings at the rate of the actual network.
use super::{blocks, replace, unique_offset};
use std::io;

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    match name {
        "MV" | "MV2" => mv(name, source),
        "Galactic2" => galactic2(name, source),
        "kCyberCity" | "kRockstar" | "kRockstar2" | "VerbSevens" => stage(name, source),
        "PitchDelay" | "TapeDelay2" => transport(name, source),
        "kPlateA" | "kPlateB" | "kPlateC" | "kPlateD" | "kChamberAR" | "kCathedral"
        | "kCathedral2" => classic(name, source),
        "Cans" | "CansAW" | "Echojam" | "WoodenBox" | "WoodenChest" => resonator(name, source),
        "Infinity" => replace(
            name,
            source,
            "double drySampleR = inputSampleR;",
            1,
            "double drySampleR = inputSampleR;
        static ControlRamp roomMix;
        double w=roomMix.follow(wet,int(getSampleRate()*0.002)),wet=w;",
        ),
        "MatrixVerb" | "Reverb" => matrix(name, source),
        "VerbThic" | "VerbTiny" => wide(name, source),
        "kCathedral5" | "kStation" | "kAlienSpaceship" | "kGuitarHall2" | "kWoodRoom"
        | "kBeyond" | "kCathedral4" | "VerbSixes" | "TakeCare" | "kPlate140" | "kPlate240"
        | "kGuitarHall" | "kCathedral3" | "kCosmos" => subdivision(name, source),
        "CreamCoat" | "ClearCoat" | "CloudCoat" | "CrunchCoat" => coat(name, source),
        "Chamber" | "Chamber2" | "Verbity" | "Verbity2" | "Galactic" | "Galactic3" => {
            tank(name, source)
        }
        "StarChild" | "StarChild2" => grain(name, source),
        "BrightAmbience2" | "BrightAmbience3" => ambience(name, source),
        _ => Ok(()),
    }?;
    match name {
        "DeBez" | "kCathedral5" | "kStation" | "kAlienSpaceship" | "kWoodRoom" => {
            capture_fade(name, source)
        }
        "Cans" | "CansAW" | "Galactic2" => {
            // Restore the output clamp after the host-rate mix.
            let start = if name == "Galactic2" {
                "inputSampleL = (inputSampleL * wet) + (drySampleL * (1.0-wet));"
            } else {
                "inputSampleL = (inputSampleL*wet)+(drySampleL*(1.0-wet));"
            };
            let end = if name == "Galactic2" {
                "if (inputSampleR < -2.0) inputSampleR = -2.0;"
            } else {
                "if (inputSampleR < -1.0) inputSampleR = -1.0;"
            };
            let i = unique_offset(name, source, start)?;
            let j = unique_offset(name, &source[i..], end)?;
            source.replace_range(i..i + j + end.len(), "");
            Ok(())
        }
        "Infinity" | "MatrixVerb" | "Reverb" => {
            // Keep the input send and remove only the final dry mix.
            blocks(
                name,
                source,
                "if (wet !=1.0) {",
                1,
                |_, _| Ok(String::new()),
            )
        }
        _ => Ok(()),
    }
}

// Preserve both original capture algorithms. A change of integer
// division forks the source array, including the partially filled sum.
fn capture_fade(name: &str, source: &mut String) -> io::Result<()> {
    let (step, rate, bit, last) = if name == "DeBez" {
        (
            "rez",
            "44100.",
            "double bit=bits;",
            "bezF[bez_AvgOutSampR] = CBARfreq;",
        )
    } else {
        let end = if name == "kWoodRoom" {
            "inputSampleR = bezF[bez_IIRR] = (inputSampleR*derezFreq)+(bezF[bez_IIRR]*(1.0-derezFreq));"
        } else {
            "bezF[bez_AvgOutSampR] = CBARfreq;"
        };
        ("derezFreq", "44100.*derez/(stepped?1.+derez:1.)", "", end)
    };
    let save = if name == "DeBez" {
        "double bits=bit;"
    } else {
        ""
    };
    let first = unique_offset(name, source, &format!("bezF[bez_cycle] += {step};"))?;
    let end = unique_offset(name, source, last)? + last.len();
    let body = source
        .get(first..end)
        .ok_or_else(|| super::source_changed(name, "capture order"))?;
    source.replace_range(
        first..end,
        &format!(
            r"{{
            static MenuFade selector;
            static std::array<double,bez_total> histories[2];
            if(selector.from<0) std::copy_n(bezF,bez_total,histories[0].begin());
            static double variable, movingTrim;
            if(!steppedFreq) {{variable={step};movingTrim=bezFreqTrim;}}
            selector.prepare(steppedFreq?bezFreqFraction:0,{rate},histories);
            const double leftIn=inputSampleL, rightIn=inputSampleR;
            {save}
            auto run=[&](int period,int slot)->MenuFade::Frame {{
                auto &bezF=histories[slot];
                const bool steppedFreq=period>0;
                const double {step}=period?1./period:variable;
                const double bezFreqTrim=period?1.-{step}*(period/(period+1.)):movingTrim;
                double inputSampleL=leftIn,inputSampleR=rightIn;
                {bit}
                {body}
                return {{inputSampleL,inputSampleR}};
            }};
            auto y=run(selector.from,0);
            if(selector.from!=selector.to) y=selector.blend(y,run(selector.to,1));
            inputSampleL=y[0];inputSampleR=y[1];
        }}"
        ),
    );
    Ok(())
}

fn galactic2(name: &str, source: &mut String) -> io::Result<()> {
    replace(
        name,
        source,
        "overallscale *= getSampleRate();",
        1,
        "overallscale = 1.;",
    )?;
    let gain = "double inputGain = (inTrimA*temp)+(inTrimB*(1.0-temp));";
    replace(
        name,
        source,
        gain,
        1,
        "static ControlRamp input, balance;
        double inputGain = input.follow(inTrimB,int(0.002*getSampleRate()));",
    )?;
    replace(
        name,
        source,
        "double wet = (wetA*temp)+(wetB*(1.0-temp));",
        1,
        "double wet = balance.follow(wetB,int(0.002*getSampleRate()));",
    )?;
    let open = unique_offset(name, source, "if (inputGain < 1.0) {")?;
    let end = unique_offset(name, source, "if (stages > 0.858) {")?;
    source.replace_range(
        open..end,
        "static ControlRamp regeneration;
        const double targetRegen=regen;
        const double regen=regeneration.follow(targetRegen,88);\n",
    );
    replace(
        name,
        source,
        "double outSample;",
        1,
        "double outSample;
         inputSampleL *= inputGain; inputSampleR *= inputGain;",
    )?;
    // Each stereo switch shares one weight. The bypass assignments keep
    // the preceding input live even while the switch is fully off.
    for step in 1..=15 {
        let key = format!("if (stages > {:.3}) {{", f64::from(step) * 0.066);
        let count = if step % 3 == 2 { 2 } else { 1 };
        blocks(name, source, &key, count, |index, body| {
            let id = format!("damping{step}_{index}");
            let mut body = body.to_owned();
            super::check_occurrences(name, &body, " = outSample;", 2)?;
            for _ in 0..2 {
                let end = body.find(" = outSample;").expect("checked output");
                let target = body[..end]
                    .split_whitespace()
                    .last()
                    .ok_or_else(|| io::Error::other("missing damping target"))?;
                let assignment = format!(" = {target}*(1.-{id}) + outSample*{id};");
                body.replace_range(end..end + " = outSample;".len(), &assignment);
            }
            Ok(format!(
                "static BypassFade {id}Fade;
                const double {id}T = {id}Fade.follow(stages>{:.3},44100.);
                const double {id} = {id}T*{id}T*(3.-2.*{id}T);
                if ({id}>0.) {{{body}}}",
                f64::from(step) * 0.066
            ))
        })?;
    }
    on_clock(
        name,
        source,
        "inputSampleR *= inputGain;",
        "inputSampleL = (inputSampleL * wet) + (drySampleL * (1.0-wet));",
    )
}

fn stage(name: &str, source: &mut String) -> io::Result<()> {
    if name == "VerbSevens" {
        return Ok(());
    }
    let dry = "double drySampleR = inputSampleR;";
    let send = unique_offset(name, source, dry)? + dry.len();
    source.insert_str(send, super::LIMIT_SEND);
    replace(
        name,
        source,
        "//roomNoiseR governs",
        1,
        "roomNoiseL = std::clamp(roomNoiseL, -8., 8.);
         roomNoiseR = std::clamp(roomNoiseR, -2.*regenMax, 2.*regenMax);
         //roomNoiseR governs",
    )?;
    // The quiet-only rotation can leave all nine pairs at their old
    // positions indefinitely. Retain the original tap order in both paths.
    let start = unique_offset(name, source, "double earlyFloor =")?;
    let end = unique_offset(name, source, "inputSampleL = (bez[bez_SampL]);")?;
    source.replace_range(
        start..end,
        "ld3A=early[start+3]; ld3B=early[start+7]; ld3C=early[start+8];
         ld3D=early[start+2]; ld3E=early[start+4]; ld3F=early[start+6];
         ld3G=early[start]; ld3H=early[start+1]; ld3I=early[start+5];\n",
    );
    super::delays::early_positions(source, name)?;
    let mix = "inputSampleL = (inputSampleL * wet)+(drySampleL * (1.0-wet));";
    if name == "kRockstar2" {
        for (start, end, tag, rate) in [
            (
                "//begin just the distance filter, lowercase",
                "inputSampleL += earlyReflectionL;",
                "inner",
                "48000./bezFraction",
            ),
            ("if (prevDistance < distanceSteps)", mix, "outer", "48000."),
        ] {
            let start = unique_offset(name, source, start)?;
            let end = unique_offset(name, source, end)?;
            source.replace_range(
                start..end,
                &format!(
                    "static StageDistance {tag}L,{tag}R;
                 inputSampleL={tag}L.filter(inputSampleL,distanceSteps+double(distance),{rate});
                 inputSampleR={tag}R.filter(inputSampleR,distanceSteps+double(distance),{rate});\n"
                ),
            );
        }
    }
    Ok(())
}

fn transport(name: &str, source: &mut String) -> io::Result<()> {
    replace(
        name,
        source,
        "overallscale *= getSampleRate();",
        1,
        "overallscale = 1.;",
    )?;
    // Recalculate the original two sets of coefficients on the tape
    // clock. Leave flutter depth tied to the requested frequency.
    let start = unique_offset(name, source, "double K = tan(M_PI * regenFilterR[0]);")?;
    let stop = unique_offset(name, source, "double vibSpeed = ")?;
    let filters = source
        .get(start..stop)
        .ok_or_else(|| io::Error::other("tape filter boundaries"))?;
    let send = if name == "TapeDelay2" {
        "feedback"
    } else {
        "B"
    };
    let tone = format!(
        "
        static ControlRamp pitchTone, pitchQ, drive, modulation, send;
        const double timeTarget=baseSpeed, motionTarget=vibSpeed, sendTarget={send};
        double baseSpeed=drive.follow(timeTarget,88);
        double vibSpeed=modulation.follow(motionTarget,88);
        double {send}=send.follow(sendTarget,88);
        regenFilterL[0]=regenFilterR[0]=pitchTone.follow(pow(C,3)*0.4+0.0001,88);
        regenFilterL[1]=regenFilterR[1]=pitchQ.follow(pow(D,2)+0.01,88);
        {filters}
        cycle++;"
    );
    replace(name, source, "cycle++;", 1, &tone)?;
    let dry = "double drySampleR = inputSampleR;";
    let end = "if (fabs(*in2) < 1.18e-23) inputSampleR = 0.0;";
    if name == "TapeDelay2" {
        replace(
            name,
            source,
            "double drySampleL = inputSampleL;",
            1,
            "const double guardL=fpdL*1.18e-17,guardR=fpdR*1.18e-17; double drySampleL = inputSampleL;",
        )?;
        replace(
            name,
            source,
            dry,
            1,
            &format!(
                "{dry}
            if (fabs(*in1) < 1.18e-23) inputSampleL = 0.0;
            {end}"
            ),
        )?;
        replace(
            name,
            source,
            "cycle++;",
            1,
            "if(fabs(inputSampleL)<1.18e-23) inputSampleL=guardL;
             if(fabs(inputSampleR)<1.18e-23) inputSampleR=guardR;
             cycle++;",
        )?;
    } else {
        pitch_span(name, source)?;
        replace(
            name,
            source,
            "cycle++;",
            1,
            "if(fabs(inputSampleL)<1.18e-23) inputSampleL=0.;
             if(fabs(inputSampleR)<1.18e-23) inputSampleR=0.;
             cycle++;",
        )?;
    }
    super::automation::smooth(
        name,
        source,
        "double drySampleL = inputSampleL;",
        &["wet", "dry"],
    )?;
    on_clock(name, source, end, "if (wet < 1.0) {")
}

fn pitch_span(name: &str, source: &mut String) -> io::Result<()> {
    replace(
        name,
        source,
        "double speedL = baseSpeed;",
        1,
        "static TapFade span;
        span.select(vibDepth,0.,44100.);
        double speedL = baseSpeed;",
    )?;
    for ch in ['L', 'R'] {
        for phase in [format!("sweep{ch}"), format!("sweepOffset{ch}")] {
            replace(
                name,
                source,
                &format!("{phase}*vibDepth"),
                1,
                &format!("{phase}*span.x[span.a]"),
            )?;
        }
        let read = format!("pos = floor(newTapB); inputSample{ch} += d{ch}[pos]*tapAmplitudeB;");
        replace(
            name,
            source,
            &read,
            1,
            &format!(
                "{read}
            if(span.a!=span.b) {{
                auto sample=[&](double phase) {{
                    double p=delay{ch}-phase*span.x[span.b];
                    if(p<0.) p=fmin(88200.+p,nextafter(88200.,0.));
                    return d{ch}[int(p)];
                }};
                double next=sample(sweep{ch})*tapAmplitudeA + sample(sweepOffset{ch})*tapAmplitudeB;
                inputSample{ch}=inputSample{ch}*(1.-span.mix)+next*span.mix;
            }}"
            ),
        )?;
    }
    Ok(())
}

fn classic(name: &str, source: &mut String) -> io::Result<()> {
    // Keep the complete 44.1 kHz path, including each model’s final
    // nonlinearity or filter. Convert only the input and the wet return.
    replace(
        name,
        source,
        "overallscale *= getSampleRate();",
        1,
        "overallscale = 1.;",
    )?;
    if !matches!(name, "kCathedral" | "kCathedral2") {
        replace(
            name,
            source,
            "double downRate = getSampleRate()/cycleEnd;",
            1,
            "double downRate = 44100.;",
        )?;
    }
    super::automation::smooth(
        name,
        source,
        "double drySampleL = inputSampleL;",
        &["wet", "dry"],
    )?;
    on_clock(
        name,
        source,
        "double drySampleR = inputSampleR;",
        "if (wet < 1.0) {",
    )?;
    if name != "kCathedral2" {
        // The overload recovery detector sees the same input as the
        // tank. The outer drySample pair is still the host frame.
        replace(
            name,
            source,
            "cycle++;",
            1,
            "double drySampleL=inputSampleL, drySampleR=inputSampleR; cycle++;",
        )?;
    }
    Ok(())
}

fn mv(name: &str, source: &mut String) -> io::Result<()> {
    let first = if name == "MV2" {
        "cycle++;"
    } else {
        "inputSampleL += feedbackL;"
    };
    let start = unique_offset(name, source, first)?;
    let open = unique_offset(name, source, "inputSampleL += feedbackL;")?;
    let close = unique_offset(name, source, "inputSampleR = asin(inputSampleR);")?
        + "inputSampleR = asin(inputSampleR);".len();
    let end = unique_offset(name, source, "if (wet !=1.0) {")?;
    let mut tank = source[open..close].to_owned();
    // Retain each all-pass and its damping update in the original order.
    // A stage leaving the cascade keeps writing while it can still be heard.
    replace(name, &mut tank, "switch (stage){", 1, "{")?;
    replace(name, &mut tank, "case 27:", 1, "")?;
    for (n, letter) in (1..=26).rev().zip('A'..='Z') {
        replace(
            name,
            &mut tank,
            &format!("case {n}:"),
            1,
            &format!(
                "double dark{n} = taper(dark[{n}].follow(damp > {n},getSampleRate()));
             if (double use = taper(active[{n}].follow(stage >= {n},getSampleRate()))) {{
                double inL=inputSampleL, inR=inputSampleR;"
            ),
        )?;
        for ch in ['L', 'R'] {
            let dest = format!("a{letter}{ch}[alp{letter}]");
            replace(
                name,
                &mut tank,
                &format!("{dest} = inputSample{ch};"),
                1,
                &format!("{dest} = inputSample{ch}*use;"),
            )?;
        }
        blocks(
            name,
            &mut tank,
            &format!("if (damp > {n}) {{"),
            1,
            |_, body| {
                Ok(format!(
                    "if (double mix = dark{n}) {{
                double a=inputSampleL,b=inputSampleR;
                {body}
                inputSampleL = inputSampleL*mix + a*(1.-mix);
                inputSampleR = inputSampleR*mix + b*(1.-mix);
            }}"
                ))
            },
        )?;
        replace(
            name,
            &mut tank,
            &format!("//allpass filter {letter}"),
            1,
            "inputSampleL = inputSampleL*use + inL*(1.-use);
             inputSampleR = inputSampleR*use + inR*(1.-use);
             }",
        )?;
    }
    source.replace_range(
        start..end,
        &format!(
            "static BypassFade active[27],dark[27];
         auto taper=[](double v) {{ return v*v*(3.-2.*v); }};
         static ControlRamp gainRamp;
         static bool excited=false;
         if (excited || inputSampleL || inputSampleR) {{
             excited=true;
             double output=gainRamp.follow(gain,int(0.002*getSampleRate()));
             double gain=output;
             {tank}
         }}
        "
        ),
    );
    Ok(())
}

fn ambience(name: &str, source: &mut String) -> io::Result<()> {
    let third = name == "BrightAmbience3";
    let (input, setup, norm) = if third {
        // Recalculate the original bandpass with the actual update
        // frequency and the effective number of active taps.
        let i = unique_offset(
            name,
            source,
            "figureL[0] = figureR[0] = 1000.0/getSampleRate();",
        )?;
        let j = unique_offset(name, source, "while (--sampleFrames")?;
        let mut filter = source[i..j].to_owned();
        replace(
            name,
            &mut filter,
            "1000.0/getSampleRate()",
            1,
            "1000.0/44100.",
        )?;
        replace(
            name,
            &mut filter,
            "length*0.037",
            1,
            "((1.-m)*na+m*nb)*0.037",
        )?;
        source.replace_range(i..j, "");
        ("", filter, "cbrt")
    } else {
        (
            "inputSampleL=*in1; inputSampleR=*in2;",
            String::from(
                "double scale = sqrt(na+1)*(1.-m)+sqrt(nb+1)*m;
                       previousScale=std::max(scale,previousScale);",
            ),
            "sqrt",
        )
    };

    let step = unique_offset(
        name,
        source,
        if third {
            "cycle++;"
        } else {
            "double tempL = 0.0;"
        },
    )?;
    let begin = unique_offset(name, source, "double tempL = 0.0;")?;
    let end = unique_offset(name, source, "gcount--;")? + "gcount--;".len();
    let mix = unique_offset(name, source, "if (wet != 1.0) {")?;
    let mut body = source[begin..end].to_owned();

    // Execute the unchanged summation loop on each selected range.
    // Both read the same cursor after the single write for this tick.
    let i = unique_offset(name, &body, "for(int offset = start;")?;
    let last = format!("inputSampleR = tempR/{norm}(length);");
    let j = unique_offset(name, &body, &last)? + last.len();
    let sum = &body[i..j];
    let blend = format!(
        "auto reflect = [&](int count) {{
          auto read = [&](int start,int length) {{
            tempL=tempR=0.;
            {sum}
        }};
        read(fade.a/512,na);
        if (m>0.) {{
            double a=inputSampleL,b=inputSampleR;
            read(fade.b/512,nb);
            inputSampleL=inputSampleL*m + a*(1.-m);
            inputSampleR=inputSampleR*m + b*(1.-m);
          }}
        }};
        "
    );
    if !third {
        // The second version writes and reads at the host rate.
        // Keep its dry/wet mix and the per-frame feedback guard.
        body.replace_range(i..j, &format!("{blend} reflect(count);"));
        source.replace_range(
            step..mix,
            &format!(
                "static SettingFade fade;
             static ControlRamp returnRamp;
             {input}
             fade.follow(start*512+length,getSampleRate());
             int na=fade.a%512,nb=fade.b%512;
             double m=fade.mix;
             double level=returnRamp.follow(feedbackAmount,int(getSampleRate()*.002));
             double feedbackAmount=level;
             {setup}
             {body}
             "
            ),
        );
        return Ok(());
    }
    body.replace_range(
        i..j,
        &format!(
            "{blend}
        if (getSampleRate()!=44100.) {{
            reflect((count-4+32768)%32768);
            clock.push(inputSampleL,inputSampleR);
        }}
        reflect(count);
        if (getSampleRate()==44100.) clock.push(inputSampleL,inputSampleR);"
        ),
    );
    source.replace_range(
        step..mix,
        &format!(
            "static WetClock clock;
         static SettingFade fade;
         static ControlRamp returnRamp,wetRamp;
         {input}
         if (clock.tick(inputSampleL,inputSampleR,getSampleRate())) {{
             fade.follow(start*512+length,44100.);
             int na=fade.a%512,nb=fade.b%512;
             double m=fade.mix;
             double level=returnRamp.follow(feedbackAmount,88);
             double feedbackAmount=level;
             {setup}
             {body}
         }}
         clock.aligned(inputSampleL,inputSampleR);
         double wet=wetRamp.follow(D,int(getSampleRate()*0.002));
        "
        ),
    );
    Ok(())
}

// Keep the original prime table, tap accumulation order and two wear
// filters. A new spacing starts a second sweep at the current phase.
fn grain(name: &str, source: &mut String) -> io::Result<()> {
    let start = unique_offset(name, source, "int count;")?;
    let end = unique_offset(name, source, "while (--sampleFrames")?;
    let tune = &source[start + "int count;".len()..end];
    let setup = format!(
        "struct Grain {{
            int taps;
            float scale,pad;
            double weights[10];
            bool same(const Grain& b) const {{
                if (taps!=b.taps || scale!=b.scale) return false;
                for (int i=0;i<10;++i) if (weights[i]!=b.weights[i]) return false;
                return true;
            }}
        }} target{{rangeDirect,scaleDirect,outputPad}};
        for (int i=0;i<10;++i) target.weights[i]=factor[i];
        struct Voice {{
            Grain g{{}};
            int t[171]={{}},pitchCounter=2,increment=1,dutyCycle=1;
            bool resetWear=false;
            double wearL[11]={{}},wearR[11]={{}},wearLPrev=0.,wearRPrev=0.;
        }};
        static Voice voices[2];
        static SettingFade fade;
        static WetClock clock;
        static ControlRamp mix;
        auto configure = [&](Voice& v) {{
            bool retune=v.g.taps!=rangeDirect || v.g.scale!=scaleDirect;
            v.resetWear=retune && v.g.taps!=0;
            v.g=target;
            if (retune) {{
                int count;
                auto& t=v.t;
                {tune}
            }}
        }};
        "
    );
    source.replace_range(start..end, &setup);
    let write = unique_offset(name, source, "if (dCount < 0")?;
    let begin = if name == "StarChild2" {
        unique_offset(name, source, "cycle++;")?
    } else {
        write
    };
    let motion = unique_offset(name, source, "dutyCycle += 1;")?;
    let last = "inputSampleR /= outputPad;";
    let stop = unique_offset(name, source, last)? + last.len();
    let end = unique_offset(name, source, "drySampleL *= dryness;")?;
    let record = &source[write..motion];
    let mut taps = source[motion..stop].to_owned();
    replace(
        name,
        &mut taps,
        "inputSampleR = bufferR;",
        1,
        "inputSampleR = bufferR;
        if(v.resetWear) {
            for (auto &x:wearL) x=0.;
            for (auto &x:wearR) x=0.;
            wearLPrev=inputSampleL; wearRPrev=inputSampleR;
            v.resetWear=false;
        }",
    )?;
    let next = format!(
        "if (clock.tick(inputSampleL,inputSampleR,getSampleRate())) {{
            {record}
            if (fade.a<0) configure(voices[0]);
            int active=fade.a<0 ? 0 : fade.a;
            fade.follow(voices[active].g.same(target)?active:1-active,44100.);
            if (fade.start) {{
                voices[fade.b]=voices[fade.a];
                configure(voices[fade.b]);
            }}
            const int read=dCount-(getSampleRate()==44100. ? 0 : 4);
            auto render = [&](Voice& v) {{
                int count,dCount=read,rangeDirect=v.g.taps;
                float scaleDirect=v.g.scale,outputPad=v.g.pad;
                auto& t=v.t; auto& factor=v.g.weights;
                auto& pitchCounter=v.pitchCounter; auto& increment=v.increment;
                auto& dutyCycle=v.dutyCycle;
                auto& wearL=v.wearL; auto& wearR=v.wearR;
                auto& wearLPrev=v.wearLPrev; auto& wearRPrev=v.wearRPrev;
                {taps}
            }};
            render(voices[fade.a]);
            if (fade.mix>0.) {{
                double a=inputSampleL,b=inputSampleR;
                render(voices[fade.b]);
                inputSampleL=inputSampleL*fade.mix+a*(1.-fade.mix);
                inputSampleR=inputSampleR*fade.mix+b*(1.-fade.mix);
            }}
            clock.push(inputSampleL,inputSampleR);
        }}
        clock.aligned(inputSampleL,inputSampleR);
        double wetness=mix.follow(C,int(getSampleRate()*0.002));
        float dryness=1.-wetness;
        "
    );
    source.replace_range(begin..end, &next);
    Ok(())
}

// Run the original loop, including its tone filters and modulation, at
// its design rate. The original dry signal and dither run at host rate.
fn tank(name: &str, source: &mut String) -> io::Result<()> {
    let last = match name {
        "Verbity2" => 'Y',
        "Chamber2" => 'M',
        _ => 'L',
    };
    for n in 'A'..=last {
        let marker = format!("count{n}++; if (count{n} < 0 || count{n} > delay{n}) count{n} = 0;");
        let recall = name == "Chamber2";
        replace(
            name,
            source,
            &marker,
            1,
            &format!(
                "static RoomTape tape{n}; tape{n}.tick(count{n},delay{n},a{n}L,a{n}R,{recall});"
            ),
        )?;
    }
    replace(
        name,
        source,
        "overallscale *= getSampleRate();",
        1,
        "overallscale = 1.;",
    )?;
    let begin = "double drySampleR = inputSampleR;";
    let i = unique_offset(name, source, begin)? + begin.len();
    let j = unique_offset(name, source, "if (wet < 1.0) {")?;
    let body = &source[i..j];
    let balance = if name.starts_with("Galactic") {
        ""
    } else {
        "static ControlRamp roomMix;
        int span=int(getSampleRate()*0.002);
        double w=roomMix.follow(wet,span),wet=w;
        static ControlRamp direct;
        double d=direct.follow(dry,span),dry=d;"
    };
    source.replace_range(
        i..j,
        &format!(
            "static WetClock monitor;
        static uint32_t randL=fpdL,randR=fpdR;
        if (monitor.tick(inputSampleL,inputSampleR,getSampleRate())) {{
            uint32_t &fpdL=randL,&fpdR=randR;
            {body}
            monitor.push(inputSampleL,inputSampleR);
            for(auto s: {{&randL,&randR}}) {{ *s^=*s<<13; *s^=*s>>17; *s^=*s<<5; }}
        }}
        monitor.smooth(inputSampleL,inputSampleR);
        {balance}
        "
        ),
    );
    Ok(())
}

fn wide(name: &str, source: &mut String) -> io::Result<()> {
    let start = unique_offset(
        name,
        source,
        "derez = fmin(fmax(derez/overallscale,0.0001),1.0);",
    )?;
    let end = unique_offset(name, source, "double wider = D*2.0;")?;
    super::check_occurrences(
        name,
        &source[start..end],
        "double derezFreq = pow(C,2.0);",
        1,
    )?;
    source.replace_range(
        start..end,
        r"
        derez = fmax(0.0001,derez);
        double derezFreq = fmax(0.0001,pow(C,2.0));
        ",
    );
    super::automation::smooth(
        name,
        source,
        "double drySampleL = inputSampleL;",
        &["reg4n", "attenuate", "derez", "derezFreq", "wider", "wet"],
    )?;
    for (clock, speed, trim, scale) in [
        ("bez", "derez", "bezTrim", "*attenuate"),
        ("bezF", "derezFreq", "bezFreqTrim", ""),
    ] {
        let start = unique_offset(name, source, &format!("{clock}[bez_cycle] += {speed};"))?;
        let reset = format!("{clock}[bez_cycle] = 0.0;");
        let end = unique_offset(name, source, &reset)? + reset.len();
        let block = &source[start..end];
        super::check_occurrences(name, block, &format!("if ({clock}[bez_cycle] > 1.0)"), 1)?;
        source.replace_range(
            start..end,
            &format!(
                r"
            CaptureInterval {speed}Time({clock}[bez_cycle],{speed},getSampleRate());
            double {speed}InputL=inputSampleL{scale}, {speed}InputR=inputSampleR{scale};
            {clock}[bez_SampL]+={speed}InputL*{speed}Time.current;
            {clock}[bez_SampR]+={speed}InputR*{speed}Time.current;
            if ({speed}Time.ready) {{
        "
            ),
        );
        for ch in ["L", "R"] {
            replace(
                name,
                source,
                &format!("{clock}[bez_Samp{ch}] = 0.0;"),
                1,
                &format!("{clock}[bez_Samp{ch}] = {speed}Input{ch} * {speed}Time.next;"),
            )?;
        }
        replace(
            name,
            source,
            &format!("{clock}[bez_cycle]*{trim}"),
            1,
            &format!("{clock}[bez_cycle]"),
        )?;
    }
    Ok(())
}

fn matrix(name: &str, source: &mut String) -> io::Result<()> {
    replace(
        name,
        source,
        "getSampleRate()",
        if name == "MatrixVerb" { 2 } else { 1 },
        "44100.",
    )?;
    let begin = "double drySampleR = inputSampleR;";
    let i = unique_offset(name, source, begin)? + begin.len();
    let j = unique_offset(name, source, "if (wet !=1.0) {")?;
    let body = &source[i..j];
    source.replace_range(
        i..j,
        &format!(
            "static ControlRamp roomMix;
        double w=roomMix.follow(wet,int(getSampleRate()*0.002)),wet=w;
        if(monitor.tick(inputSampleL,inputSampleR,getSampleRate())) {{
            double drySampleL=inputSampleL, drySampleR=inputSampleR;
            {body}
            monitor.push(inputSampleL,inputSampleR);
        }}
        monitor.smooth(inputSampleL,inputSampleR);
        "
        ),
    );
    replace(
        name,
        source,
        "while (--sampleFrames >= 0)",
        1,
        "static WetClock monitor; while (--sampleFrames >= 0)",
    )
}

fn resonator(name: &str, source: &mut String) -> io::Result<()> {
    // Echojam's original speed exponent already accounts for the host.
    if name != "Echojam" {
        replace(
            name,
            source,
            "overallscale *= getSampleRate();",
            1,
            "overallscale = 1.;",
        )?;
    }
    if name == "CansAW" {
        super::automation::smooth(
            name,
            source,
            "double drySampleL = inputSampleL;",
            &["wet", "crossfade"],
        )?;
        return on_clock(
            name,
            source,
            "double drySampleR = inputSampleR;",
            "inputSampleL = (inputSampleL*wet)",
        );
    }
    let mut select = String::new();
    blocks(
        name,
        source,
        "if (clearcoat != prevclearcoat) {",
        1,
        |_, body| {
            select.push_str(body);
            Ok(String::new())
        },
    )?;
    if name == "Cans" {
        return headphones(source, &select);
    }
    let dual = name == "WoodenBox";
    let (prefix, regen) = if dual {
        ("g4", "reg4n")
    } else {
        ("f", "regen")
    };
    super::automation::smooth(
        name,
        source,
        "double drySampleL = inputSampleL;",
        &["wet", "derez", regen],
    )?;
    let swap = if dual { ["R", "L"] } else { ["L", "R"] };
    let start = unique_offset(name, source, "bez[bez_cycle] += derez;")?;
    let reset = "bez[bez_cycle] = 0.0;";
    let end = unique_offset(name, source, reset)? + reset.len();
    for (side, tap) in ["L", "R"].into_iter().zip(swap) {
        super::check_occurrences(
            name,
            &source[start..end],
            &format!("bez[bez_Samp{side}] += (inputSample{tap}*derez);"),
            1,
        )?;
    }
    let [l, r] = swap;
    let capture_rate = if name == "Echojam" {
        "44100."
    } else {
        "getSampleRate()"
    };
    source.replace_range(
        start..end,
        &format!(
            "static BypassFade pattern;
         static int chosen=-1;
         double level=pattern.follow(chosen<0 || chosen==clearcoat,getSampleRate()*0.5);
         if(chosen<0 || (chosen!=clearcoat && level==0.)) {{
             chosen=clearcoat;
             {select}
             {prefix}AL={prefix}BL={prefix}CL={prefix}DL=0.;
             {prefix}DR={prefix}HR={prefix}LR={prefix}PR=0.;
             for(double &v:bez) v=0.;
             bez[bez_cycle]=1.;
         }}
         CaptureInterval interval(bez[bez_cycle],derez,{capture_rate});
         double carryL=inputSample{l}*interval.next,carryR=inputSample{r}*interval.next;
         bez[bez_SampL]+=inputSample{l}*interval.current;
         bez[bez_SampR]+=inputSample{r}*interval.current;
         if(interval.ready) {{"
        ),
    );
    for side in ["L", "R"] {
        replace(
            name,
            source,
            &format!("bez[bez_Samp{side}] = 0.0;"),
            1,
            &format!("bez[bez_Samp{side}]=carry{side};"),
        )?;
        replace(
            name,
            source,
            &format!("(inputSample{side} * wet)"),
            1,
            &format!("(inputSample{side} * level * wet)"),
        )?;
    }
    replace(name, source, "bez[bez_cycle]*bezTrim", 1, "bez[bez_cycle]")
}

fn headphones(source: &mut String, select: &str) -> io::Result<()> {
    let name = "Cans";
    // At zero gain the allpass is the original plain delay. Ramp both
    // appearances of the coefficient on the internal stereo clock.
    replace(name, source, "0.618033988749894848204586", 64, "pass")?;
    for n in 0..16 {
        let header = format!("if (diffuse < {n}) {{");
        replace(
            name,
            source,
            &header,
            1,
            &format!(
                "pass=0.618033988749894848204586*stages[{n}].follow(diffuse>={n},22050.);
             if(pass==0.) {{"
            ),
        )?;
    }
    super::automation::smooth(
        name,
        source,
        "double drySampleL = inputSampleL;",
        &["wet", "crossfade"],
    )?;
    for prefix in ["In", "Out", "FA", "FB", "FC", "FD"] {
        for side in ["L", "R"] {
            let state = format!("iir{prefix}{side}");
            super::cuts::discharge(
                name,
                source,
                &format!("{state} = ("),
                "iirAmt",
                std::iter::once(state),
            )?;
        }
    }
    let begin = "double drySampleR = inputSampleR;";
    let i = unique_offset(name, source, begin)? + begin.len();
    let end = "inputSampleL = (inputSampleL*wet)";
    let j = unique_offset(name, source, end)?;
    let body = &source[i..j];
    source.replace_range(
        i..j,
        &format!(
            "static BypassFade pattern,stages[16];
         static WetClock monitor;
         static int chosen=-1;
         double level=pattern.follow(chosen<0||chosen==clearcoat,getSampleRate()*0.5);
         if(chosen<0||(chosen!=clearcoat&&level==0.)) {{
             chosen=clearcoat;
             {select}
             iirInL=iirInR=iirOutL=iirOutR=0.;
             iirFAL=iirFBL=iirFCL=iirFDL=iirFAR=iirFBR=iirFCR=iirFDR=0.;
             feedbackAL=feedbackBL=feedbackCL=feedbackDL=0.;
             feedbackAR=feedbackBR=feedbackCR=feedbackDR=0.;
             for(double &v:bez) v=0.;
             bez[bez_cycle]=1.;
             monitor=WetClock{{}};
         }}
         if(monitor.tick(inputSampleL,inputSampleR,getSampleRate())){{
             double pass;
             {body}
             monitor.push(inputSampleL,inputSampleR);
         }}
         monitor.smooth(inputSampleL,inputSampleR);
         inputSampleL*=level; inputSampleR*=level;
         "
        ),
    );
    Ok(())
}

fn subdivision(name: &str, source: &mut String) -> io::Result<()> {
    replace(
        name,
        source,
        "overallscale *= getSampleRate();",
        1,
        "overallscale=1.;",
    )?;
    if matches!(name, "kBeyond" | "kCathedral4" | "kPlate140" | "kPlate240") {
        // A zero rate selects the slowest valid subdivision. Avoid
        // converting an infinite reciprocal to an integer.
        replace(
            name,
            source,
            "((int)(1.0/derez))",
            1,
            "((int)(1.0/fmax(derez,0.0005)))",
        )?;
    }
    if name == "TakeCare" {
        for parameter in ["derez", "out"] {
            let a = format!("{parameter}A");
            let b = format!("{parameter}B");
            let current =
                format!("double {parameter} = ({a} == {b} ? {b} : ({a}*temp)+({b}*(1.0-temp)));");
            let fixed = format!(
                "static ControlRamp {parameter}Ramp; double {parameter}={parameter}Ramp.follow({b},int(getSampleRate()*0.002));"
            );
            replace(name, source, &current, 1, &fixed)?;
        }
    }
    match name {
        "TakeCare" => on_clock(
            name,
            source,
            "double wet = (wetA == wetB ? wetB : (wetA*temp)+(wetB*(1.0-temp)));",
            "if (out != 1.0) {",
        ),
        "VerbSixes" => on_clock(name, source, "inputSampleR = fpdR * 1.18e-37;", "//begin "),
        _ => {
            let (controls, end) = if matches!(name, "kGuitarHall" | "kCathedral3") {
                (&["wet", "dry"][..], "if (wet < 1.0) {")
            } else if name.starts_with("kPlate") || name == "CreamCoat" {
                (
                    &["wet", "dry"][..],
                    "if (inputSampleL > 1.0) inputSampleL = 1.0;",
                )
            } else {
                (
                    &["wet"][..],
                    "inputSampleL = (inputSampleL * wet)+(drySampleL * (1.0-wet));",
                )
            };
            super::automation::smooth(name, source, "double drySampleL = inputSampleL;", controls)?;
            let start = if name == "CreamCoat" {
                "if (fabs(*in2)<1.18e-23) inputSampleR = 0.;"
            } else {
                "double drySampleR = inputSampleR;"
            };
            on_clock(name, source, start, end)?;
            if matches!(
                name,
                "kCathedral5"
                    | "kStation"
                    | "kAlienSpaceship"
                    | "kGuitarHall2"
                    | "kWoodRoom"
                    | "kBeyond"
                    | "kCathedral4"
                    | "kCosmos"
            ) {
                let law = if name == "kWoodRoom" {
                    "pow(early,2.)"
                } else {
                    "early"
                };
                let tick = "uint32_t &fpdL=randL,&fpdR=randR;";
                replace(
                    name,
                    source,
                    tick,
                    1,
                    &format!(
                        "{tick}
                    static GainRamp send;
                    const double early=float(send.follow(D,88));
                    const double earlyLoudness={law};"
                    ),
                )?;
            }
            Ok(())
        }
    }
}

// The caller leaves the host-rate dry path outside these markers.
fn on_clock(name: &str, source: &mut String, before: &str, after: &str) -> io::Result<()> {
    let start = unique_offset(name, source, before)? + before.len();
    let end = unique_offset(name, source, after)?;
    let body = source
        .get(start..end)
        .ok_or_else(|| io::Error::other(format!("{name}: wet clock bounds")))?;
    source.replace_range(
        start..end,
        &format!(
            "
        static WetClock monitor;
        static uint32_t randL=fpdL,randR=fpdR;
        if(monitor.tick(inputSampleL,inputSampleR,getSampleRate())){{
            uint32_t &fpdL=randL,&fpdR=randR;
            {body}
            monitor.push(inputSampleL,inputSampleR);
            for(auto s: {{&randL,&randR}}) {{ *s^=*s<<13; *s^=*s>>17; *s^=*s<<5; }}
        }}
        monitor.smooth(inputSampleL,inputSampleR);
        "
        ),
    );
    Ok(())
}

fn coat(name: &str, source: &mut String) -> io::Result<()> {
    let key = if name == "CloudCoat" {
        "cloudcoat"
    } else {
        "clearcoat"
    };
    let mut select = String::new();
    blocks(
        name,
        source,
        &format!("if ({key} != prev{key}) {{"),
        1,
        |_, body| {
            select.push_str(body);
            Ok(String::new())
        },
    )?;
    let mix = "if (wet < 1.0) {";
    let start = "double drySampleR = inputSampleR;";
    let clear = if name == "CreamCoat" {
        subdivision(name, source)?;
        "for(double &v:bez) v=0.; bez[bez_cycle]=1.;"
    } else {
        replace(
            name,
            source,
            "overallscale *= getSampleRate();",
            1,
            "overallscale = 1.;",
        )?;
        super::automation::smooth(
            name,
            source,
            "double drySampleL = inputSampleL;",
            &["wet", "dry"],
        )?;
        match name {
            "CrunchCoat" => {
                replace(
                    name,
                    source,
                    "derez*getSampleRate() >= 1.",
                    1,
                    "derez*44100. >= 1.",
                )?;
                replace(
                    name,
                    source,
                    "++idleFrames == 2048) {",
                    1,
                    "++idleFrames == 2048) { monitor=WetClock{};",
                )?;
                on_clock(
                    name,
                    source,
                    "if (idleFrames < 2048) {",
                    "inputSampleL *= roomFade;",
                )?;
                "lastTwoL=lastTwoR=lastRefL=lastRefR=lastStepL=lastStepR=0.;
                 cycle=1.; lastVerb=0.001;"
            }
            "CloudCoat" => {
                on_clock(name, source, start, "inputSampleL *= sqrt(gaintrim);")?;
                "avgAL=avgBL=avgCL=avgDL=avgDR=avgHR=avgLR=avgPR=0.;
                 prevMulchAL=prevMulchAR=0.;"
            }
            _ => {
                on_clock(name, source, start, mix)?;
                "prevMulchAL=prevMulchAR=0.;
                 subAL=subBL=subCL=subDL=subAR=subBR=subCR=subDR=0.;"
            }
        }
    };
    replace(name, source, "static WetClock monitor;", 1, "")?;
    replace(
        name,
        source,
        start,
        1,
        &format!(
            "{start}
         static WetClock monitor;
         static BypassFade transition;
         static int chosen=-1;
         double level=transition.follow(chosen<0||chosen=={key},getSampleRate());
         if(chosen<0||(chosen!={key}&&level==0.)){{
            chosen={key};
            {select}
            feedbackAL=feedbackBL=feedbackCL=feedbackDL=0.;
            feedbackDR=feedbackHR=feedbackLR=feedbackPR=0.;
            monitor=WetClock{{}};
            {clear}
         }}"
        ),
    )?;
    replace(
        name,
        source,
        mix,
        1,
        &format!("inputSampleL *= level; inputSampleR *= level; {mix}"),
    )
}
