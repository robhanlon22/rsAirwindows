//! Run the two DeRez tone sections in their original order. Divide
//! the input at the exact clock crossing instead of rounding a period
//! to a whole number of host frames.
use super::{automation, replace, unique_offset};
use std::io;

pub(super) fn apply(name: &str, source: &mut String, suffix: &str) -> io::Result<()> {
    let bass = format!("bassis{suffix}");
    let bass_knob = if name == "DeRez4" { "C" } else { "E" };
    let bright = format!("bright{suffix}");
    replace(name, source, "*4.0*overallscale;", 1, "*4.0;")?;
    replace(name, source, "= 0.99999999/span;", 2, "= 1./span;")?;
    let start = unique_offset(name, source, "(bassRef*0.25) / overallscale;")?;
    let end = unique_offset(name, source, "double output =")?;
    source.replace_range(
        start..end,
        "bassRef==0. ? 0. : fmax(1./999999.,bassRef*0.25);\n",
    );
    let frame = "double inputSampleL = *in1;";
    replace(
        name,
        source,
        frame,
        1,
        &format!(
            r"{frame}
        static ControlRamp tone;
        const double speed={bass};
        static BypassFade selectBass;
        const double targetBass=consoleEngagement({bass_knob});
        const bool retuneBass=targetBass>0. && targetBass>=selectBass.value;
        const double mixBass=selectBass.follow(targetBass,44100.);
        const double {bass}=retuneBass ? tone.follow(speed,88) : mixBass>0. ? tone.current : 0.;
        const double bassisTrim=1./(1.+{bass});
        static double pausedBass[bez_total][2];
        static bool savedBass=false;
        if(speed>0.) savedBass=false;
        else if(mixBass>0. && !savedBass) {{
            memcpy(pausedBass,bezEQ,sizeof pausedBass);
            savedBass=true;
        }} else if(mixBass==0. && savedBass) {{
            memcpy(bezEQ,pausedBass,sizeof pausedBass);
            savedBass=false;
        }}
        auto pause=[](bool on, double level, auto&... fields) {{
            static auto saved=std::make_tuple(fields...);
            static bool pending=false;
            if(on) pending=false;
            else if(level>0. && !pending) {{
                saved=std::make_tuple(fields...);
                pending=true;
            }} else if(level==0. && pending) {{
                std::tie(fields...)=saved;
                pending=false;
            }}
        }};
        struct CaptureChange {{
            double previous=0., oldIncrement=0., oldTrim=0.;
            int total=0, left=0;
            void change(double held,double before,double after) {{
                if(before<=0. || after<=before) return;
                const int length=int(fmin(88.,1./before-1./after));
                if(length>left) {{
                    previous=held; total=left=length;
                }}
            }}
            double read(double live) {{
                if(left==0) return live;
                const double mix=double(--left)/total;
                return previous*mix+live*(1.-mix);
            }}
        }};
        static CaptureChange shiftL,shiftR;"
        ),
    )?;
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
    automation::smooth(
        NAME,
        source,
        "double inputSampleL = *in1;",
        &["output", "Strim"],
    )?;
    replace(
        NAME,
        source,
        "const double targetStrim = Strim;",
        1,
        r"static BypassFade gate;
        static double previousSpeed=0.;
        const double requested=Sderez;
        const double target=consoleEngagement(A);
        const double Sderez=target>0. && target>=gate.value ? requested : previousSpeed;
        const double open=gate.follow(target,44100.);
        const double targetStrim=1./(1.+Sderez);",
    )?;
    replace(
        NAME,
        source,
        "heldL = inputSampleL; heldR = inputSampleR;",
        1,
        "heldL = inputSampleL = shiftL.read(inputSampleL);
         heldR = inputSampleR = shiftR.read(inputSampleR);",
    )?;
    replace(NAME, source, "if (Sderez > 0.0) {", 1, "if (open > 0.0) {")?;
    let start = unique_offset(NAME, source, "if (Sderez < 1.0)")?;
    let end = unique_offset(NAME, source, "if (open > 0.0) {")?;
    super::check_occurrences(NAME, &source[start..end], "pointCycle += Sderez;", 1)?;
    source.replace_range(
        start..end,
        r"
        static double beforeL=0.,beforeR=0.;
        pause(requested>0.,open,pointAL,pointAR,pointBL,pointBR,pointCycle,
              shiftL,shiftR,heldL,heldR);
        shiftL.change(heldL,previousSpeed,Sderez);
        shiftR.change(heldR,previousSpeed,Sderez);
        previousSpeed=open>0. ? Sderez : 0.;
        {
            const double step=previousSpeed*(44100./getSampleRate());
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
        static BypassFade gate;
        static double lastL=0.,lastR=0.,heldL=0.,heldR=0.,rateBefore=0.,trimBefore=0.;
        const double targetMix=consoleEngagement(1.-fmin(A,B));
        const bool active=targetMix>0.;
        static GainRamp interval,offset;
        if(active && targetMix>=gate.value) {{
            interval.retrace(applyDerez); offset.retrace(trimDerez);
            rateBefore=interval.follow(applyDerez,88);
            trimBefore=offset.follow(trimDerez,88);
        }} else if(!active) {{ interval=GainRamp{{}}; offset=GainRamp{{}}; }}
        double mix=gate.follow(targetMix,getSampleRate());
        pause(active,mix,pointAL,pointBL,pointAR,pointBR,pointCycleL,pointCycleR,
              heldL,heldR,shiftL,shiftR,sDerezL,sDerezR,goingUpL,goingUpR,
              lastSampleL,lastSampleR,directionCountL,directionCountR);
        const double applyDerez=mix>0. ? rateBefore : 0.;
        const double trimDerez=mix>0. ? trimBefore : 0.;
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
        double sourceL=inputSampleL, sourceR=inputSampleR;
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
            {phase}=residual/old{ch}*{clock};
            if(shift{ch}.oldIncrement!=applyDerez+trimDerez || shift{ch}.oldTrim!=trimDerez+1.) {{
                shift{ch}.change(held{ch},old{ch},{clock});
                shift{ch}.oldIncrement=applyDerez+trimDerez;
                shift{ch}.oldTrim=trimDerez+1.;
            }}"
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
        if (mix>0.) {
            heldL=shiftL.read(inputSampleL);
            heldR=shiftR.read(inputSampleR);
        }
        lastL=sourceL; lastR=sourceR;
        inputSampleL=sourceL*(1.-mix)+heldL*mix;
        inputSampleR=sourceR*(1.-mix)+heldR*mix;
    ",
    );
    Ok(())
}
