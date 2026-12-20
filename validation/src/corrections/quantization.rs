//! Keep both signed accumulators, the C++ slope histories and the
//! original digit scoring. Each test case has a fresh host process.

use super::{replace, unique_offset};
use std::{fmt::Write as _, io};

const GUARD: &str = "std::nextafter(float(UINT32_MAX*1.18e-17),1.f)";

fn custom_resolution(name: &str) -> bool {
    matches!(
        name,
        "Beam"
            | "Dark"
            | "NotJustAnotherDither"
            | "PaulDither"
            | "PaulWide"
            | "RawGlitters"
            | "RawTimbers"
            | "SpatializeDither"
            | "TPDFDither"
            | "TPDFWide"
            | "TapeDither"
            | "VinylDither"
    )
}

pub(super) fn applies(name: &str) -> bool {
    custom_resolution(name)
        || matches!(
            name,
            "DitherMeDiskers"
                | "DitherMeTimbers"
                | "StudioTan"
                | "Monitoring"
                | "Monitoring2"
                | "Monitoring3"
                | "Mastering"
                | "Mastering2"
                | "MasteringMono"
                | "NotJustAnotherCD"
                | "Righteous4"
        )
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    if matches!(name, "DeRez" | "DeRez2") {
        return reducer(name, source);
    }
    if !applies(name) {
        return Ok(());
    }
    // The selected loss control runs the reference one sample at a
    // time. Leave both endpoints and the unaltered word lengths exact.
    let separate = matches!(name, "Dark" | "Beam" | "NotJustAnotherDither");
    if custom_resolution(name) && !separate {
        replace(
            name,
            source,
            "if (derez > 0.0) scaleFactor *= pow(1.0-derez,6);",
            1,
            "static BypassFade resolution;
            double codeMix=resolution.follow(highres ? 1. : 0.,getSampleRate());
            if (derez>0.) {
                double bits=8.*(codeMix*codeMix*(3.-2.*codeMix));
                scaleFactor=float(32768.*exp2(bits)*pow(1.0-derez,6));
            }",
        )?;
        if !matches!(name, "RawGlitters" | "RawTimbers") {
            return Ok(());
        }
    }
    let mastering = matches!(name, "Mastering" | "Mastering2" | "MasteringMono");
    let channels = if name == "MasteringMono" { "L" } else { "LR" };
    if matches!(name, "Dark" | "Beam" | "Monitoring2" | "Monitoring3") || mastering {
        slope_window(name, source, channels, mastering)?;
        // Shift every supported tap even when the current sample rate
        // reads a shorter span. Mastering has both Dark and Ten Nines.
        replace(
            name,
            source,
            "for(int x = depth; x >=0; x--)",
            channels.len() * if mastering { 2 } else { 1 },
            "for(int x = 97; x >=0; x--)",
        )?;
    }
    if mastering
        || matches!(
            name,
            "NotJustAnotherDither" | "NotJustAnotherCD" | "StudioTan" | "Righteous4" | "Monitoring"
        )
    {
        error_age(name, source, channels, mastering)?;
    }
    if mastering {
        mastering_modes(name, source, channels)?;
    }
    if matches!(name, "Monitoring" | "Monitoring2" | "Monitoring3") {
        monitor(name, source)?;
    }
    for c in channels.chars() {
        let input = format!("inputSample{c}");
        let last = format!("lastSample{c}");
        let shaped = format!("shapedSample{c}");
        if matches!(name, "DitherMeDiskers" | "DitherMeTimbers") {
            let stage = format!("{last} -= (noiseShaping{c}*0.125);");
            replace(
                name,
                source,
                &stage,
                1,
                &format!(
                    "{input}=tap{c}.push({input},getSampleRate());
                {last}=tap{c}.center; lastSample2{c}=tap{c}.older;
                {stage}"
                ),
            )?;
            let capture = format!("lastSample2{c} = {last};");
            replace(
                name,
                source,
                &capture,
                1,
                &format!(
                    "tap{c}.feedback({last},outputSample{c},getSampleRate(),noiseShaping{c}); {capture}"
                ),
            )?;
            replace(
                name,
                source,
                &format!("noiseShaping{c} += outputSample{c};"),
                1,
                "",
            )?;
            replace(
                name,
                source,
                &format!("noiseShaping{c} -= lastSample{c};"),
                1,
                "",
            )?;
            replace(
                name,
                source,
                &format!("noiseShaping{c} *= 0.5;"),
                2,
                &format!("noiseShaping{c} *= pow(.5,44100./getSampleRate());"),
            )?;
        }
        if matches!(name, "Dark" | "Beam" | "Monitoring2") || mastering {
            next_step(name, source, &input, 1)?;
        }
        if matches!(
            name,
            "DitherMeDiskers" | "DitherMeTimbers" | "RawGlitters" | "RawTimbers" | "StudioTan"
        ) {
            next_step(name, source, &last, if name == "StudioTan" { 2 } else { 1 })?;
        }
        if name == "Monitoring3" || mastering {
            next_step(name, source, &shaped, 1)?;
            for side in ["Odd", "Even"] {
                let selected = format!("correction = NS{side}{c};");
                replace(
                    name,
                    source,
                    &selected,
                    1,
                    &format!(
                        "NSOdd{c} = std::clamp<double>(NSOdd{c}, -17., 17.);
                     NSEven{c} = std::clamp<double>(NSEven{c}, -17., 17.);
                     {selected}"
                    ),
                )?;
            }
        }
        if matches!(name, "StudioTan" | "Monitoring" | "NotJustAnotherDither") || mastering {
            // This is the upper integer the histogram actually evaluated.
            replace(
                name,
                source,
                &format!("floor({input}+1)"),
                1,
                &format!("ceil({input})"),
            )?;
        }
        if name == "NotJustAnotherDither" {
            let scale = format!("{input} *= scaleFactor;");
            replace(
                name,
                source,
                &scale,
                1,
                &format!(
                    "if ({input}==0. || (scaleFactor<32768. && fabs({input})<={GUARD})) {{
                    {input}=0.; noiseShaping{c}=0.; nj{c}.values.clear();
                }}
                {scale}"
                ),
            )?;
        }
    }
    if separate {
        word_histories(name, source)?;
    }
    Ok(())
}

// Use the original scale and rounding code for each resolution. There
// is no random dither in these three processors. Only run the second
// bank while intentionally degrading the word length during a switch.
fn word_histories(name: &str, source: &mut String) -> io::Result<()> {
    let begin = unique_offset(name, source, "float scaleFactor;")?;
    let open = unique_offset(name, source, "while (--sampleFrames >= 0)")?;
    let tick = unique_offset(name, source, "double inputSampleL = *in1;")?;
    let output = unique_offset(name, source, "*out1 = inputSampleL;")?;
    let close = "*out2 = inputSampleR;";
    let end = unique_offset(name, source, close)? + close.len();
    let mut scale = source
        .get(begin..open)
        .ok_or_else(|| super::source_changed(name, "word scale"))?
        .to_owned();
    let loss = if name == "Beam" {
        "float derez = C;"
    } else {
        "float derez = B;"
    };
    replace(name, &mut scale, loss, 1, "")?;
    let (fields, bind) = if name == "NotJustAnotherDither" {
        replace(name, &mut scale, "static Draws njL,njR;", 1, "")?;
        (
            "double left[13]={1000,301,176,125,97,79,67,58,51,46,1000};
          double right[13]={1000,301,176,125,97,79,67,58,51,46,1000};
          double a=0.,b=0.; Draws l,r;",
            "auto& [bynL,bynR,noiseShapingL,noiseShapingR,njL,njR]=bank;",
        )
    } else {
        (
            "float left[100]{},right[100]{},scale=0.f; unsigned a=0,b=0;",
            "auto& [lastSampleL,lastSampleR,previousScale,idleL,idleR]=bank;",
        )
    };
    let original = source
        .get(tick..output)
        .ok_or_else(|| super::source_changed(name, "word rounding"))?;
    source.replace_range(
        begin..end,
        &format!(
            r"struct Codes {{ {fields} }};
        static Codes cd,hd;
        static BypassFade word;
        {loss}
        if(derez==0.) word.value=highres;
        while (--sampleFrames >= 0) {{
            double mix=word.follow(highres,getSampleRate());
            auto l=fpdL,r=fpdR;
            auto roundGrid=[&](bool highres,Codes& bank){{
                fpdL=l; fpdR=r;
                {bind}
                {scale}
                {original}
                return std::array<double,2>{{inputSampleL,inputSampleR}};
            }};
            std::array<double,2> result;
            if (mix==0.) {{ hd=Codes{{}}; result=roundGrid(false,cd); }}
            else if (mix==1.) {{ cd=Codes{{}}; result=roundGrid(true,hd); }}
            else {{
                const auto a=roundGrid(false,cd), b=roundGrid(true,hd);
                const double x=mix*mix*(3.-2.*mix);
                for(int i=0;i<2;++i) result[i]=a[i]*(1.-x)+b[i]*x;
            }}
            *out1=result[0]; *out2=result[1];"
        ),
    );
    Ok(())
}

// Index an unbounded recording of the original errors in physical time.
// Never interpolate the emitted codes or redraw Paul's random stream.
fn error_age(name: &str, source: &mut String, channels: &str, mastering: bool) -> io::Result<()> {
    let mono = name == "MasteringMono";
    let start = match name {
        "Monitoring" => "int processing = (VstInt32)( A * 16.999 );",
        "StudioTan" => "if (selected != lastMode) {",
        "MasteringMono" => "while (nSampleFrames-- > 0)",
        _ => "while (--sampleFrames >= 0)",
    };
    let storage = if mono {
        "static Draws nA,nB,pA,pB;
        auto& njL=firstQuantizer==this?nA:nB;
        auto& paulL=firstQuantizer==this?pA:pB;"
    } else if mastering {
        "static Draws njL,njR,paulL,paulR;"
    } else {
        "static Draws njL,njR;"
    };
    replace(name, source, start, 1, &format!("{storage} {start}"))?;
    let clear = match name {
        "StudioTan" => Some(start),
        "Righteous4" => Some("if (bitDepth == 3) { noiseShapingL=noiseShapingR=0.;"),
        _ => None,
    };
    if let Some(marker) = clear {
        replace(
            name,
            source,
            marker,
            1,
            &format!("{marker} njL.values.clear(); njR.values.clear();"),
        )?;
    }
    let hz = if mastering {
        "slopeRate"
    } else {
        "getSampleRate()"
    };
    for c in channels.chars() {
        let read = format!("inputSample{c} -= noiseShaping{c};");
        replace(
            name,
            source,
            &read,
            1,
            &format!("noiseShaping{c}=nj{c}.previous({hz}); {read}"),
        )?;
        let store = match name {
            "NotJustAnotherCD" | "Righteous4" => {
                format!("noiseShaping{c} += inputSample{c} - drySample{c};")
            }
            "StudioTan" => format!(
                "if (noiseShaping{c} < -noiseSuppress{c}) noiseShaping{c} = -noiseSuppress{c};"
            ),
            _ => format!(
                "if (noiseShaping{c} < -fabs(inputSample{c})) noiseShaping{c} = -fabs(inputSample{c});"
            ),
        };
        let when = match name {
            "Monitoring" | "NotJustAnotherDither" => format!("if (drySample{c}!=0.)"),
            "StudioTan" => "if (benford && tapL.ready)".to_string(),
            _ => String::new(),
        };
        replace(
            name,
            source,
            &store,
            1,
            &format!("{store} {when} nj{c}.values.push_back(noiseShaping{c});"),
        )?;
        if mastering {
            let count = if mono {
                1
            } else if c == 'L' {
                3
            } else {
                2
            };
            let first = format!("dither{c} = currentDither;");
            super::check_occurrences(name, source, &first, count)?;
            *source = source.replacen(
                &first,
                &format!("{first} previousDither{c}=paul{c}.push(currentDither,1,slopeRate);"),
                1,
            );
            let write = format!("previousDither{c} = currentDither;");
            replace(
                name,
                source,
                &write,
                count,
                &format!("{write} paul{c}.values.back()=currentDither;"),
            )?;
        }
    }
    Ok(())
}

fn next_step(name: &str, source: &mut String, sample: &str, count: usize) -> io::Result<()> {
    replace(
        name,
        source,
        &format!("floor({sample}+1.0)"),
        count,
        &format!("(floor({sample})+1.)"),
    )
}

fn slope_window(
    name: &str,
    source: &mut String,
    channels: &str,
    mastering: bool,
) -> io::Result<()> {
    let mono = name == "MasteringMono";
    let rate = if mono {
        "GetSampleRate()"
    } else {
        "getSampleRate()"
    };
    let beam = name == "Beam";
    let total = if beam {
        "18.*slopeRate/44100.-1."
    } else {
        "17.*slopeRate/44100."
    };
    let mut setup = format!(
        "const double slopeRate={rate}, spanInFrames={total};
      const float edgeWeight=float(spanInFrames-floor(spanInFrames)); int depth=int(spanInFrames);"
    );
    if mono {
        setup.push_str(
            "static const auto *firstQuantizer=this;
            static Draws leftError,rightError;
            auto& errorL=firstQuantizer==this?leftError:rightError;",
        );
    } else if mastering || name == "Monitoring3" {
        setup.push_str("static Draws errorL,errorR;");
    }
    replace(
        name,
        source,
        "int depth = (int)(17.0*overallscale);",
        1,
        &setup,
    )?;
    let banks = if mastering { 2 } else { 1 };
    let sum = if beam {
        "expectedSlewA"
    } else {
        "expectedSlew"
    };
    for c in channels.chars() {
        let h = if matches!(name, "Dark" | "Beam") {
            format!("lastSample{c}")
        } else {
            format!("darkSample{c}")
        };
        let add = format!("{sum} += ({h}[x+1] - {h}[x]);");
        replace(
            name,
            source,
            &add,
            banks,
            &format!(
                "{add}
            if(x+1==depth) {sum} += edgeWeight*float(double({h}[depth+1])-double({h}[depth]));"
            ),
        )?;
        if mastering || name == "Monitoring3" {
            // Ten Nines keeps two opposite accumulators. Retain that
            // implementation and supply its input at the previous tick.
            let odd = format!("NSOdd{c} = (NSOdd{c} * 0.9999999999) + prevShape{c};");
            let start = unique_offset(name, source, &odd)?;
            let branch = source[..start]
                .rfind("if (flip) {")
                .ok_or_else(|| super::source_changed(name, "Ten Nines phase"))?;
            source.insert_str(
                branch,
                &format!(
                    "if(slopeRate!=44100.) {{
                NSOdd{c}=NSEven{c}=0.;
                prevShape{c}=error{c}.previous(slopeRate);
            }} "
                ),
            );
            let low = if name == "Monitoring3" {
                "quantA".to_string()
            } else {
                format!("floor(shapedSample{c})")
            };
            let store = format!("prevShape{c} = ({low} - inputSample{c})*0.9999999999;");
            replace(name,source,&store,1,&format!("{store}
                if(slopeRate!=44100.) error{c}.values.push_back(prevShape{c}-correction*0.9999999999);"))?;
        }
    }
    if !beam {
        replace(
            name,
            source,
            "expectedSlew /= depth;",
            banks * channels.len(),
            "expectedSlew /= float(spanInFrames);",
        )?;
    }
    Ok(())
}

fn monitor(name: &str, source: &mut String) -> io::Result<()> {
    let mut setup = String::new();
    let mut before = String::new();
    for (c, mute) in [('L', 9), ('R', 10)] {
        if name == "Monitoring2" {
            writeln!(setup, "static unsigned idle{c}=0;").expect("write to string");
        }
        let reset = match name {
            "Monitoring" => format!(
                r"const double target[]={{1000,301,176,125,97,79,67,58,51,46,1000}};
                std::copy_n(target,11,byn{c}); noiseShaping{c}=0.; nj{c}.values.clear();"
            ),
            "Monitoring2" => format!("for (auto& x : darkSample{c}) x=0.; idle{c}=0;"),
            _ => format!(
                "for (auto& x : darkSample{c}) x=0.; NSOdd{c}=NSEven{c}=prevShape{c}=0.; error{c}.values.clear();"
            ),
        };
        writeln!(setup, "if ((processing==1)!=(lastMode==1)) {{ {reset} }}")
            .expect("write to string");
        let disconnected = "// clear disconnected outputs";
        replace(
            name,
            source,
            disconnected,
            1,
            &format!("if(silence=={mute} && muted!={mute}){{{reset}}} {disconnected}"),
        )?;
        writeln!(
            before,
            "if (fabs(inputSample{c})<1.18e-23) inputSample{c}=0.;"
        )
        .expect("write to string");
        if name == "Monitoring2" {
            quiet_history(&mut before, c, "(processing == kDKCD ? 32768. : 8388608.)");
        }
    }
    replace(
        name,
        source,
        "lastMode = processing;",
        1,
        &format!("{setup} lastMode=processing;"),
    )?;
    let (marker, count) = if name == "Monitoring" {
        ("if (processing == 1) {", 1)
    } else {
        ("if (processing == kDKCD) {", 2)
    };
    super::check_occurrences(name, source, marker, count)?;
    *source = source.replacen(marker, &format!("{before} {marker}"), 1);
    if name == "Monitoring" {
        for c in ['L', 'R'] {
            let marker = format!("inputSample{c} -= noiseShaping{c};");
            replace(
                name,
                source,
                &marker,
                1,
                &format!(
                    "if (inputSample{c}==0.) {{noiseShaping{c}=0.; nj{c}.values.clear();}} {marker}"
                ),
            )?;
        }
    }
    Ok(())
}

fn quiet_history(setup: &mut String, c: char, steps: &str) {
    writeln!(
        setup,
        "if (float(fabs(inputSample{c})*{steps})>=0.5f) idle{c}=0;
        else if (idle{c}<unsigned(2048.*slopeRate/44100.)) ++idle{c};
        else {{ for (auto& x : darkSample{c}) x=0.; inputSample{c}=0.; }}"
    )
    .expect("write to string");
}

fn mastering_modes(name: &str, source: &mut String, channels: &str) -> io::Result<()> {
    // The AU menu starts at one. Stereo's normalized selection starts at zero.
    let mode = if name == "MasteringMono" {
        "dither"
    } else {
        "dither + 1"
    };
    let mut setup = String::new();
    let mut quiet = String::new();
    let mut njad = String::new();
    for c in channels.chars() {
        writeln!(
            setup,
            "static unsigned idle{c}=0;
            if ({mode}!=1) idle{c}=0;
            if ({mode}!=2) {{ NSOdd{c}=NSEven{c}=prevShape{c}=0.; error{c}.values.clear(); }}
            if ({mode}>2) for (auto& x : darkSample{c}) x=0.;
            if ({mode}!=5) {{ noiseShaping{c}=0.; nj{c}.values.clear(); }}"
        )
        .expect("write to string");
        quiet_history(&mut quiet, c, "8388608.");
        writeln!(
            njad,
            "if (fabs(inputSample{c})<1.18e-23) inputSample{c}=0.;"
        )
        .expect("write to string");
        replace(
            name,
            source,
            &format!("inputSample{c} = fpd{c} * 1.18e-17;"),
            1,
            &format!("inputSample{c}=fpd{c} * (({mode}==1 || {mode}==5) ? 1.18e-37 : 1.18e-17);"),
        )?;
    }
    let marker = format!("switch ({mode})");
    replace(name, source, &marker, 1, &format!("{setup} {marker}"))?;
    replace(name, source, "case 1:", 1, &format!("case 1: {quiet}"))?;
    replace(name, source, "case 5:", 1, &format!("case 5: {njad}"))
}

// Keep the original capture, companding and rounding statements. Locate
// each crossing within the host frame and convolve both outstanding
// changes with the original two-point softener at its design rate.
fn reducer(name: &str, source: &mut String) -> io::Result<()> {
    replace(
        name,
        source,
        "targetA /= overallscale;",
        1,
        r"const double dt=44100./getSampleRate();
       const double chase=dt==1. ? 0.001 : -expm1(log(0.999)*dt);",
    )?;
    replace(
        name,
        source,
        "incrementA = ((incrementA*999.0)+targetA)/1000.0;",
        1,
        r"const double rise=(targetA-incrementA)*chase;
       const double cycles=targetA*dt-999.*rise;
       incrementA+=rise;",
    )?;
    replace(
        name,
        source,
        "incrementB = ((incrementB*999.0)+targetB)/1000.0;",
        1,
        r"incrementB+=(targetB-incrementB)*chase;
       if (incrementB<std::numeric_limits<double>::min()) incrementB=0.;",
    )?;
    replace(
        name,
        source,
        "position += incrementA;",
        1,
        r"struct Capture {
           double l=0.,r=0.,age=2.,s=1.;
           double residual() const {return age<1. ? 1.-age*s : (2.-age)*(1.-s);}
       };
       static Capture now,old;
       old.age=fmin(2.,old.age+dt); now.age=fmin(2.,now.age+dt);
       position+=cycles;",
    )?;
    replace(
        name,
        source,
        "if (position > 1.0)",
        1,
        "if (position >= 1.0)",
    )?;
    replace(
        name,
        source,
        "position -= 1.0;",
        1,
        r"position -= 1.0;
        const double remaining=fmin(position/cycles,1.);
        old=now;
        now.l=heldSampleL; now.r=heldSampleR;
        now.age=dt*remaining;
        now.s=(1.+incrementA)*0.5;",
    )?;
    for side in ["L", "R"] {
        let last = format!("lastSample{side}");
        let input = format!("inputSample{side}");
        let output = format!("outputSample{side}");
        replace(
            name,
            source,
            &format!("({last} * position) + ({input} * (1.0-position))"),
            1,
            &format!("({last} * remaining) + ({input} * (1.0-remaining))"),
        )?;
        let ch = side.to_ascii_lowercase();
        replace(
            name,
            source,
            &format!("{input} = {output};"),
            1,
            &format!(
                r"{{
            double p=now.residual(),q=fmin(p,old.residual());
            {input}=heldSample{side}*(1.-p)+now.{ch}*(p-q)+old.{ch}*q;
        }}"
            ),
        )?;
    }
    if name == "DeRez2" {
        let start = unique_offset(name, source, "if (inputSampleL != lastOutputSampleL)")?;
        let end = unique_offset(name, source, "lastDrySampleL = drySampleL;")?;
        source.replace_range(
            start..end,
            r"
        double edge=fmin(1.,(1.-fabs(now.age-1.))+(1.-fabs(old.age-1.)))*(1.-hard);
        inputSampleL=inputSampleL*(1.-edge)+lastDrySampleL*edge;
        inputSampleR=inputSampleR*(1.-edge)+lastDrySampleR*edge;
        ",
        );
        super::automation::smooth(
            name,
            source,
            "double drySampleL = inputSampleL;",
            &["hard", "wet"],
        )?;
    }
    Ok(())
}
