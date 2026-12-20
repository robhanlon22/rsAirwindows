//! Use full recorded histories as an independent check of the bounded
//! fractional taps. The C++ fixtures retain each original tap expression.
use super::{blocks, check_occurrences, replace, unique_offset};
use std::io;

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    let drive = match name {
        "Cabs" => return cabinet(source),
        "BussColors4" => {
            replace(
                name,
                source,
                "c[count] = (int)(count * overallscale);",
                1,
                "c[count]=count;",
            )?;
            ""
        }
        "Apicolypse" | "Calibre" | "Cider" | "Crystal" | "Elation" | "Luxor" | "Neverland"
        | "Precious" => " * sqdrive",
        _ => return Ok(()),
    };
    if !drive.is_empty() {
        preamp(name, source)?;
    }
    for ch in ['L', 'R'] {
        let write = format!("b{ch}[0] = inputSample{ch}{drive};");
        replace(
            name,
            source,
            &write,
            1,
            &format!(
                "{write}
            static TimedHistory taps{ch};
            taps{ch}.data.push_back(b{ch}[0]);
            for(size_t i=1;i<sizeof(b{ch})/sizeof(b{ch}[0]);++i)
                b{ch}[i]=taps{ch}.read(i*((1./44100.)*getSampleRate()));"
            ),
        )?;
    }
    Ok(())
}

fn cabinet(source: &mut String) -> io::Result<()> {
    let name = "Cabs";
    let a = unique_offset(name, source, "int speaker =")?;
    let b = unique_offset(name, source, "while (--sampleFrames")?;
    let setup = source.drain(a..b).collect::<String>();
    let tick = unique_offset(name, source, "cycle++;")?;
    let begin = unique_offset(name, source, "double ataDrySampleL = inputSampleL;")?;
    check_occurrences(name, &source[tick..begin], "if (cycle == cycleEnd)", 1)?;
    source.replace_range(
        tick..begin,
        &format!(
            "static ParallelCorrection<6> converter(getSampleRate());
        if(converter.capture(inputSampleL,inputSampleR,{{0.,0.}},{{A,B,C,D,E,F}})){{
            auto [A,B,C,D,E,F]=converter.controls;
            static ControlRamp intensity,loud,axis,outputGain;
            B=intensity.follow(B,88); C=loud.follow(C,88);
            E=axis.follow(E,88); F=outputGain.follow(F,88);
            {setup}
        "
        ),
    );
    let end = unique_offset(name, source, "if (cycleEnd == 4)")?;
    let marker = if source.contains("//begin 32 bit stereo") {
        "//begin 32 bit stereo"
    } else {
        "//begin 64 bit stereo"
    };
    let dither = unique_offset(name, source, marker)?;
    check_occurrences(
        name,
        &source[end..dither],
        "inputSampleL = lastRefL[cycle];",
        2,
    )?;
    source.replace_range(
        end..dither,
        "static TapeBand cabBandL,cabBandR;
        converter.wet.push_back({cabBandL.lowpass(inputSampleL,21300./44100.),cabBandR.lowpass(inputSampleR,21300./44100.)});
        }
        double unusedL,unusedR;
        converter.output(inputSampleL,inputSampleR,unusedL,unusedR);
        ",
    );
    blocks(name, source, "switch (speaker)\n\t\t\t{", 1, |_, body| {
        Ok(format!(
            "static SettingFade model;
        model.follow(speaker,44100.);
        auto response=[&](int speaker){{
            double tempSampleL=0.,tempSampleR=0.;
            switch (speaker) {{ {body} }}
            return std::array<double,2>{{tempSampleL,tempSampleR}};
        }};
        auto first=response(model.a),second=response(model.b);
        tempSampleL=first[0]*(1.-model.mix)+second[0]*model.mix;
        tempSampleR=first[1]*(1.-model.mix)+second[1]*model.mix;"
        ))
    })
}

fn preamp(name: &str, source: &mut String) -> io::Result<()> {
    let input = "double inputSampleL = *in1;";
    replace(
        name,
        source,
        input,
        1,
        &format!(
            "{input}
        double designScale=(1./44100.)*getSampleRate();
        auto prior=[&](const std::vector<double>& line){{
            auto get=[&](int age){{return age>int(line.size()) ? 0. : line[line.size()-age];}};
            int i=int(designScale);
            return get(i)+(get(i+1)-get(i))*(designScale-i);
        }};"
        ),
    )?;
    for ch in ['L', 'R'] {
        let blend = format!("lastSample{ch}*randy");
        let saved = format!("lastSample{ch} = inputSample{ch};");
        replace(
            name,
            source,
            input,
            1,
            &format!("{input} static std::vector<double> smear{ch};"),
        )?;
        replace(name, source, &blend, 1, &format!("prior(smear{ch})*randy"))?;
        replace(
            name,
            source,
            &saved,
            1,
            &format!("smear{ch}.push_back(inputSample{ch});"),
        )?;
        if name != "Elation" {
            continue;
        }
        for bank in ["", "B"] {
            let previous = format!("previous{bank}{ch}");
            let compare = format!("if (abSample > {previous})");
            replace(
                name,
                source,
                &compare,
                1,
                &format!(
                    "static TimedHistory detector{bank}{ch};
                 {previous}=fabs(detector{bank}{ch}.push(inputSample{ch},designScale));
                 {compare}"
                ),
            )?;
        }
        for stage in 'A'..='D' {
            let g = format!("comp{stage}{ch}");
            let attack = format!("{g} = ({g} + {g} + (compthreshold / threshSample)) / 3.0;");
            replace(
                name,
                source,
                &attack,
                1,
                &format!(
                    "if(designScale==1.) {{ {attack} }} else {{
                 double k=pow(2./3.,1./designScale);
                 {g}={g}*k+(compthreshold/threshSample)*(1.-k);}}"
                ),
            )?;
            replace(
                name,
                source,
                &format!("{g} = ({g} + (1.0 / threshSample)) / 2.0;"),
                1,
                &format!(
                    "{{double k=pow(0.5,1./designScale); {g}={g}*k+(1./threshSample)*(1.-k);}}"
                ),
            )?;
        }
    }
    Ok(())
}
