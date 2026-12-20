//! Run the two DeRez tone sections in their original order. Divide
//! the input at the exact clock crossing instead of rounding a period
//! to a whole number of host frames.
use super::{automation, replace, unique_offset};
use std::io;

pub(super) fn apply(name: &str, source: &mut String, suffix: &str) -> io::Result<()> {
    let bass = format!("bassis{suffix}");
    let bright = format!("bright{suffix}");
    replace(name, source, "*4.0*overallscale;", 1, "*4.0;")?;
    replace(name, source, "= 0.99999999/span;", 2, "= 1./span;")?;
    let start = unique_offset(name, source, "(bassRef*0.25) / overallscale;")?;
    let end = unique_offset(name, source, "double output =")?;
    source.replace_range(
        start..end,
        &format!(
            r"bassRef==0. ? 0. : fmax(1./999999.,bassRef*0.25);
         double bassisTrim=1./(1.+{bass});
         "
        ),
    );
    for (band, clock, trim) in [("H", &bright, "brightTrim"), ("L", &bass, "bassisTrim")] {
        for pass in 0..=1 {
            let phase = format!("bezEQ[bez_{band}Mcycle][{pass}]");
            let period = format!("{clock}Step");
            replace(
                name,
                source,
                &format!("{phase} += {clock};"),
                1,
                &format!(
                    r"
              const double {period} = {clock}*(44100./(overallscale*44100.));
              {phase}+={period};
              const double excess=fmax(0.,{phase}-1.);
            "
                ),
            )?;
            replace(
                name,
                source,
                &format!("if ({phase} > {trim})"),
                1,
                &format!("if ({phase}>=1.)"),
            )?;
            replace(
                name,
                source,
                &format!("{phase} = 0.0;"),
                1,
                &format!("{phase}=excess;"),
            )?;
            for ch in ["L", "R"] {
                let amp = if band == "H" && pass == 0 {
                    " * 0.5"
                } else {
                    ""
                };
                let sum = format!("bezEQ[bez_{band}MA{ch}][{pass}]");
                let x = format!("inputSample{ch}{amp}");
                replace(
                    name,
                    source,
                    &format!("{sum} += ({x} * {clock});"),
                    1,
                    &format!("{sum}+={x}*({period}-excess);"),
                )?;
                replace(
                    name,
                    source,
                    &format!("{sum} = 0.0;"),
                    1,
                    &format!("{sum}={x}*excess;"),
                )?;
            }
        }
    }
    replace(name, source, "pow(A,2.0+overallscale)", 1, "pow(A,3.0)")?;
    if name == "DeRez4" {
        capture(source)
    } else {
        adaptive(source)
    }
}

fn capture(source: &mut String) -> io::Result<()> {
    const NAME: &str = "DeRez4";
    let start = unique_offset(NAME, source, "int stepped = 999999; if (Sderez")?;
    let end = unique_offset(NAME, source, "double brightDerez = (1.0-pow(B")?;
    source.replace_range(
        start..end,
        r"int stepped;
       if (Sderez>0.) Sderez=fmax(1./999999.,Sderez);
       double Strim=1./(1.+Sderez);
       ",
    );
    automation::smooth(NAME, source, "double inputSampleL = *in1;", &["output"])?;
    let start = unique_offset(NAME, source, "if (Sderez < 1.0)")?;
    let end = unique_offset(NAME, source, "if (Sderez > 0.0) {")?;
    super::check_occurrences(NAME, &source[start..end], "pointCycle += Sderez;", 1)?;
    source.replace_range(
        start..end,
        r"
        static double beforeL=0.,beforeR=0.;
        {
            const double step=Sderez*(44100./getSampleRate());
            pointCycle+=step;
            if (pointCycle>=1.-1e-12) {
                pointCycle=pointCycle<=1.+1e-12 ? 0. : pointCycle-1.;
                const double late=fmin(1.,pointCycle/step);
                pointAL=pointBL;
                pointBL=inputSampleL*(1.-late)+beforeL*late;
                pointAR=pointBR;
                pointBR=inputSampleR*(1.-late)+beforeR*late;
            }
            beforeL=inputSampleL; beforeR=inputSampleR;
            double edge=Sderez==0. ? 0. : fmax(0.,1.-(1.-pointCycle)/Sderez);
            double X=pointCycle*Strim+edge*(1.-Strim);
        ",
    );
    Ok(())
}

fn adaptive(source: &mut String) -> io::Result<()> {
    const NAME: &str = "DeRez5";
    replace(NAME, source, "*16.0*overallscale;", 1, "*16.0;")?;
    let start = unique_offset(NAME, source, "if (inputSampleL > lastSampleL == goingUpL)")?;
    let last = "lastSampleR = inputSampleR;";
    let end = unique_offset(NAME, source, last)? + last.len();
    let detector = &source[start..end];
    super::check_occurrences(NAME, detector, "+= (applyDerez+trimDerez);", 2)?;
    source.replace_range(
        start..end,
        &format!(
            r"
        static double phase=0., prevL=0.,prevR=0.;
        const double tick=1./overallscale;
        phase+=tick;
        if (phase>=1.-1e-12) {{
            phase=phase<=1.+1e-12 ? 0. : phase-1.;
            double t=phase/tick;
            double inputSampleL=(*in1)*(1.-t)+prevL*t;
            double inputSampleR=(*in2)*(1.-t)+prevR*t;
            {detector}
        }}
        prevL=*in1; prevR=*in2;
        "
        ),
    );
    automation::smooth(
        NAME,
        source,
        "double inputSampleL = *in1;",
        &["output", "square"],
    )?;
    let marker = "if (applyDerez+trimDerez > 0.0) {";
    replace(
        NAME,
        source,
        marker,
        1,
        &format!(
            r"
        static BypassFade gate;
        static double lastL=0., lastR=0., tailL=0., tailR=0., heldL=0.,heldR=0.,retiring=0.;
        double sourceL=inputSampleL, sourceR=inputSampleR;
        bool active=applyDerez+trimDerez>0.;
        double mix=gate.follow(active,getSampleRate());
        retiring=active ? fmax(0.,retiring-500./getSampleRate()) : mix;
        double continuing=retiring>0. ? 1.-retiring/mix : 1.;
        {marker}"
        ),
    )?;
    for ch in ["L", "R"] {
        let phase = format!("pointCycle{ch}");
        let clock = format!("sDerez{ch}");
        replace(
            NAME,
            source,
            &format!("{phase} += {clock};"),
            1,
            &format!(
                r"
            double old{ch}={clock};
            double step{ch}=old{ch}*(1./overallscale);
            {phase}+=step{ch};"
            ),
        )?;
        replace(
            NAME,
            source,
            &format!("if ({phase} > 0.9999999)"),
            1,
            &format!("if ({phase}>=1.-1e-12)"),
        )?;
        replace(
            NAME,
            source,
            &format!("pointB{ch} = inputSample{ch};"),
            1,
            &format!(
                r"
            double residual={phase}<=1.+1e-12 ? 0. : {phase}-1.;
            double l=fmin(1.,residual/step{ch});
            pointB{ch}=inputSample{ch}*(1.-l)+last{ch}*l;"
            ),
        )?;
        replace(
            NAME,
            source,
            &format!("{clock} = 0.99999999 / stepped;"),
            1,
            &format!(
                r"
            {clock}=1./stepped;
            {phase}=residual/old{ch}*{clock};"
            ),
        )?;
        replace(
            NAME,
            source,
            &format!("X = {phase}*square;"),
            1,
            &format!("X={phase}*square+fmax(0.,1.-(1.-{phase})/{clock})*(1.-square);"),
        )?;
    }
    let place = unique_offset(NAME, source, "if (sDerezR > 0.0) {")?;
    let after = source[place..]
        .find("double dryL = inputSampleL, dryR = inputSampleR, oneL = 0., oneR = 0.;")
        .ok_or_else(|| super::source_changed(NAME, "post filter"))?;
    source.insert_str(
        place + after,
        r"
        if (active) {
            heldL=tailL*(1.-continuing)+inputSampleL*continuing;
            heldR=tailR*(1.-continuing)+inputSampleR*continuing;
        } else {
            tailL=heldL; tailR=heldR;
        }
        lastL=sourceL; lastR=sourceR;
        inputSampleL=sourceL*(1.-mix)+heldL*mix;
        inputSampleR=sourceR*(1.-mix)+heldR*mix;
    ",
    );
    Ok(())
}
