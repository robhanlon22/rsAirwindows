//! Fork the original capture code, including its held samples. Keep
//! saturation, dither and randomness outside the two running histories.
use super::{source_changed, unique_offset};
use std::{fmt::Write, io};

pub(super) fn applies(name: &str) -> bool {
    matches!(
        name,
        "Pockey2" | "BitGlitter" | "ElectroHat" | "BezEQ" | "BezEQ2" | "BezEQ3" | "BezEQ4"
    )
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    let (begin, end, before, after) = match name {
        "BezEQ" | "BezEQ2" => return shelving(name, source),
        "BezEQ3" | "BezEQ4" => return four_bands(name, source),
        "Pockey2" => (
            "if (position < 1)",
            "if (wet !=1.0)",
            r"static CapturePair<int,std::array<double,5>> heads;
            auto samples=heads.render(std::max(1,freq),getSampleRate(),[&](int freq,auto &state){
                auto& [position,heldSampleL,heldSampleR,previousHeldL,previousHeldR]=state;
                double inputSampleL=shapedL,inputSampleR=shapedR;
            ",
            r"return std::array<double,2>{inputSampleL,inputSampleR};
            });
            inputSampleL=samples[0]; inputSampleR=samples[1];
            ",
        ),
        "BitGlitter" => (
            "ataDrySampleL = inputSampleL;",
            "if (wet < 1.0)",
            r"static CapturePair<int,std::array<double,12>> heads;
            auto samples=heads.render(divvy,getSampleRate(),[&](int period,auto &state){
                auto& [positionAL,positionAR,positionBL,positionBR,
                    heldSampleAL,heldSampleAR,heldSampleBL,heldSampleBR,
                    ataLastSampleL,ataLastSampleR,lastOutputSampleL,lastOutputSampleR]=state;
                double rateA=1./period,rateB=1.61803398875/period;
                double inputSampleL=shapedL,inputSampleR=shapedR;
                double ataDrySampleL,ataDrySampleR,ataHalfwaySampleL,ataHalfwaySampleR;
            ",
            r"return std::array<double,2>{outputSampleL,outputSampleR};
            });
            double outputSampleL=samples[0], outputSampleR=samples[1];
            ",
        ),
        "ElectroHat" => (
            "if (flip) {",
            "if (wet !=1.0)",
            r"struct Pulse {
                int tick=3746926, previous=0;
                double last[2]={},stored[2]={};
                bool active=true;
            };
            using Pattern=std::array<double,9>;
            static CapturePair<Pattern,Pulse> voices;
            Pattern pattern={double(posA),double(posB),double(posC),double(posD),double(posE),
                double(posF),double(posG),double(deSyn),int(A*5.999)>=3 ? brighten : -1.};
            auto samples=voices.render(pattern,getSampleRate(),[&](const auto& p,Pulse &state){
                int posA=p[0],posB=p[1],posC=p[2],posD=p[3],posE=p[4],posF=p[5],posG=p[6],deSyn=p[7];
                auto& [tik,lok,last,stored,flip]=state;
                auto& [lastSampleL,lastSampleR]=last;
                auto& [storedSampleL,storedSampleR]=stored;
                double brighten=p[8]<0 ? C : p[8];
                double inputSampleL=shapedL,inputSampleR=shapedR;
            ",
            r"return std::array<double,2>{inputSampleL,inputSampleR};
            });
            inputSampleL=samples[0]; inputSampleR=samples[1];
            ",
        ),
        _ => return Ok(()),
    };
    let first = unique_offset(name, source, begin)?;
    let last = unique_offset(name, source, end)?;
    let original = source
        .get(first..last)
        .ok_or_else(|| source_changed(name, "capture order"))?;
    source.replace_range(
        first..last,
        &format!(
            "const double shapedL=inputSampleL, shapedR=inputSampleR;\n{before}{original}{after}"
        ),
    );
    Ok(())
}

// The original capture code is shared by two live clocks. Keep the
// subtraction outside so both outputs use the same complementary band.
fn shelving(name: &str, source: &mut String) -> io::Result<()> {
    for (id, band, last) in [
        ("A", "mid", "double trebleR = inputSampleR - CBAR;"),
        ("B", "bass", "midR -= bassR;"),
    ] {
        let first = unique_offset(name, source, &format!("bez{id}[bez_cycle] += derez{id};"))?;
        let last = if name == "BezEQ2" {
            let line = format!("double {band}R = ");
            let pos = unique_offset(name, source, &line)?;
            pos + source[pos..]
                .find(';')
                .ok_or_else(|| source_changed(name, &line))?
                + 1
        } else {
            unique_offset(name, source, last)? + last.len()
        };
        let mut body = source
            .get(first..last)
            .ok_or_else(|| source_changed(name, band))?
            .to_owned();
        if id == "B" {
            for var in ["X", "CBL", "CBR", "BAL", "BAR", "CBAL", "CBAR"] {
                body = body.replace(&format!("\t{var} = "), &format!("\tdouble {var} = "));
            }
        }
        let mut subtract = String::new();
        let (key, bind) = if name == "BezEQ2" {
            (
                format!("derez{id},{band}Trim"),
                format!("auto [derez{id},{band}Trim]=timing;"),
            )
        } else {
            for side in ['L', 'R'] {
                let statement = if id == "A" {
                    format!("double treble{side} = inputSample{side} - CBA{side};")
                } else {
                    format!("mid{side} -= bass{side};")
                };
                super::replace(name, &mut body, &statement, 1, "")?;
                subtract.push_str(&statement.replace(&format!("CBA{side}"), &format!("mid{side}")));
            }
            (
                format!("derez{id},1."),
                format!("double derez{id}=timing[0];"),
            )
        };
        source.replace_range(first..last, &format!(
            r"struct History{id} {{
                double values[bez_total]{{}};
                History{id}() {{ values[bez_cycle]=1.; }}
            }};
            static CapturePair<std::array<double,2>,History{id},true> clock{id};
            auto [{band}L,{band}R]=clock{id}.render({{{key}}},getSampleRate(),[&](auto timing, auto& curve) {{
                auto &bez{id}=curve.values;
                {bind}
                {body}
                return std::array<double,2>{{{band}L,{band}R}};
            }});
            {subtract}"
        ));
    }
    Ok(())
}

fn four_bands(name: &str, source: &mut String) -> io::Result<()> {
    if name == "BezEQ4" {
        let pass = "for (int p = 0; p < 3; p++) {";
        let at = unique_offset(name, source, pass)?;
        source.insert_str(at, "static GainRamp upper,middle,lower;
            const double qHigh=upper.level(highQ,88), qMid=middle.level(midQ,88), qLow=lower.level(lowQ,88);\n");
    }
    for (id, input, output, q, level) in [
        ("HM", "high", "hmid", "highQ", "qHigh"),
        ("M", "hmid", "lmid", "midQ", "qMid"),
        ("LM", "lmid", "bass", "lowQ", "qLow"),
    ] {
        let first = unique_offset(
            name,
            source,
            &format!("bezEQ[bez_{id}cycle][p] += {id}derez;"),
        )?;
        let marker = format!("{input}R -= {output}R;");
        let last = unique_offset(name, source, &marker)? + marker.len();
        let mut body = source
            .get(first..last)
            .ok_or_else(|| source_changed(name, output))?
            .replace("][p]", "]");
        if id != "HM" {
            super::replace(name, &mut body, "X = bezEQ", 1, "double X = bezEQ")?;
        }
        let mut combine = String::new();
        for side in ['L', 'R'] {
            if name == "BezEQ4" {
                super::replace(name, &mut body, &format!("{output}{side} *= {q};"), 1, "")?;
                write!(combine, "{output}{side} *= {level};").expect("string write");
            }
            let statement = format!("{input}{side} -= {output}{side};");
            super::replace(name, &mut body, &statement, 1, "")?;
            combine.push_str(&statement);
        }
        source.replace_range(first..last,&format!(
            r"static CapturePair<std::array<double,2>,std::array<double,bez_total>,true> clock{id}[3];
            auto [{output}L,{output}R]=clock{id}[p].render({{{id}derez,{id}trim}},getSampleRate(),[&](auto timing,auto &bezEQ) {{
                auto [{id}derez,{id}trim]=timing;
                {body}
                return std::array<double,2>{{{output}L,{output}R}};
            }});
            {combine}"
        ));
    }
    Ok(())
}
