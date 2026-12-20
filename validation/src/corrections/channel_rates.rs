//! Physical tuning for channel strips and multiband predictors.
use super::replace;
use std::{fmt::Write as _, io};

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
    if matches!(name, "Stonefire" | "StoneFireComp") {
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
    // Interpolate the C++ predictor's existing registers at their original ages.
    let history = r"
        struct PredictorHistory {
            std::vector<std::array<double,3>> states;
            double read(double scale,int periods,int column) const {
                const double t=scale*periods-1.;
                const int start=std::max(0,int(t)-3);
                const double omega=M_PI*(5120./44100.)/scale;
                double result=0.;
                for(int i=0;i<7 && i+start<int(states.size());++i) {
                    double weight=1.;
                    for(int j=0;j<7;++j) if(i!=j)
                        weight*=sin((t-start-j)*omega)/sin((i-j)*omega);
                    result+=states[states.size()-1-start-i][column]*weight;
                }
                return result;
            }
        };
        static PredictorHistory historyL, historyR;
    ";
    for ch in ['L', 'R'] {
        let marker = format!("air[pvS{ch}4] =");
        let mut update = if ch == 'L' {
            history.to_owned()
        } else {
            String::new()
        };
        for i in 1..=4 {
            writeln!(
                update,
                "air[pvA{ch}{i}]=history{ch}.read(overallscale,{i},0);"
            )
            .expect("write to String");
        }
        write!(
            update,
            "air[gainA{ch}]=std::clamp(history{ch}.read(overallscale,1,1),0.,0.3);
            air[gndavg{ch}]=history{ch}.read(overallscale,1,2);\n{marker}"
        )
        .expect("write to String");
        replace(name, source, &marker, 1, &update)?;
        let ground = if name == "Stonefire" {
            format!("mid{ch}")
        } else {
            "gnd".to_owned()
        };
        let store = format!("air[gndavg{ch}] = {ground};");
        replace(
            name,
            source,
            &store,
            1,
            &format!(
                "{store} history{ch}.states.push_back({{air[pvA{ch}1],air[gainA{ch}],air[gndavg{ch}]}});"
            ),
        )?;
    }
    Ok(())
}

fn split(name: &str, source: &mut String) -> io::Result<()> {
    let finish = if name == "Stonefire" {
        replace(
            name,
            source,
            "interpolate ? (double)sampleFrames/inFramesToProcess : 0.0",
            1,
            "0.0",
        )?;
        r"
            split.wet.push_back({bassL,bassR});
        }
        double bassL,bassR;
        split.output(bassL,bassR,midL,midR);
        static std::vector<std::array<double,2>> original;
        original.push_back({drySampleL,drySampleR});
        const int n=int(original.size())-1-2*split.half;
        trebleL=(n<0 ? 0. : original[n][0])-midL;
        trebleR=(n<0 ? 0. : original[n][1])-midR;
        midL-=bassL;midR-=bassR;
        "
    } else {
        replace(name, source, "*overallscale);", 4, ");")?;
        replace(
            name,
            source,
            "double kalman = 1.0-(pow(I,2)/overallscale);",
            1,
            r"
        if(overallscale!=1.)for(double* w:{&compFAttack,&compFRelease,&compSAttack,&compSRelease}) *w=-expm1(log1p(-*w)/overallscale);
        double kalman=1.-pow(I,2);
        ",
        )?;
        r"
            split.wet.push_back({stoneL,stoneR});
        }
        double fireL,fireR,stoneL,stoneR;
        split.output(stoneL,stoneR,fireL,fireR);
        fireL-=stoneL;fireR-=stoneR;
        "
    };
    replace(
        name,
        source,
        "//begin KalmanL",
        1,
        r"
        static ParallelCorrection<1> split(getSampleRate());
        split.origin=split.half;
        if(split.capture(inputSampleL,inputSampleR,{inputSampleL,inputSampleR},{kalman})){
            const double kalman=split.controls[0];
    ",
    )?;
    replace(name, source, "//end KalmanR", 1, finish)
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
