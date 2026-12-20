//! Physical intervals and edit timing in short-memory nonlinear processors.
use super::replace;
use std::io;

pub(super) fn applies(name: &str) -> bool {
    matches!(
        name,
        "PurestDrive" | "Gringer" | "HighImpact" | "Sweeten" | "DustBunny"
    )
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    match name {
        "PurestDrive" => super::drive_rates::purest_drive(name, source),
        "Gringer" => gringer(name, source),
        "HighImpact" => replace(
            name,
            source,
            "double threshold = (1.25 - out);",
            1,
            "static GainRamp boostRamp, sustainRamp, slewRamp;
         const int duration=int(0.002*getSampleRate());
         const double threshold=slewRamp.follow(1.25-out,duration);
         sustain=sustainRamp.follow(sustain,duration);
         density=boostRamp.follow(fmax(0.,ceil(density)-1.)+out,duration);
         out=density-fmax(0.,ceil(density)-1.);",
        ),
        "Sweeten" => sweeten(name, source),
        "DustBunny" => dust(name, source),
        _ => Ok(()),
    }
}

fn gringer(name: &str, source: &mut String) -> io::Result<()> {
    let original = "inbandL[0] = 0.025/overallscale;";
    replace(
        name,
        source,
        original,
        1,
        &format!(
            "const double reference=2.*M_PI*.025, angle=reference/overallscale;
         const double q=.001*((sin(angle)/angle)/(sin(reference)/reference));
         {original}"
        ),
    )?;
    replace(name, source, "[1] = 0.001;", 4, "[1] = q;")
}

fn sweeten(name: &str, source: &mut String) -> io::Result<()> {
    replace(
        name,
        source,
        "int cycleEnd = floor(overallscale);",
        1,
        "int cycleEnd = 1;",
    )?;
    replace(
        name,
        source,
        "double sweetSample = inputSampleL;",
        1,
        "static GainRamp sweetRamp;
         const double amount=sweetRamp.follow(sweet,int(0.002*getSampleRate()));
         double sweetSample = inputSampleL;",
    )?;
    replace(
        name,
        source,
        "sweetSample = (sweetSample*sweetSample*sweet);",
        2,
        "sweetSample = sweetSample*sweetSample*amount;
         if(sweetSample>8.)sweetSample=16.-64./sweetSample;",
    )?;
    for n in [0, 4, 8, 12] {
        let average = format!("sweetSample = (sweetSample + savg[{n}]) * 0.5;");
        replace(
            name,
            source,
            &average,
            1,
            &format!(
                "static TimedHistory average{n}; savg[{n}]=average{n}.push(sweetSample,overallscale); {average}"
            ),
        )?;
    }
    Ok(())
}

fn dust(name: &str, source: &mut String) -> io::Result<()> {
    replace(
        name,
        source,
        "inputSampleL = *in1;",
        1,
        "inputSampleL = *in1;
         static SettingFade mask; mask.follow(int(bunny),44100.);
         auto gate=[&](float v){
            unsigned bits; std::memcpy(&bits,&v,sizeof(v));
            bool old=bits&mask.a, next=bits&mask.b;
            return old==next?(old?v:0.f):float(double(v)*(next?mask.mix:1.-mask.mix));
         };",
    )?;
    for x in [
        "LataHalfwaySample",
        "RataHalfwaySample",
        "inputSampleL",
        "inputSampleR",
    ] {
        replace(
            name,
            source,
            &format!("if (((*(unsigned int*)&{x})&bunny)==0) {x}=0.0;"),
            1,
            &format!("{x}=gate({x});"),
        )?;
    }
    Ok(())
}
