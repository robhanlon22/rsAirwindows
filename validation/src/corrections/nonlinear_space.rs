//! Independent NonlinearSpace reference. Track every physical slot in
//! the original backwards rings. The plug-in packs 64 flags per word.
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
        // The longest predelay is 3659 frames plus a write slot.
        // Once the size has held for a full span, use that span for
        // all subsequent writes until the next room change.
        constexpr size_t span = 3660;
        static size_t stamps[29][span] = {};
        static size_t position = 0, stop = 0;
        static int previousRoom = -1;
        if (delaypre != previousRoom) {
            stop = (position / span + (previousRoom < 0 ? 1 : 2)) * span;
            previousRoom = delaypre;
        }
        const size_t now = std::min(position,stop-1) / span;
        if (position < stop) ++position;
        auto store = [&](int line,int slot,double &x) {
            stamps[line][slot] = now;
            if (fabs(x)<1.18e-23) x = 0.;
        };
        auto expire = [&](int line,int slot,double &x) {
            if (stamps[line][slot]+1 < now) x = 0.;
        };",
    )?;
    replace(
        NAME,
        source,
        "dpreR[onepre] = inputSampleR;",
        1,
        "dpreR[onepre] = inputSampleR;
        store(26,onepre,dpreL[onepre]);
        store(26,onepre,dpreR[onepre]);",
    )?;
    replace(
        NAME,
        source,
        "inputSampleL = (dpreL[onepre]);",
        1,
        "expire(26,onepre,dpreL[onepre]);
         expire(26,onepre,dpreR[onepre]);
         inputSampleL = (dpreL[onepre]);",
    )?;
    for (index, line, signal) in [(27, "Mid", "mid"), (28, "Side", "side")] {
        let read = format!("{signal} -= d{line}[allpasstemp]*constallpass;");
        let write = format!("d{line}[one{line}] = {signal};");
        replace(
            NAME,
            source,
            &read,
            1,
            &format!("expire({index},allpasstemp,d{line}[allpasstemp]); {read}"),
        )?;
        replace(
            NAME,
            source,
            &write,
            1,
            &format!("{write} store({index},one{line},d{line}[one{line}]);"),
        )?;
    }
    combs(source)?;
    tone(source)
}

fn combs(source: &mut String) -> io::Result<()> {
    for (index, c) in ('A'..='Z').enumerate() {
        let marker =
            format!("tre{c}--; if (tre{c} < 0 || tre{c} > delay{c}) {{tre{c} = delay{c};}}");
        // Keep the last three values for the current send. Rebuild
        // the read positions relative to the write head only afterwards.
        replace(
            NAME,
            source,
            &marker,
            1,
            &format!(
                "
            d{c}[tre{c}] = std::min(8.,std::max(-8.,d{c}[tre{c}]));
            store({index},tre{c},d{c}[tre{c}]);
            {marker}
            two{c} = tre{c} ? tre{c}-1 : delay{c};
            one{c} = two{c} ? two{c}-1 : delay{c};
            for (int tap : {{one{c},two{c},tre{c}}}) expire({index},tap,d{c}[tap]);"
            ),
        )?;
    }
    Ok(())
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
