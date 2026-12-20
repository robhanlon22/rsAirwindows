//! Physical feedback intervals in the drive and distortion processors.
use super::{replace, unique_offset};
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
    if name == "ShortBuss" {
        return short_buss(name, source);
    }
    if matches!(name, "C5RawChannel" | "C5RawBuss") || super::console5_servo(name) {
        return console_difference(name, source);
    }
    if matches!(name, "Density" | "Density2") {
        replace(name,source,"density = density * fabs(density);",1,
            "static GainRamp stages;
             const double target=density>1.?ceil(density*density)-1.+density-(ceil(density)-1.):density;
             density=stages.follow(target,int(0.002*getSampleRate()));
             out=fabs(density);
             if(out>1.)out-=ceil(out)-1.;")?;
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
                &format!("({sample}{ch} - prior{ch}.push({sample}{ch},getSampleRate()/44100.))"),
            )?;
        }
        let anchor = "while (--sampleFrames >= 0)";
        replace(
            name,
            source,
            anchor,
            1,
            &format!("static TimedHistory priorL,priorR;{anchor}"),
        )?;
    }
    if !matches!(name, "Drive" | "Density" | "Spiral2" | "DrumSlam") {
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
        let coeff = if name == "Spiral2" {
            "pow(B,3.0)"
        } else {
            "pow(B,3)"
        };
        replace(name, source, &format!("{coeff}/overallscale"), 1, coeff)?;
    }
    if name == "Spiral2" {
        for ch in ['L', 'R'] {
            let marker = format!("double drySample{ch} = inputSample{ch};");
            replace(
                name,
                source,
                &marker,
                1,
                &format!(
                    "{marker}static TimedHistory presence{ch};prevSample{ch}=presence{ch}.push(inputSample{ch},overallscale);"
                ),
            )?;
        }
    }
    // In the original each update visits just one bank. Give the two
    // branches a common sequence of completed filter states and read
    // the update two design ticks back, including fractional host ages.
    let marker = if name == "Spiral2" {
        "if (flip)"
    } else {
        "if (fpFlip)"
    };
    let stages = &["AC", "BD", "EG", "FH"][..];
    for (stage, pair) in if drum { stages } else { &["AB"] }.iter().enumerate() {
        for ch in ['L', 'R'] {
            let history = format!("bass{stage}{ch}");
            replace(
                name,
                source,
                marker,
                1,
                &format!("static TimedHistory {history};{marker}"),
            )?;
            for bank in pair.chars() {
                let cell = format!("iirSample{bank}{ch}");
                let update = format!("{cell} = ({cell} *");
                let start = unique_offset(name, source, &update)?;
                let end = start
                    + source[start..]
                        .find(';')
                        .ok_or_else(|| super::source_changed(name, &update))?
                    + 1;
                source.replace_range(
                    start..end,
                    &format!(
                        "{cell}={history}.read(2.*overallscale-1.);
                            {original}{history}.data.push_back({cell});",
                        original = &source[start..end]
                    ),
                );
                if !drum {
                    super::cuts::discharge(
                        name,
                        source,
                        &update,
                        "iirAmount",
                        std::iter::once(cell),
                    )?;
                }
            }
        }
    }
    Ok(())
}

fn console_difference(name: &str, source: &mut String) -> io::Result<()> {
    let raw = name.starts_with("C5Raw");
    let role = if name.ends_with("Buss") {
        "Buss"
    } else {
        "Channel"
    };
    let shape = if name.ends_with("Channel") {
        "asin"
    } else {
        "sin"
    };
    if raw {
        replace(
            name,
            source,
            "centering = 1.0 - pow(centering,5);",
            1,
            "const double overallscale=getSampleRate()*(1./44100.);
             centering=pow(1.0-pow(centering,5),1./overallscale);",
        )?;
    } else {
        super::dynamics_rates::chase(name, source, 44100)?;
    }
    for ch in ['L', 'R'] {
        let delta = format!("lastSample{role}{ch} - inputSample{ch}");
        replace(name, source, &delta, 1, &format!("({delta})*overallscale"))?;
        let value = format!("lastFX{role}{ch} + {shape}(difference{ch})");
        replace(name, source, &value, 1, &format!("{value}/overallscale"))?;
        if !raw {
            let correction = format!("(iirCorrect{ch} * 0.0000005)");
            replace(
                name,
                source,
                &correction,
                1,
                &format!("{correction}*(44100./getSampleRate())"),
            )?;
        }
    }
    Ok(())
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
