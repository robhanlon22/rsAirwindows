//! Physical tuning for channel strips and multiband predictors.
use super::replace;
use std::io;

pub(super) fn applies(name: &str) -> bool {
    matches!(
        name,
        "Air3"
            | "Air4"
            | "Stonefire"
            | "StoneFireComp"
            | "AtmosphereChannel"
            | "AtmosphereBuss"
            | "X2Buss"
            | "Channel4"
            | "Channel5"
            | "Channel6"
            | "Channel7"
            | "Channel8"
            | "Channel9"
            | "ChannelX"
            | "SideDull"
            | "Sidepass"
            | "StereoFX"
            | "DubPlate"
            | "GuitarConditioner"
    )
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    if matches!(name, "Air3" | "Air4" | "Stonefire") {
        air(name, source)?;
    }
    if name == "Stonefire" {
        replace(
            name,
            source,
            "interpolate ? (double)sampleFrames/inFramesToProcess : 0.0",
            1,
            "0.0",
        )?;
    }
    if name == "StoneFireComp" {
        split(name, source)?;
    }
    if matches!(name, "AtmosphereChannel" | "AtmosphereBuss") {
        super::dynamics_rates::chase(name, source, 44100)?;
    }
    if matches!(name, "SideDull" | "Sidepass" | "StereoFX" | "DubPlate") {
        side(name, source)?;
    }
    if name == "GuitarConditioner" {
        guitar(name, source)?;
    }
    if matches!(name, "Channel8" | "Channel9" | "ChannelX") {
        settle_slew(name, source)?;
    }
    if name == "ChannelX" {
        for ch in ['L', 'R'] {
            for bank in ['A', 'B'] {
                let mark = format!("if (fabs(rbSample{ch}{bank})>1.18e-37) {{");
                let lane = bank.to_ascii_lowercase();
                replace(name,source,&mark,1,&format!(
                  "if (fabs(rbSample{ch}{bank})<=1.18e-37) {{
                    double change=0.;
                    for(auto prior : {{bip_pr{lane}{ch}A,bip_pr{lane}{ch}B,bip_pr{lane}{ch}C,bip_pr{lane}{ch}D}}) {{
                        double diff=bip[prior]-change; bip[prior]=change;change=diff;
                    }}
                  }} else {{"))?;
            }
        }
    }
    if name == "X2Buss" {
        replace(
            name,
            source,
            "interpolate ? (double)sampleFrames/inFramesToProcess : 0.0",
            1,
            "0.0",
        )?;
    }
    Ok(())
}

fn air(name: &str, source: &mut String) -> io::Result<()> {
    replace(name, source, "3.0+sqrt(overallscale)", 1, "4.0")?;
    replace(name, source, "0.3*sqrt(overallscale)", 4, "0.3")?;
    replace(name, source, "0.017*overallscale", 2, "0.017")?;
    Ok(())
}

fn split(name: &str, source: &mut String) -> io::Result<()> {
    replace(name, source, "*overallscale);", 4, ");")?;
    replace(
        name,
        source,
        "double kalman = 1.0-(pow(I,2)/overallscale);",
        1,
        "double kalman=1.-pow(I,2);",
    )?;
    replace(
        name,
        source,
        "//begin KalmanL",
        1,
        r"
        static ParallelCorrection<12> split(getSampleRate());
        static std::vector<std::array<double,2>> gains;
        split.origin=split.half;
        if(split.capture(inputSampleL,inputSampleR,{inputSampleL,inputSampleR},
             {compFThresh,compFAttack,compFRelease,fireGain,firePad,
              compSThresh,compSAttack,compSRelease,stoneGain,stonePad,kalman,compRatio})) {
            const auto [compFThresh,compFAttack,compFRelease,fireGain,firePad,
                        compSThresh,compSAttack,compSRelease,stoneGain,stonePad,kalman,compRatio] = split.controls;
        ",
    )?;
    replace(
        name,
        source,
        "//end KalmanR",
        1,
        "const double bassL=stoneL, bassR=stoneR;",
    )?;
    for ch in ['L', 'R'] {
        // A closed predictor must release its estimate instead of
        // feeding its old slope and gain back into an unexcited loop.
        let start = format!("inputSample{ch} *= (1.0-kalman);");
        replace(
            name,
            source,
            &start,
            1,
            &format!(
                "{start}
            if (1.-kalman < 1./50000.) {{
                const double depth=1.-(1.-kalman)/(1./50000.);
                double &out=kal[kalOut{ch}];
                out=fabs(out)<1.e-30 ? 0. : out*(1.-depth*depth/128.);
            }}
            if (kalman==1.) {{
                for (auto i : {{prevSamp{ch}1,prevSamp{ch}2,prevSamp{ch}3,
                                prevSlew{ch}1,prevSlew{ch}2,prevSlew{ch}3,
                                accSlew{ch}1,accSlew{ch}2,accSlew{ch}3,kalGain{ch}}}) kal[i]=0.;
            }} else {{"
            ),
        )?;
        let end = format!("double stone{ch} = kal[kalOut{ch}]*0.777;");
        replace(name, source, &end, 1, &format!("}} {end}"))?;
        let expression = format!("(((1.0-compRatio)*firePad)+(fireComp{ch}*compRatio*fireGain))");
        replace(
            name,
            source,
            &format!("fire{ch} *= {expression};"),
            1,
            &format!("const double gain{ch}={expression}; fire{ch} *= gain{ch};"),
        )?;
    }
    let marker = "inputSampleR = stoneR+fireR;";
    // Derive the envelope position independently from absolute frame
    // counts, with full histories in the reference process.
    replace(
        name,
        source,
        marker,
        1,
        &format!(
            "{marker}{}",
            r"
            gains.push_back({gainL,gainR});
            split.wet.push_back({stoneL-bassL*gainL,stoneR-bassR*gainR});
        }
        if(split.half) {
            double dl,dr;
            split.output(inputSampleL,inputSampleR,dl,dr);
            int frame=int(split.dry.size())-1-2*split.half;
            if(frame>=0) {
                double t=frame*44100./getSampleRate();
                int j=int(t);
                double f=t-j;
                inputSampleL+=dl*(gains[j][0]*(1.-f)+gains[j+1][0]*f);
                inputSampleR+=dr*(gains[j][1]*(1.-f)+gains[j+1][1]*f);
            }
        }
    "
        ),
    )
}

fn side(name: &str, source: &mut String) -> io::Result<()> {
    if name == "DubPlate" {
        replace(name, source, "0.1 / overallscale;", 1, "0.1;")?;
        replace(
            name,
            source,
            "double correction;",
            1,
            "double correction; static TimedHistory sideBass;",
        )?;
        for bank in ['A', 'B'] {
            let marker = format!("iir{bank} = (iir{bank} * (1.0 - iirSide)) + (temp * iirSide);");
            replace(
                name,
                source,
                &marker,
                1,
                &format!(
                    "iir{bank}=sideBass.read(2.*overallscale-1.);
                {marker} sideBass.data.push_back(iir{bank});"
                ),
            )?;
        }
        for (reg, input, amount) in [('C', "temp", "iirSide"), ('D', "mid", "iirMid")] {
            let marker = format!("iir{reg} = (iir{reg} * ");
            replace(
                name,
                source,
                &marker,
                1,
                &format!(
                    "PoleDelay pole{reg}(iir{reg},{input},{amount},getSampleRate()); {marker}"
                ),
            )?;
        }
        return Ok(());
    }
    let (control, amount) = if name == "StereoFX" {
        ("B", "offset*iirAmount")
    } else {
        ("A", "iirAmount")
    };
    replace(
        name,
        source,
        &format!("pow({control},3)/overallscale;"),
        1,
        &format!("pow({control},3);"),
    )?;
    for lane in ['A', 'B'] {
        let marker = format!("iirSample{lane} = (iirSample{lane} *");
        replace(
            name,
            source,
            &marker,
            1,
            &format!(
                "PoleDelay sideDelay(iirSample{lane},side,{amount},getSampleRate()); {marker}"
            ),
        )?;
    }
    Ok(())
}

fn guitar(name: &str, source: &mut String) -> io::Result<()> {
    let marker = "iirBass += iirBass;";
    replace(
        name,
        source,
        marker,
        1,
        &format!("{marker} static TimedHistory TL,TR,BL,BR;"),
    )?;
    for (band, amount) in [('T', "0.287496"), ('B', "0.085184")] {
        replace(
            name,
            source,
            &format!("{amount}/overallscale;"),
            1,
            &format!("{amount};"),
        )?;
        for channel in ['L', 'R'] {
            for branch in ['A', 'B'] {
                let memory = format!("{band}{channel}");
                let var = format!("iirSample{band}{branch}{channel}");
                let key = format!("{var} = ({var} *");
                let i = super::unique_offset(name, source, &key)?;
                let end = i
                    + source[i..]
                        .find(';')
                        .ok_or_else(|| super::source_changed(name, &key))?
                    + 1;
                source.replace_range(
                    i..end,
                    &format!(
                        "{var}={memory}.read(2.*overallscale-1.);
                    {} {memory}.data.push_back({var});",
                        &source[i..end]
                    ),
                );
            }
        }
    }
    Ok(())
}

// The slew peak belongs to each independently fading menu voice.
fn settle_slew(name: &str, source: &mut String) -> io::Result<()> {
    for ch in ['L', 'R'] {
        let sample = |tap| {
            if name == "ChannelX" {
                format!("lastSample{ch}{tap}")
            } else {
                format!("lastSample{tap}{ch}")
            }
        };
        let raw = sample('A');
        let prior = sample('B');
        let threshold = if name == "ChannelX" {
            "threshold"
        } else {
            "localthreshold"
        };
        let marker = format!("{raw} = ({raw}*0.381966011250105)");
        replace(
            name,
            source,
            &marker,
            1,
            &format!(
                r"{{
            double& peak=slewPeak{ch};
            peak=std::max(fabs({raw}), peak*0.875 < 1.18e-23 ? 0. : peak*0.875);
            const double bound={threshold};
            if(inputSample{ch}!={raw} && peak<bound*0.125) {{
                const double t=peak*8./bound;
                const double direct={prior}+std::clamp({raw}-{prior},-bound,bound);
                inputSample{ch}=direct+(inputSample{ch}-direct)*(t*t*(3.-2.*t));
            }}
        }}
        {marker}"
            ),
        )?;
    }
    Ok(())
}
