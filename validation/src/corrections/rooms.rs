//! Retain the pinned delay networks. Change their sample clock and
//! transition between integer settings at the rate of the actual network.
use super::{blocks, replace, unique_offset};
use std::io;

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    match name {
        "MV" | "MV2" => mv(name, source),
        "BrightAmbience2" | "BrightAmbience3" => ambience(name, source),
        _ => Ok(()),
    }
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
                "double dark{n} = dark[{n}].follow(damp > {n},44100.);
             if (double use = active[{n}].follow(stage >= {n},44100.)) {{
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
            "static WetClock clock;
         static BypassFade active[27],dark[27];
         static ControlRamp feedbackRamp,gainRamp,mixRamp;
         static bool excited=false;
         if (clock.tick(inputSampleL,inputSampleR,getSampleRate()) && (excited || inputSampleL || inputSampleR)) {{
             excited=true;
             double level=feedbackRamp.follow(feedbacklevel,88);
             double output=gainRamp.follow(gain,88);
             double feedbacklevel=level,gain=output;
             {tank}
             clock.push(inputSampleL,inputSampleR);
         }}
         clock.output(inputSampleL,inputSampleR);
         double wet=mixRamp.follow(E,int(0.002*getSampleRate()));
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
        if (getSampleRate()!=44100.) {{
            reflect((count-4+32768)%32768);
            clock.push(inputSampleL,inputSampleR);
        }}
        reflect(count);
        if (getSampleRate()==44100.) clock.push(inputSampleL,inputSampleR);"
    );
    body.replace_range(i..j, &blend);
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
