//! Preserve the source's backwards writes and its send-before-read
//! ordering. Select the three neighboring taps from both lengths.
use super::{cuts::discharge, replace};
use std::io;

const NAME: &str = "NonlinearSpace";

pub(super) fn apply(source: &mut String) -> io::Result<()> {
    replace(NAME, source, "flip = !flip;", 1, "")?;
    replace(
        NAME,
        source,
        "drySampleL *= dryness;",
        1,
        "flip = !flip; monitor.push(inputSampleL,inputSampleR); }
        monitor.smooth(inputSampleL,inputSampleR);
        drySampleL *= dryness;",
    )?;
    replace(
        NAME,
        source,
        "drySampleR = inputSampleR;",
        1,
        r"
        drySampleR = inputSampleR;
        if (fabs(*in1)<1.18e-23) inputSampleL = 0.;
        if (fabs(*in2)<1.18e-23) inputSampleR = 0.;
        static WetClock monitor;
        static ControlRamp roomMix;
        double w=roomMix.follow(wetness,int(getSampleRate()*0.002)),wetness=w,dryness=1.-w;
        if (monitor.tick(inputSampleL,inputSampleR,getSampleRate())) {
        static ControlRamp lows, highs;
        double bass=lows.follow(iirAmount,88),treble=highs.follow(iirAmountC,88);
        double iirAmount=bass,iirAmountC=treble;",
    )?;
    replace(
        NAME,
        source,
        "dpreR[onepre] = inputSampleR;",
        1,
        "dpreR[onepre] = inputSampleR;
         static ReverseHeads preL,preR;
         preL.follow(delaypre,44100.); preR.follow(delaypre,44100.);
         double predL=preL.tap(),predR=preR.tap();
         preL.write(dpreL[onepre]); preR.write(dpreR[onepre]);",
    )?;
    replace(
        NAME,
        source,
        "inputSampleL = (dpreL[onepre]);",
        1,
        "dpreL[onepre]=predL; dpreR[onepre]=predR;
         inputSampleL = (dpreL[onepre]);",
    )?;
    for (line, signal) in [("Mid", "mid"), ("Side", "side")] {
        let read = format!("{signal} -= d{line}[allpasstemp]*constallpass;");
        let write = format!("d{line}[one{line}] = {signal};");
        replace(
            NAME,
            source,
            &read,
            1,
            &format!(
                "static ReverseHeads head{line};
             head{line}.follow(delay{line},44100.);
             d{line}[allpasstemp]=head{line}.tap(); {read}"
            ),
        )?;
        replace(
            NAME,
            source,
            &write,
            1,
            &format!("{write} head{line}.write({signal});"),
        )?;
    }
    for c in 'A'..='Z' {
        let marker =
            format!("tre{c}--; if (tre{c} < 0 || tre{c} > delay{c}) {{tre{c} = delay{c};}}");
        replace(
            NAME,
            source,
            &marker,
            1,
            &format!(
                "static ReverseHeads head{c};
            head{c}.follow(delay{c},44100.);
            double send{c}=std::min(8.,std::max(-8.,d{c}[tre{c}]));
            {marker}
            two{c}=tre{c} ? tre{c}-1 : delay{c};
            one{c}=two{c} ? two{c}-1 : delay{c};
            d{c}[one{c}]=head{c}.tap(2);
            d{c}[two{c}]=head{c}.tap(1);
            d{c}[tre{c}]=head{c}.tap();
            head{c}.write(send{c});"
            ),
        )?;
    }
    tone(source)
}

fn tone(source: &mut String) -> io::Result<()> {
    for (prefix, ch) in [("lowpassSample", 'L'), ("rowpassSample", 'R')] {
        let bass = format!("verbout{ch} = verbout{ch} - iirSample{ch};");
        replace(
            NAME,
            source,
            &bass,
            1,
            &format!("if(fabs(iirSample{ch})<1.18e-23)iirSample{ch}=0.; {bass}"),
        )?;
        // Release each alternating bank on its own tick. The final
        // blend reads the updated G directly, without another release.
        for tap in [
            "AA", "BA", "CA", "DA", "E", "AB", "BB", "CB", "DB", "F", "G",
        ] {
            let state = format!("{prefix}{tap}");
            let marker = format!("{state} = ({state} *");
            discharge(
                NAME,
                source,
                &marker,
                "iirAmountC",
                std::iter::once(state.clone()),
            )?;
            let output = if tap == "G" {
                format!("inputSample{ch} = ({state} *")
            } else {
                format!("inputSample{ch} = {state};")
            };
            replace(
                NAME,
                source,
                &output,
                1,
                &format!("if(fabs({state})<1.18e-23){state}=0.; {output}"),
            )?;
        }
    }
    Ok(())
}
