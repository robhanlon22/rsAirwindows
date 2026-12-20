//! Keep the original integer-scale taps, stereo filters and allpass rings
//! in the reference host. Patch each precision independently.
use super::{check_occurrences, replace, unique_offset};
use std::io;

pub(super) fn applies(name: &str) -> bool {
    matches!(
        name,
        "StudioTan" | "Ditherbox" | "Monitoring" | "Monitoring2" | "Monitoring3"
    )
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    match name {
        "StudioTan" => studio_tan(source),
        "Ditherbox" => ditherbox(source),
        "Monitoring" | "Monitoring2" | "Monitoring3" => monitor(name, source),
        _ => Ok(()),
    }
}

fn studio_tan(source: &mut String) -> io::Result<()> {
    let name = "StudioTan";
    let selector = "switch ((VstInt32)( A * 5.999 ))";
    replace(
        name,
        source,
        selector,
        1,
        "int selected = (VstInt32)( A * 5.999 ); switch (selected)",
    )?;
    // The C++ processor keeps its audio in quantizer units. Convert both
    // stored taps on a word-length change and clear the previous mode's error.
    let setup = r"double units = highres ? 8388608.0 : 32768.0;
    if (selected != lastMode) {
        noiseShapingL = noiseShapingR = 0.0;
        lastMode = selected;
    }
    double amount = brightfloor ? .8 : .11;
    double weight = getSampleRate()==44100. ? 1. : (1.-pow(1.-amount,44100./getSampleRate()))/amount;
    while (--sampleFrames >= 0)";
    replace(name, source, "while (--sampleFrames >= 0)", 1, setup)?;
    replace(
        name,
        source,
        "if (benford) {",
        1,
        r"inputSampleL = tapL.push(inputSampleL/units,getSampleRate())*units;
        inputSampleR = tapR.push(inputSampleR/units,getSampleRate())*units;
        lastSample2L = tapL.older*units; lastSample2R = tapR.older*units;
        double pendingL = lastSampleL = tapL.center*units, pendingR = lastSampleR = tapR.center*units;
        if (!tapL.ready) {
            outputSampleL = outputSampleR = 0.0;
            lastSampleL = inputSampleL; lastSampleR = inputSampleR;
        } else if (benford) {
            lastSample2L = pendingL; lastSample2R = pendingR;
            lastSampleL = inputSampleL; lastSampleR = inputSampleR;
            inputSampleL = pendingL; inputSampleR = pendingR;",
    )?;
    for side in ['L', 'R'] {
        let add = format!("noiseShaping{side} += outputSample{side};");
        let subtract = format!("noiseShaping{side} -= lastSample{side};");
        let error = format!(
            "noiseShaping{side} += weight*(outputSample{side} - pending{side}); tap{side}.past[0]=lastSample{side}/units;"
        );
        replace(name, source, &add, 1, &error)?;
        replace(name, source, &subtract, 1, "")?;
    }
    Ok(())
}

fn clear_subs() -> String {
    ['L', 'R']
        .into_iter()
        .flat_map(|side| ('A'..='Z').map(move |stage| format!("iirSample{stage}{side} = 0.0;")))
        .collect()
}

fn ditherbox(source: &mut String) -> io::Result<()> {
    let name = "Ditherbox";
    let start = unique_offset(name, source, "case 12:")?;
    let end = unique_offset(name, source, "case 14:")?;
    let mut slew = source
        .get(start..end)
        .ok_or_else(|| super::source_changed(name, "reordered monitor modes"))?
        .to_owned();
    // Keep lastSample for Paul. Give the envelope and the input different slots.
    for side in ['L', 'R'] {
        let slot = format!("lastSample{side}");
        check_occurrences(name, &slew, &slot, 2)?;
        check_occurrences(name, &source[end..], &slot, 2)?;
        let store = format!("{slot} = inputSample{side};");
        replace(name, &mut slew, &store, 1, "")?;
        slew = slew.replace(&slot, &format!("before{side}"));
        let envelope = source[end..].replace(&slot, &format!("envelope{side}"));
        source.replace_range(end.., &envelope);
    }
    source.replace_range(start..end, &slew);
    // Run a maximum of two original listening cases, before the
    // selected native quantizer. Stale audio must not survive a re-entry.
    let start = unique_offset(name, source, "case 12:")?;
    let end = unique_offset(name, source, "flip = !flip;")?;
    let end = source
        .get(start..end)
        .and_then(|s| s.rfind('}'))
        .map(|i| i + start)
        .ok_or_else(|| super::source_changed(name, "missing dither switch"))?;
    let mut paths = source[start..end].to_owned();
    source.replace_range(start..end, "");
    for c in ["L", "R"] {
        let read = format!("smoother *= fabs(envelope{c});");
        replace(
            name,
            &mut paths,
            &read,
            1,
            &format!(
                "envelope{c}=env{c}.previous(getSampleRate()); outSample{c}=out{c}.previous(getSampleRate()); {read}"
            ),
        )?;
        let write = format!("outSample{c} = silhouette;");
        replace(
            name,
            &mut paths,
            &write,
            1,
            &format!(
                "{write} env{c}.values.push_back(envelope{c}); out{c}.values.push_back(outSample{c});"
            ),
        )?;
    }
    let before = unique_offset(name, source, "drySampleL = inputSampleL;")?;
    let start = source[..before]
        .rfind('\n')
        .ok_or_else(|| super::source_changed(name, "missing input"))?;
    source.insert_str(
        start,
        &format!(
            r"
        static MenuFade listen;
        static Draws envL,envR,outL,outR;
        static int active=0;
        int mask=0;
        auto path=[&](int mode)->MenuFade::Frame{{
            double inputSampleL=priorL,inputSampleR=priorR;
            if (!(active&(1<<mode))) {{
                if (mode==13) {{ {} }}
                if (mode==14) {{ for(auto q:{{&envL,&envR,&outL,&outR}}) q->values.clear(); }}
            }}
            mask|=1<<mode;
            switch (mode) {{ {paths} }}
            return {{inputSampleL,inputSampleR}};
        }};
        auto frame=listen.render(dithering?0:dtype,getSampleRate(),path);
        active=mask;
        inputSampleL=frame[0]; inputSampleR=frame[1];",
            clear_subs()
        ),
    );
    replace(
        name,
        source,
        "fpdR * 1.18e-17;",
        1,
        r"fpdR * 1.18e-17;
        priorL = inputSampleL; priorR = inputSampleR;",
    )
}

// Keep the original switch and filter equations. Read a separate
// recording at each of the six design ages, including the early and
// late crossfeed taps that would otherwise alias the Peaks arrays.
fn monitor(name: &str, source: &mut String) -> io::Result<()> {
    let first = name == "Monitoring";
    let start = unique_offset(name, source, "int am =")?;
    let end = unique_offset(name, source, "while (--sampleFrames >= 0)")?;
    let setup = source
        .get(start..end)
        .ok_or_else(|| super::source_changed(name, "monitor setup"))?
        .to_string();
    source.replace_range(start..end, "lastMode = processing;\n");
    let start = unique_offset(name, source, "switch (processing)")?;
    let trick = unique_offset(
        name,
        source,
        if first { "case 16:" } else { "case kTRICK:" },
    )?;
    let end = source[trick..]
        .find('}')
        .ok_or_else(|| super::source_changed(name, "monitor cases"))?
        + trick
        + 1;
    let mut cases = source
        .get(start..end)
        .ok_or_else(|| super::source_changed(name, "listening cases"))?
        .to_owned();
    for (n, line) in ['a', 'b', 'c', 'd', 'a', 'd'].into_iter().enumerate() {
        let a = format!("allpasstemp = {line}x - 1;");
        let b = if n < 4 {
            format!("inputSampleR += ({line}R[{line}x]);")
        } else {
            format!("inputSampleR += ({line}R[{line}x+1])*0.5;}}")
        };
        let start = cases
            .find(&a)
            .ok_or_else(|| super::source_changed(name, &a))?;
        let end = unique_offset(name, &cases, &b)? + b.len();
        if end < start {
            return Err(super::source_changed(name, "allpass order"));
        }
        cases.replace_range(
            start..end,
            &format!("allpass({n},inputSampleL,inputSampleR);"),
        );
    }
    let cans = unique_offset(
        name,
        &cases,
        if first { "case 15:" } else { "case kCANSD:" },
    )?;
    let mut phones = cases
        .split_off(cans)
        .replace("iirSampleAL", "bassA")
        .replace("iirSampleAR", "bassB");
    for (target, param) in [("0.680", "gain"), ("0.35", "level")] {
        let first = if param == "gain" { "0.855" } else { "0.125" };
        let marker = format!("inputSampleL *= {first};");
        let start = unique_offset(name, &phones, &marker)?;
        let start = phones[..start]
            .rfind("if (processing")
            .ok_or_else(|| super::source_changed(name, "phones control"))?;
        let marker = format!("inputSampleR *= {target};}}");
        let end = unique_offset(name, &phones, &marker)? + marker.len();
        if start >= end {
            return Err(super::source_changed(name, "headphone gains"));
        }
        phones.replace_range(
            start..end,
            &format!("inputSampleL*=law.{param};inputSampleR*=law.{param};"),
        );
    }
    replace(
        name,
        &mut phones,
        "double bass; bass = (processing * processing * 0.00001) / overallscale;",
        1,
        "double bass; bass=law.end;",
    )?;
    replace(name, &mut phones, "bass*0.618", 1, "law.start")?;
    replace(
        name,
        &mut phones,
        "side * bass * 0.618",
        1,
        "side * law.start",
    )?;
    let band_start = unique_offset(name, &cases, "double tempSampleL;")?;
    let band_end = "inputSampleR = tempSampleR;";
    let band_end = unique_offset(name, &cases, band_end)? + band_end.len();
    let legacy = cases
        .get(band_start..band_end)
        .ok_or_else(|| super::source_changed(name, "monitor band order"))?;
    let clear = if first {
        "finish(quietL,inputSampleL,biquadL[7],biquadL[8],u,v);
         finish(quietR,inputSampleR,biquadR[7],biquadR[8],u,v);"
    } else {
        "finish(quietL,inputSampleL,biquad[fix_sL1],biquad[fix_sL2],u,v);
         finish(quietR,inputSampleR,biquad[fix_sR1],biquad[fix_sR2],u,v);"
    };
    let condition = format!(
        "{{
        bool quietL=fabs(inputSampleL)<1.18e-23,quietR=fabs(inputSampleR)<1.18e-23;
        auto finish=[](bool quiet,double &x,double &a,double &b,double &c,double &d){{
            if(quiet && std::max({{fabs(x),fabs(a),fabs(b),fabs(c),fabs(d)}})<.5/8388608.)
                x=a=b=c=d=0.;
        }};
        if(overallscale==1.){{
            {legacy}
            double u=0.,v=0.;
            {clear}
        }}else{{
        static SpeakerFit profiles[5];
        auto &s=profiles[processing-7];
        if(fresh)s.setup(overallscale,
            processing==7?.0385:processing==11?.1245:.0375,
            processing==7?.0825:processing==11?.46:.1575);
        inputSampleL=s.run(0,inputSampleL);
        inputSampleR=s.run(1,inputSampleR);
        auto &a=s.memory[0], &b=s.memory[1];
        finish(quietL,inputSampleL,a[0][0],a[0][1],a[1][0],a[1][1]);
        finish(quietR,inputSampleR,b[0][0],b[0][1],b[1][0],b[1][1]);
    }} }}"
    );
    cases.replace_range(band_start..band_end, &condition);
    let band = if first {
        r"static decltype(biquadL) l[17]{},r[17]{};
          auto &biquadL=l[processing], &biquadR=r[processing];
          if(fresh){for(auto &v:biquadL)v=0.;for(auto &v:biquadR)v=0.;}"
    } else {
        r"static decltype(biquad) history[17]{};
          auto &biquad=history[processing];
          if(fresh)for(auto &v:biquad)v=0.;"
    };
    let read = format!(
        r"
        static MenuFade fade;
        static int active=0, muted=-1;
        static double bassA=0.,bassB=0.;
        static std::vector<double> recording[6][2];
        auto allpass=[&](int n,double &l,double &r){{
            constexpr int ages[]={{149,179,191,223,149,223}};
            auto step=[&](int ch,double x){{
                auto &audio=recording[n][ch];
                double delay=ages[n]*overallscale;
                double tap=TimedHistory::precise(delay,overallscale,[&](int age){{
                    return age>int(audio.size())?0.:audio[audio.size()-age];
                }});
                double stored=x-tap*.5;
                audio.push_back(stored);
                return n<4? stored*.5+tap : stored*.5+tap*.5+stored*.5;
            }};
            l=step(0,l); r=step(1,r);
        }};
        fade.advance(processing,getSampleRate());
        constexpr int cans=15<<12;
        const int mask=(1<<fade.from)|(1<<fade.to);
        if(!(active&cans) && mask&cans){{
            bassA=bassB=0.;
            for(int j:{{4,5}})for(auto &v:recording[j])v.clear();
        }}
        if(!(active&4) && mask&4)for(int j=0;j<4;++j)for(auto &v:recording[j])v.clear();
        if(!(active&16) && mask&16){{ {} }}
        struct Phones{{double gain,level,start,end;}};
        auto phones=[&](int pos){{
            int i=std::clamp(pos-12,0,3);
            double g[]={{.855,.748,.713,.680}}, l[]={{.125,.25,.30,.35}};
            auto map=[&](double a){{return overallscale==1.?a:1.-pow(1.-a,1./overallscale);}};
            double c=(i+12)*(i+12)*.00001;
            return Phones{{g[i],l[i],map(c*.618),map(c)}};
        }};
        bool shared=(mask&~cans)==0;
        auto listen=[&](int processing,double inputSampleL,double inputSampleR)->MenuFade::Frame{{
            bool fresh=!(active&(1<<processing));
            {band}
            {setup}
            auto law=phones(processing);
            if(shared && fade.from!=fade.to){{
                auto y=phones(fade.to);
                auto mix=[&](double a,double b){{return a*(1.-fade.mix)+b*fade.mix;}};
                law=Phones{{mix(law.gain,y.gain),mix(law.level,y.level),mix(law.start,y.start),mix(law.end,y.end)}};
            }}
            {cases} {phones}
            return {{inputSampleL,inputSampleR}};
        }};
        auto heard=listen(fade.from,inputSampleL,inputSampleR);
        if(!shared && fade.from!=fade.to) heard=fade.blend(heard,listen(fade.to,inputSampleL,inputSampleR));
        inputSampleL=heard[0];inputSampleR=heard[1];
        active=mask;
        int silence=fade.from==fade.to?fade.from:-1;
        // clear disconnected outputs
        muted=silence;
        ",
        clear_subs()
    );
    source.replace_range(start..end, &read);
    Ok(())
}
