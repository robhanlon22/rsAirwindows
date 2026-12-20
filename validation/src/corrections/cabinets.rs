//! Use full recorded histories as an independent check of the bounded
//! fractional taps. The C++ fixtures retain each original tap expression.
use super::{blocks, check_occurrences, replace, unique_offset};
use std::io;

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    // The Character series now retains the original C++ taps, with
    // both sides of the delayed contribution at the design rate.
    if name == "Cabs" {
        cabinet(source)?;
    }
    Ok(())
}

fn cabinet(source: &mut String) -> io::Result<()> {
    let name = "Cabs";
    replace(
        name,
        source,
        "int offsetA = 4+((int)(D*5.0));",
        1,
        "double span=4.+floorDepth(D*5.); int offsetA=int(span);
        auto adjust=[&](const double* start){
            double sum=0.;
            for(int j=0;j<offsetA;++j) sum+=start[j];
            return (span-offsetA)*(start[offsetA]-sum/offsetA)/(offsetA+1);
        };",
    )?;
    for ch in ["L", "R"] {
        let marker = format!("control{ch} -= 0.0001;");
        replace(
            name,
            source,
            &marker,
            1,
            &format!(
                "{marker}
            const double delta{ch}=adjust(d{ch}+gcount); control{ch}+=delta{ch};"
            ),
        )?;
        let marker = format!("double applyconv{ch} = (control{ch} / offsetA) * dynamicconv;");
        replace(
            name,
            source,
            &marker,
            1,
            &format!(
                "double applyconv{ch} = (control{ch}/span)*dynamicconv;
            control{ch}-=delta{ch};"
            ),
        )?;
    }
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
            static GainRamp intensity,loud,size,axis,outputGain;
            static int quiet=0;
            if (quiet>=87) size=GainRamp{{}};
            quiet=fmax(fabs(inputSampleL),fabs(inputSampleR))<1.e-8 ? std::min(quiet+1,87) : 0;
            B=intensity.level(B,88); C=loud.level(C,88); D=size.level(D,88);
            E=axis.level(E,88); F=outputGain.level(F,88);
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
