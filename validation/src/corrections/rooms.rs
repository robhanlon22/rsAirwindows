//! Retain the pinned delay networks. Change their sample clock and
//! transition between integer settings at the rate of the actual network.
use super::{blocks, replace, unique_offset};
use std::io;

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    match name {
        "MV" | "MV2" => mv(name, source),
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
