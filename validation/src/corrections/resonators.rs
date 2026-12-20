//! Keep inactive resonators advancing and preserve the two distinct
//! Air responses as Hiss crosses its central flat interval.
use super::{blocks, check_occurrences, replace};
use std::{fmt::Write, io};

fn gain_ramp(name: &str) -> (&'static str, &'static str) {
    if name == "Energy2" {
        ("GainRamp", "level")
    } else {
        ("ControlRamp", "follow")
    }
}

fn bands(name: &str, source: &mut String) -> io::Result<String> {
    let mut controls = String::new();
    let names: &[&str] = if name == "Air2" {
        controls.push_str(
            "static BypassFade mode; double split = mode.follow(fabs(hiIntensity)>0.0001,44100.);
                static ControlRamp silk; intensity=silk.follow(intensity,88);",
        );
        // The old Hiss flag also controls whether Air alternates
        // between banks. Reuse the original body for the fixed B path.
        blocks(
            name,
            source,
            "if (fabs(airIntensity) > 0.0001) {",
            1,
            |_, body| {
                check_occurrences(name, body, " + airFactor", 4)?;
                let pair = body.replace(" + airFactor", " + split*airFactor");
                let solo = body.replace(" + airFactor", " + (1.-split)*airFactor");
                Ok(format!("{pair}
            {{
                const bool flop=false;
                static bool flipB=false;
                static double airOddBL=0.,airOddBR=0.,airEvenBL=0.,airEvenBR=0.,airPrevBL=0.,airPrevBR=0.;
                {solo}
            }}"))
            },
        )?;
        &["hi", "triplet", "air"]
    } else {
        &[
            "duo", "triplet", "quad", "quint", "sext", "sept", "oct", "nint",
        ]
    };
    let (ramp, follow) = gain_ramp(name);
    for &band in names {
        let x = format!("{band}Intensity");
        if band != "air" {
            replace(name, source, &format!("if (fabs({x}) > 0.0001) {{"), 1, "{")?;
        }
        write!(
            controls,
            "static {ramp} gain{band};
            {x}=gain{band}.{follow}(fabs({x})>0.0001?{x}:0.,88);"
        )
        .expect("write to string");
        if name == "Air2" {
            write!(controls, "{band}Q=1.5+fabs({x}*0.5);").expect("write to string");
        }
    }
    Ok(controls)
}

// Process only the correction on the 44.1 kHz design clock. Delay
// both the control values at capture and the unfiltered direct path.
pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    replace(
        name,
        source,
        "overallscale *= getSampleRate();",
        1,
        "overallscale = 1.;",
    )?;
    let (targets, direct) = if name == "Air2" {
        replace(
            name,
            source,
            "if (drymix < 1.0) {drySampleL *= drymix; drySampleR *= drymix;}",
            1,
            "",
        )?;
        (
            "hiIntensity,tripletIntensity,airIntensity,hiQ,tripletQ,airQ,intensity,mix",
            "drySampleL*drymix,drySampleR*drymix",
        )
    } else {
        (
            "duoIntensity,tripletIntensity,quadIntensity,quintIntensity,sextIntensity,septIntensity,octIntensity,nintIntensity,mix",
            "drySampleL,drySampleR",
        )
    };
    let gains = bands(name, source)?;
    let (ramp, follow) = gain_ramp(name);
    let dry = if name == "Air2" {
        "static ControlRamp directGain; double dryTarget=drymix;
         double drymix=directGain.follow(dryTarget,int(getSampleRate()*0.002));"
    } else {
        ""
    };
    let count = targets.split(',').count();
    replace(
        name,
        source,
        "cycle++;",
        1,
        &format!(
            "static ParallelCorrection<{count}> converter(getSampleRate());
        static {ramp} blend; double mixTarget=mix;
        double mix=blend.{follow}(mixTarget,int(getSampleRate()*0.002));
        {dry}
        inputSampleL=fabs(*in1)<1.18e-23?0.:*in1;
        inputSampleR=fabs(*in2)<1.18e-23?0.:*in2;
        if(converter.capture(inputSampleL,inputSampleR,{{{direct}}},{{{targets}}})){{
            auto [{targets}] = converter.controls;
            if(fabs(inputSampleL)<1.18e-23) inputSampleL = fpdL * 1.18e-17;
            if(fabs(inputSampleR)<1.18e-23) inputSampleR = fpdR * 1.18e-17;
            {gains}\n            cycle++;"
        ),
    )?;
    replace(
        name,
        source,
        "inputSampleL += drySampleL;",
        1,
        "converter.wet.push_back({inputSampleL,inputSampleR});
         }
         converter.output(inputSampleL,inputSampleR,drySampleL,drySampleR);
         inputSampleL += drySampleL;",
    )
}
