//! Physical feedback intervals in the drive and distortion processors.
use super::replace;
use std::io;

pub(super) fn applies(name: &str) -> bool {
    matches!(
        name,
        "Drive"
            | "Density"
            | "Density2"
            | "Spiral2"
            | "HardVacuum"
            | "DrumSlam"
            | "PDBuss"
            | "PDChannel"
            | "C5RawChannel"
            | "C5RawBuss"
            | "ShortBuss"
    )
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    if matches!(name, "PDChannel" | "PDBuss") {
        super::dynamics_rates::chase(name, source, 44100)?;
        return purest_drive(name, source);
    }
    if matches!(name, "C5RawChannel" | "C5RawBuss") {
        let role = if name == "C5RawBuss" {
            "Buss"
        } else {
            "Channel"
        };
        for ch in ['L', 'R'] {
            let stored = format!("lastFX{role}{ch}");
            let marker = format!("if ({stored} < -1.0) {stored} = -1.0;");
            replace(
                name,
                source,
                &marker,
                1,
                &format!(
                    r"{marker}
                if (fabs(lastSample{role}{ch}) >= 0x1p-15) quiet{ch} = 0;
                else if (quiet{ch} < 2048) ++quiet{ch};
                else {{
                    const double direct=-lastSample{role}{ch};
                    {stored}=direct+({stored}-direct)*(127./128.);
                    if(fabs({stored})<1.18e-23){stored}=0.;
                }}"
                ),
            )?;
        }
        return Ok(());
    }
    if name == "ShortBuss" {
        return short_buss(name, source);
    }
    // The fader target is evaluated on the host timeline. The signal
    // difference and servo run at the original rate without scaling.
    if super::console5_servo(name) {
        return super::dynamics_rates::chase(name, source, 44100);
    }
    if matches!(name, "Density" | "Density2") {
        replace(name,source,"density = density * fabs(density);",1,
            "static GainRamp stages;
             const double target=density>1.?ceil(density*density)-1.+density-(ceil(density)-1.):density;
             density=stages.follow(target,int(0.002*getSampleRate()));
             out=fabs(density);
             if(out>1.)out-=ceil(out)-1.;")?;
    }
    if name == "HardVacuum" {
        vacuum_stages(name, source)?;
    }
    let drum = name == "DrumSlam";
    if matches!(name, "HardVacuum" | "DrumSlam") {
        let sample = if drum { "midSample" } else { "inputSample" };
        for ch in ['L', 'R'] {
            let diff = format!("({sample}{ch} - lastSample{ch})");
            let anchor = format!("lastSample{ch} = {sample}{ch};");
            super::check_occurrences(name, source, &anchor, 1)?;
            replace(
                name,
                source,
                &diff,
                1,
                &format!("({sample}{ch} - prior{ch}.update({sample}{ch},1.,getSampleRate(),1))"),
            )?;
        }
        let anchor = "while (--sampleFrames >= 0)";
        replace(
            name,
            source,
            anchor,
            1,
            &format!("static PhaseDelay priorL,priorR;{anchor}"),
        )?;
    }
    if name == "Spiral2" {
        // Keep the native alternating banks and one-sample Presence
        // history. Only a practically closed filter needs extra damping.
        for bank in ["AL", "AR", "BL", "BR"] {
            let cell = format!("iirSample{bank}");
            let update = format!("{cell} = ({cell} * (1 - iirAmount))");
            replace(
                name,
                source,
                &update,
                1,
                &format!(
                    r"if(iirAmount < .00002) {{
                    double d=1.-iirAmount/.00002;
                    {cell}=fabs({cell})<1.e-30 ? 0. : {cell}*(1.-d*d/128.);
                }}
                {update}"
                ),
            )?;
        }
        return Ok(());
    }
    if !matches!(name, "Drive" | "Density" | "DrumSlam") {
        return Ok(());
    }
    if drum {
        for band in ['L', 'H'] {
            replace(
                name,
                source,
                &format!("iirAmount{band} /= overallscale;"),
                1,
                "",
            )?;
        }
    } else {
        replace(name, source, "pow(B,3)/overallscale", 1, "pow(B,3)")?;
    }
    // In the original each update visits just one bank. Give the two
    // branches a common sequence of completed filter states and read
    // the update two design ticks back, including fractional host ages.
    let marker = "if (fpFlip)";
    let stages = &["AC", "BD", "EG", "FH"][..];
    for (stage, pair) in if drum { stages } else { &["AB"] }.iter().enumerate() {
        for ch in ['L', 'R'] {
            let history = format!("bass{stage}{ch}");
            replace(
                name,
                source,
                marker,
                1,
                &format!("static PhaseDelay {history};{marker}"),
            )?;
            for bank in pair.chars() {
                let cell = format!("iirSample{bank}{ch}");
                let amount = if !drum {
                    "iirAmount"
                } else if stage < 2 {
                    "iirAmountL"
                } else {
                    "iirAmountH"
                };
                let input = if stage % 2 == 0 {
                    format!("inputSample{ch}")
                } else {
                    format!("iirSample{}{ch}", char::from(bank as u8 - 1))
                };
                let one = if matches!(name, "Drive" | "Density") {
                    "1.0"
                } else {
                    "1"
                };
                let update =
                    format!("{cell} = ({cell} * ({one} - {amount})) + ({input} * {amount});");
                replace(
                    name,
                    source,
                    &update,
                    1,
                    &format!("{cell}={history}.update({input},{amount},getSampleRate());"),
                )?;
            }
        }
    }
    Ok(())
}

// Evaluate the lower integer endpoint separately in the original loop.
// Both branches share the full stages before the last complete one.
fn vacuum_stages(name: &str, source: &mut String) -> io::Result<()> {
    replace(
        name,
        source,
        "countdown = multistage;",
        1,
        "countdown = multistage;
         double lowerL=inputSampleL, lowerR=inputSampleR;
         auto lower = [&](double x,double s) {
             double d=1.+0.557079633*invwarmth, weight=d+(x>0.?-warmth:warmth);
             double y=sin(fmin(1.57079633,fabs(x)+s));
             y=sin(fmin(1.57079633,y*d+s));
             return fmax(-16.,fmin(16.,x*(1.-weight+s)+(x>0.?y:-y)*(weight+s)));
         };",
    )?;
    replace(
        name,
        source,
        "if (countdown > 1.0) drive",
        1,
        "if (countdown > 1. && countdown < 1.25) {
             lowerL=lower(inputSampleL, skewL);
             lowerR=lower(inputSampleR, skewR);
         }
         if (countdown > 1.0) drive",
    )?;
    replace(
        name,
        source,
        "countdown -= 1.0;",
        1,
        "inputSampleL=fmax(-16.,fmin(16.,inputSampleL));
         inputSampleR=fmax(-16.,fmin(16.,inputSampleR));
         if (countdown < .25) {
             const double t=countdown*4., f=t*t*(3.-2.*t);
             inputSampleL=lowerL+f*(inputSampleL-lowerL);
             inputSampleR=lowerR+f*(inputSampleR-lowerR);
         }
         countdown -= 1.0;",
    )
}

pub(super) fn purest_drive(name: &str, source: &mut String) -> io::Result<()> {
    for ch in ['L', 'R'] {
        let apply = if name == "PurestDrive" {
            String::from("apply")
        } else {
            format!("apply{ch}")
        };
        let marker = format!("{apply} = (fabs(previousSample{ch} + inputSample{ch})");
        replace(
            name,
            source,
            &marker,
            1,
            &format!(
                "static TimedHistory prior{ch};
            previousSample{ch}=prior{ch}.push(inputSample{ch},(1./44100.)*getSampleRate());
            {marker}"
            ),
        )?;
    }
    Ok(())
}

fn short_buss(name: &str, source: &mut String) -> io::Result<()> {
    replace(
        name,
        source,
        "/sqrt(overallscale);",
        1,
        ";const double step=44100./getSampleRate(),amount=A*2.-1.;
         const double bend=0.5*fmin(1.,pow(fmax(amount,0.),2)/2.e-5);
         const double depth=fmax(0.,1.-amount*amount/2.e-5);
         const double release=pow(1.-depth*depth/128.,step);",
    )?;
    for ch in ['L', 'R'] {
        let x = format!("inputSample{ch}");
        let state = format!("sbSample{ch}");
        let change = format!("{x} += (2.0 * {x} * {x}) * {state};");
        replace(
            name,
            source,
            &change,
            1,
            &format!(
                r"{{
            const double original={x},ratio=2.*{x}*{state},excess=fabs(ratio)-(1.-bend);
            if (excess>0.){{
               const double edge=ratio>0.?2.*{x}:0.;
               {x}=edge-copysign(fabs({x}),{state})*(bend*bend/(excess+bend));
               {state}=({x}-original)/(2.*original*original);
            }}else{{{change}}}
            const double before={state};"
            ),
        )?;
        let commit = format!("{state} = sin({state}*0.015625)*64.0;");
        replace(
            name,
            source,
            &commit,
            1,
            &format!(
                r"
            if(fabs({state}*original)>0.5){state}=copysign(0.5,{state})/fabs(original);
            {commit}
            if(step!=1.){state}=before+({state}-before)*step;
            if(release<1.){{{state}*=release;if(fabs({state})<1.18e-23){state}=0.;}}
        }}"
            ),
        )?;
    }
    Ok(())
}
