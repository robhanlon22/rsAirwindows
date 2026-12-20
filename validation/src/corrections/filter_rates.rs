//! Clock-dependent filter behavior in the temporary C++ comparison copy.
use super::replace;
use std::{fmt::Write as _, io};

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    if name == "ZAcidLowpass" {
        return fractional_wrap(name, source);
    }
    if matches!(name, "YBandpass" | "YLowpass" | "YHighpass" | "YNotch") {
        // Preserve interpolation in coefficient space without using the
        // host callback size as its duration. The wet kernel runs at 44.1.
        for (id, endpoint) in ["a0", "a1", "a2", "b1", "b2"].into_iter().enumerate() {
            if endpoint == "a1" && name == "YBandpass" {
                continue;
            }
            let (kind, digit) = endpoint.split_at(1);
            let slot = |bank: &str| format!("biquad[biq_{kind}{bank}{digit}]");
            let old = format!(
                "{} = ({}*temp)+({}*(1.0-temp));",
                slot(""),
                slot("A"),
                slot("B")
            );
            let new = format!(
                "static ControlRamp coeff{id}; {} = coeff{id}.follow({},88);",
                slot(""),
                slot("B")
            );
            replace(name, source, &old, 1, &new)?;
        }
        for gain in ["powFactor", "inTrim", "outTrim"] {
            let old = format!("double {gain} = ({gain}A*temp)+({gain}B*(1.0-temp));");
            let new = format!(
                "static ControlRamp {gain}Ramp; double {gain} = {gain}Ramp.follow({gain}B,88);"
            );
            replace(name, source, &old, 1, &new)?;
        }
    }
    if name == "Isolator3" {
        let mut transfer = String::from(
            "static double previousWidth=0.;
            const double width=cos(M_PI*hiquadA[biq_freq]);
            if(previousWidth>0. && width>previousWidth) {
                const double gain=previousWidth/width;",
        );
        for bank in ["hiquad", "biquad"] {
            for stage in 'A'..='G' {
                for lane in ["L1", "L2", "R1", "R2"] {
                    writeln!(transfer, "{bank}{stage}[biq_s{lane}] *= gain;")
                        .expect("write to String");
                }
            }
        }
        let marker = "while (--sampleFrames >= 0)";
        transfer.push_str("} previousWidth=width;");
        transfer.push_str(marker);
        replace(name, source, marker, 1, &transfer)?;
    }
    if name == "SmoothEQ" {
        replace(name, source, "0.00025", 12, "(11.025 / getSampleRate())")?;
    }
    if name == "BiquadPlus" {
        replace(
            name,
            source,
            "if (biquad[biq_freq] < 0.0001) biquad[biq_freq] = 0.0001;",
            1,
            "biquad[biq_freq] = fmax(4.41/getSampleRate(),biquad[biq_freq]);",
        )?;
        // Preserve the C++ coefficient interpolation, using the currently
        // audible taps as its starting point on a response menu edit.
        replace(
            name,
            source,
            "double buf = (double)sampleFrames/inFramesToProcess;",
            1,
            "static int previousType=0;
         static double start[5]={};
         static ControlRamp transition;
         if(previousType && previousType!=type) {
            start[0]=biquad[biq_a0]; start[1]=biquad[biq_a1]; start[2]=biquad[biq_a2];
            start[3]=biquad[biq_b1]; start[4]=biquad[biq_b2];
            transition.follow(1.,0);
         }
         previousType=type;
         double buf=transition.follow(0.,int(getSampleRate()*0.002));
         if(buf>0.) {
            biquad[biq_aA0]=start[0]; biquad[biq_aA1]=start[1]; biquad[biq_aA2]=start[2];
            biquad[biq_bA1]=start[3]; biquad[biq_bA2]=start[4];
         }",
        )?;
    }
    if name == "Righteous4" {
        replace(
            name,
            source,
            "IIRscaleback /= overallscale;",
            1,
            "IIRscaleback = 1.-pow(1.-IIRscaleback,1./overallscale);",
        )?;
        replace(
            name,
            source,
            "*0.0009)",
            4,
            "*(overallscale==1. ? 0.0009 : 0.0009*(1.-IIRscaleback)/0.0002597))",
        )?;
        replace(
            name,
            source,
            "midAmount /= overallscale;",
            1,
            "if(overallscale!=1.) midAmount=1.-pow(1.-midAmount,1./overallscale);",
        )?;
        replace(
            name,
            source,
            "gwAfactor -= (overallscale*0.05);",
            1,
            "gwAfactor -= 0.05;",
        )?;
        for ch in ["L", "R"] {
            let marker =
                format!("gwB{ch} = gwA{ch}; gwA{ch} = tempSample = (inputSample{ch}-gwPrev{ch});");
            replace(
                name,
                source,
                &marker,
                1,
                &format!(
                    "static TimedHistory wear{ch};
                gwPrev{ch}=wear{ch}.push(inputSample{ch},overallscale);
                gwB{ch}=gwPrev{ch}-wear{ch}.read(2.*overallscale);
                gwA{ch}=tempSample=inputSample{ch}-gwPrev{ch};"
                ),
            )?;
            let marker = format!("\n\t\tdrySample{ch} = inputSample{ch};");
            replace(
                name,
                source,
                &marker,
                1,
                &format!(
                    "{marker}
                static TimedHistory clip{ch};
                lastSample{ch}=clip{ch}.push(inputSample{ch},overallscale);"
                ),
            )?;
        }
    }
    if matches!(name, "Mastering" | "Mastering2" | "MasteringMono") {
        master(name, source)?;
    }
    Ok(())
}

// Keep the original accumulator, point rotation and readout. At a
// fractional wrap, finish the later candidate endpoint on the next
// sample. The old cubic supplies the other side of the wrap sample.
fn fractional_wrap(name: &str, source: &mut String) -> io::Result<()> {
    let marker = "bezA[bez_cycle] += cutoff;";
    replace(
        name,
        source,
        marker,
        1,
        "static double pending=0.,sumL=0.,sumR=0.;
        double carry=pending,oldL=0.,oldR=0.;
        pending=0.;
        bezA[bez_cycle] += cutoff;
        if(bezA[bez_cycle]>1.) {
            double x=fmin(1.,(bezA[bez_cycle]-1.)*32./cutoff);
            pending=1.-x*x*(3.-2.*x);
        }",
    )?;
    for ch in ['L', 'R'] {
        let sample = format!("inputSample{ch}");
        let accum = format!("bezA[bez_Samp{ch}]");
        replace(
            name,
            source,
            &format!("{accum} += ({sample} * cutoff);"),
            1,
            &format!(
                "if(carry>0.) {{
                double late=(sum{ch}+{sample}*cutoff)*(1.-meltdown)+{sample}*meltdown;
                bezA[bez_A{ch}] += carry*(late-bezA[bez_A{ch}]);
                {accum}={sample}*cutoff*(1.-carry);
            }} else {accum}+={sample}*cutoff;
            if (pending>0.) {{
                sum{ch}={accum};
                double t=acidTrim;
                old{ch}=bezA[bez_D{ch}]*pow(1.-t,3.)+bezA[bez_C{ch}]*3.*pow(1.-t,2.)*t
                    +bezA[bez_B{ch}]*3.*(1.-t)*t*t+bezA[bez_A{ch}]*pow(t,3.);
            }}"
            ),
        )?;
        let start = format!("{sample} = (mid{ch}*under)");
        replace(
            name,
            source,
            &start,
            1,
            &format!("mid{ch}=mid{ch}*(1.-pending)+old{ch}*pending; {start}"),
        )?;
    }
    Ok(())
}

// Keep the original processors, including quantizer state, on both
// sides of the independently implemented full-history converter. Move
// only the drive, tone, clip and slew statements inside its tick.
fn master(name: &str, source: &mut String) -> io::Result<()> {
    let mono = name == "MasteringMono";
    let side = name == "Mastering2";
    let first = if side {
        "double iirSide = "
    } else {
        "double threshSinew = "
    };
    let start = super::unique_offset(name, source, first)?;
    let end = super::unique_offset(name, source, "int dither = ")?;
    if start >= end {
        return Err(super::source_changed(name, "mastering control order"));
    }
    let mut tuning = source[start..end].to_owned();
    source.replace_range(start..end, "");
    let mut capture = Vec::new();
    let mut controls = String::new();
    for (i, c) in (if side { "ABCDEF" } else { "ABCDE" }).chars().enumerate() {
        if mono {
            let original = format!("GetParameter( kParam_{c} )");
            capture.push(original.clone());
            tuning = tuning.replace(&original, &c.to_string());
        } else {
            capture.push(c.to_string());
        }
        writeln!(
            controls,
            "const float {c}=static_cast<float>(analog.controls[{i}]);"
        )
        .expect("write to String");
    }
    let rate = if mono {
        "GetSampleRate()"
    } else {
        "getSampleRate()"
    };
    let right = if mono { "0." } else { "double(inputSampleR)" };
    let assign = if mono { "" } else { "inputSampleR=right;" };
    let out = if mono {
        ""
    } else {
        "inputSampleR=bound(right); double drySampleR;"
    };
    let marker = "inputSampleL *= driveIn;";
    let state = if mono {
        format!(
            r"static const auto *first=this;
            static ParallelCorrection<6> lhs({rate}),rhs({rate});
            auto& analog=first==this?lhs:rhs;"
        )
    } else {
        format!("static ParallelCorrection<6> analog({rate});")
    };
    let opening = format!(
        r"{state}
        analog.origin=analog.half;
        double left=double(inputSampleL),right={right};
        if (analog.capture(left,right,{{}},{{{}}})) {{
            inputSampleL=left; {assign}
            {controls}
            double overallscale=1.;
            {tuning}
            {marker}",
        capture.join(",")
    );
    replace(name, source, marker, 1, &opening)?;
    let marker = "//run Sinew to stop excess slews, but run a dry/wet to allow a range of brights";
    let close = format!(
        r"{marker}
            analog.wet.push_back({{double(inputSampleL),{right}}});
        }}
        double dl,dr;
        analog.output(left,right,dl,dr,1);
        auto bound=[&](double v){{return analog.half ? std::clamp(v,-0.9549925859,0.9549925859) : v;}};
        inputSampleL=bound(left); double drySampleL;
        {out}"
    );
    replace(name, source, marker, 1, &close)
}
