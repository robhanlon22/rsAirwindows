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
        let anchor = "double K = tan(M_PI * biquadM2[0]);";
        let sections = [
            "biquadM2",
            "biquadM7",
            "biquadM10",
            "biquadS3",
            "biquadS5",
            "biquadL3",
            "biquadL7",
            "biquadR3",
            "biquadR7",
        ];
        let mut fit = String::from("if (getSampleRate()!=44100.) {\n");
        for band in sections {
            use std::fmt::Write as _;
            write!(
                fit,
                "{{ double a=2.*M_PI*{band}[0],b=a*getSampleRate()/44100.;
              {band}[1]*=(sin(a)/a)/(sin(b)/b); }}\n"
            )
            .expect("write to string");
        }
        fit.push_str("}\n");
        fit.push_str(anchor);
        replace(name, source, anchor, 1, &fit)?;
    }
    Ok(())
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
