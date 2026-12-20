//! Reference calibration of bandwidth and time constants.
use super::{replace, unique_offset};
use std::io;

pub(super) fn applies(name: &str) -> bool {
    matches!(
        name,
        "Srsly"
            | "Srsly2"
            | "Srsly3"
            | "NCSeventeen"
            | "Focus"
            | "Distortion"
            | "SmoothEQ3"
            | "Elliptical"
            | "Hermepass"
    )
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    if name == "CStrip" {
        for ch in ['L', 'R'] {
            let guard = format!("if (fabs(inputSample{ch})<1.18e-23)");
            let next = format!("if (!gatedStripInput && fabs(inputSample{ch})<1.18e-23)");
            replace(name, source, &guard, 1, &next)?;
        }
    }
    if matches!(name, "Pear" | "Pear2") {
        pear(name, source)?;
    }
    if matches!(name, "ConsoleLAChannel" | "ConsoleLABuss") {
        let controls: &[&str] = if name == "ConsoleLAChannel" {
            &["mid", "bass", "gain"]
        } else {
            &["gain"]
        };
        for &c in controls {
            let line = format!("double {c} = ({c}A*temp)+({c}B*(1.0-temp));");
            let mut code = format!(
                "static ControlRamp {c}Ramp; double {c}={c}Ramp.follow({c}B,int(getSampleRate()*.002));"
            );
            if c == "mid" {
                code.push_str(
                    "static ControlRamp trebleRamp;
                    double trebleTarget=treble;
                    double treble=trebleRamp.follow(trebleTarget,int(getSampleRate()*.002));",
                );
            }
            replace(name, source, &line, 1, &code)?;
        }
    }
    if name == "NCSeventeen" {
        for stage in ['A', 'B'] {
            for ch in ['L', 'R'] {
                let state = format!("iirSample{stage}{ch}");
                let old = format!("{state} = ({state} * 0.9)");
                let new = format!(
                    "PoleDelay delay{state}({state},inputSample{ch},0.1,getSampleRate());\n{old}"
                );
                replace(name, source, &old, 1, &new)?;
            }
        }
    }
    if matches!(name, "Focus" | "Distortion") {
        let first = unique_offset(name, source, "switch (mode)")?;
        let after = if name == "Focus" {
            "if (output != 1.0)"
        } else {
            "for (int x = 1; x < (stages/2); x++)"
        };
        let end = unique_offset(name, source, after)?;
        let shape = &source[first..end];
        source.replace_range(
            first..end,
            &format!(
                "static SettingFade fade;
             fade.follow(mode,getSampleRate());
             auto shape=[](int mode,double &inputSampleL,double &inputSampleR) {{
                 {shape}
             }};
             double a=inputSampleL,b=inputSampleR;
             shape(fade.a,inputSampleL,inputSampleR);
             if(fade.a!=fade.b) {{
                shape(fade.b,a,b);
                inputSampleL=inputSampleL*(1.-fade.mix)+a*fade.mix;
                inputSampleR=inputSampleR*(1.-fade.mix)+b*fade.mix;
             }}
             "
            ),
        );
    }
    if name == "SmoothEQ3" {
        for (tag, freq, signal) in [("high", "4000.0", "treble"), ("low", "200.0", "mid")] {
            let old = format!("2.0*M_PI*({freq}/getSampleRate())");
            replace(name, source, &old, 1, &format!("2.0*M_PI*({freq}/96000.)"))?;
            for ch in ['L', 'R'] {
                let state = format!("{tag}Fast{ch}IIR");
                let anchor = format!("{state} = ({state}*{tag}Coef)");
                let fit = format!(
                    "PoleDelay {state}Delay({state},{signal}Fast{ch},1.-{tag}Coef,
                    44100.*(tan(M_PI*{freq}/96000.)/tan(M_PI*{freq}/getSampleRate())));
                    {anchor}"
                );
                replace(name, source, &anchor, 1, &fit)?;
            }
        }
    }
    if matches!(name, "Elliptical" | "Hermepass") {
        replace(name, source, "0.1 / overallscale", 1, "(A==0. ? 0. : 0.1)")?;
        let lanes: &[&str] = if name == "Elliptical" {
            &[""]
        } else {
            &["L", "R"]
        };
        for ch in lanes {
            let temp = if ch.is_empty() {
                "temp".to_string()
            } else {
                format!("tempSample{ch}")
            };
            for stage in 'A'..='H' {
                let state = format!("iir{stage}{ch}");
                let anchor = format!("{state} = ({state} *");
                let next = format!(
                    "PoleDelay {state}Delay({state},{temp},new{stage},getSampleRate());\n{anchor}"
                );
                replace(name, source, &anchor, 1, &next)?;
            }
        }
    }
    if matches!(name, "Srsly" | "Srsly2" | "Srsly3") {
        spatial(name, source)?;
    }
    Ok(())
}

// Keep the original coefficient setup and 44.1 kHz loop. Above
// the reference, solve a second bandpass on the rejected signal.
fn spatial(name: &str, source: &mut String) -> io::Result<()> {
    use std::fmt::Write as _;
    let anchor = "double K = tan(M_PI * biquadM2[0]);";
    let mut setup = String::from(
        r"
        struct SpatialTail {
            double z1=0., z2=0., gain=0., pole=0., limit=0.;
            void tune(double *p,double rate) {
                double a=2.*M_PI*p[0], b=a*rate/44100., q=p[1];
                double ratio=(sin(a)/a)/(sin(b)/b);
                p[1] *= ratio;
                double k=tan(a/2.), ref=tan(b/2.);
                double x=tan(M_PI*16537.5/rate), y=tan(M_PI*0.375);
                double slope=fmax(0., k/((x*x-k*k)*ratio) - ref*y/(x*(y*y-ref*ref)))/q;
                double tau=fmax(2.*slope,rate/(4.*M_PI*44100.));
                gain=slope/((1.+tau)*(1.+tau));
                pole=(1.-tau)/(1.+tau);
                limit=1.+(1.+ref*ref)/ref*q;
            }
            double process(double *p,int n,double x,double drive) {
                x *= fmin(fabs(1.+x*drive),limit);
                const double c=(z1 + gain*((1.-p[2])*x-p[n])) / (1.+gain*(1.-p[2]));
                double y=(x-c)*p[2]+p[n];
                p[n]=p[n+1]-y*p[5];
                p[n+1]=(x-c)*p[4]-y*p[6];
                y += c;
                z1=z2-2.*pole*c;
                z2=-gain*(x-y)-pole*pole*c;
                return y;
            }
        };
        static SpatialTail tails[9];
        if (getSampleRate()>44100.) {
    ",
    );
    let driven = name == "Srsly3";
    if driven {
        replace(
            name,
            source,
            "double tempSample = (mid * dia0)",
            1,
            "double tempSample; tempSample = (mid * dia0)",
        )?;
    }
    for (index, suffix) in ["M2", "M7", "M10", "S3", "S5", "L3", "L7", "R3", "R7"]
        .into_iter()
        .enumerate()
    {
        let band = format!("biquad{suffix}");
        let right = suffix.starts_with('R');
        let state = if right && !driven { 9 } else { 7 };
        let input = match suffix.as_bytes()[0] {
            b'M' => "mid",
            b'S' => "side",
            b'L' => "isoSampleL",
            _ => "isoSampleR",
        };
        let factor = if driven {
            "dia0".to_owned()
        } else {
            format!("{band}[2]")
        };
        let drive = if driven { "nonLin" } else { "0." };
        let start = unique_offset(
            name,
            source,
            &format!("tempSample = ({input} * {factor}) + {band}[{state}];"),
        )?;
        let end = unique_offset(name, source, &format!("double {suffix}Sample ="))?;
        let original = &source[start..end];
        let edit = format!(
            "if(getSampleRate()>44100.) tempSample=tails[{index}].process({band},{state},{input},{drive}); else {{ {original} }}\n"
        );
        source.replace_range(start..end, &edit);
        writeln!(setup, "tails[{index}].tune({band},getSampleRate());")
            .expect("writing to a string cannot fail");
    }
    setup.push_str("}\n");
    setup.push_str(anchor);
    replace(name, source, anchor, 1, &setup)
}

fn pear(name: &str, source: &mut String) -> io::Result<()> {
    let count = if name == "Pear" { 10 } else { 16 };
    let header = "for (int x = 0; x < maxPoles; x += 4) {";
    let start = unique_offset(name, source, header)?;
    let end = unique_offset(name, source, "inputSampleL *= wet;")?;
    let body = source[start + header.len()..end]
        .trim_end()
        .trim_end_matches('}');
    let setup = if name == "Pear" {
        "static ControlRamp frequency,mix;
         const double requested=freq;
         double freq=frequency.follow(requested,duration);
         double value=mix.follow(C,duration);
         double wet=2.*value-1.,dry=fmin(1.,2.-2.*value);"
    } else {
        ""
    };
    source.replace_range(
        start..end,
        &format!(
            "
        const int duration=int(getSampleRate()*.002);
        {setup}
        static StageFade<{count}> active;
        active.select(int(ceil(maxPoles/4.)),getSampleRate());
        double sumL=inputSampleL*active.tap(0),sumR=inputSampleR*active.tap(0);
        for(int x=0;x<4*active.end;x+=4) {{
            {body}
            const double weight=active.tap(x/4+1);
            sumL+=inputSampleL*weight;
            sumR+=inputSampleR*weight;
        }}
        inputSampleL=sumL; inputSampleR=sumR;
        "
        ),
    );
    if name == "Pear2" {
        for control in ["freq", "nonLin", "wet"] {
            let original = format!("double {control} = ({control}A*temp)+({control}B*(1.0-temp));");
            let next = format!(
                "static ControlRamp {control}Control; double {control}={control}Control.follow({control}B,int(getSampleRate()*.002));"
            );
            replace(name, source, &original, 1, &next)?;
        }
    }
    Ok(())
}
