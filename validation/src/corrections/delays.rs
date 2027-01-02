//! The comparison hosts keep the C++ delay arrays, write directions and
//! interpolation arithmetic. Each host renders one case in its own process.
use super::{cuts::discharge, replace};
use std::{fmt::Write, io};

pub(super) type Correction = fn(&mut String) -> io::Result<()>;

pub(super) fn for_processor(name: &str) -> Option<Correction> {
    match name {
        "PrimeFIR" => Some(|source| fir(source, "PrimeFIR")),
        "Silken" => Some(silken_fir),
        "kCathedral5" => Some(|source| early_positions(source, "kCathedral5")),
        "kStation" => Some(|source| early_positions(source, "kStation")),
        "kAlienSpaceship" => Some(|source| early_positions(source, "kAlienSpaceship")),
        "kGuitarHall2" => Some(|source| {
            early_positions(source, "kGuitarHall2")?;
            pear_bypass(source, "kGuitarHall2")
        }),
        "kWoodRoom" => Some(|source| early_positions(source, "kWoodRoom")),
        "CreamCoat" => Some(|source| predelay(source, "CreamCoat")),
        "kBeyond" => Some(|source| predelay(source, "kBeyond")),
        "kCathedral4" => Some(|source| {
            predelay(source, "kCathedral4")?;
            pear_bypass(source, "kCathedral4")
        }),
        "kCosmos" => Some(|source| predelay(source, "kCosmos")),
        "kCathedral3" => Some(|source| hall_delays(source, "kCathedral3")),
        "kGuitarHall" => Some(|source| hall_delays(source, "kGuitarHall")),
        "kPlateA" => Some(|source| predelay(source, "kPlateA")),
        "kPlateB" => Some(|source| predelay(source, "kPlateB")),
        "kPlateC" => Some(|source| predelay(source, "kPlateC")),
        "kPlateD" => Some(|source| predelay(source, "kPlateD")),
        "kPlate140" => Some(|source| plate_delays(source, "kPlate140")),
        "kPlate240" => Some(|source| plate_delays(source, "kPlate240")),
        "BrightAmbience" => Some(bright_ambience),
        "BrightAmbience2" => Some(bright_ambience2),
        "Verbity" => Some(|source| tone_filters(source, "Verbity")),
        "Galactic" => Some(|source| galactic_taps(source, "Galactic")),
        "Galactic3" => Some(|source| galactic_taps(source, "Galactic3")),
        "GalacticVibe" => Some(|source| fractional_taps(source, "GalacticVibe", "M")),
        "Infinity" => Some(|source| infinity(source, "Infinity", "AE")),
        "Infinity2" => Some(|source| infinity(source, "Infinity2", "ABCDEFGH")),
        "MatrixVerb" => Some(|source| modulated_room(source, "MatrixVerb")),
        "Reverb" => Some(|source| modulated_room(source, "Reverb")),
        "Chamber" => Some(|source| {
            discharge(
                "Chamber",
                source,
                "iirCL = (iirCL*",
                "highpass",
                ["iirCL", "iirCR"].into_iter().map(String::from),
            )?;
            tone_filters(source, "Chamber")
        }),
        "FastDistance" => Some(|source| distance_steps(source, "FastDistance")),
        "FastDistance2" => Some(|source| distance(source, "FastDistance2", ['l', 'r'])),
        "Ultralight" => Some(ultralight),
        "Ultralight2" => Some(|source| {
            distance_steps(source, "Ultralight2")?;
            predelay_monitor(source, "Ultralight2", &["L", "R"])
        }),
        "Ultralight3" => Some(|source| {
            distance(source, "Ultralight3", ['L', 'R'])?;
            distance_steps(source, "Ultralight3")?;
            predelay_monitor(source, "Ultralight3", &[""])
        }),
        "ChorusEnsemble" => Some(chorus_ensemble),
        "DeCrackle" => Some(decrackle),
        "Disintegrate" => Some(disintegrate),
        "Golem" => Some(golem),
        "StereoEnsemble" => Some(stereo_ensemble),
        "TakeCare" => Some(take_care),
        "Wider" => Some(wider),
        _ => None,
    }
}

// Each side writes its own array, sometimes in a different stage.
// Keep the original writes and matrix. Read the previous and next
// positions out of a continuous history on each of its eighteen lines.
pub(super) fn early_positions(source: &mut String, name: &str) -> io::Result<()> {
    let rate = if matches!(name, "kRockstar" | "kRockstar2") {
        "48000./bezFraction"
    } else {
        "22050."
    };
    for tap in 'A'..='I' {
        for ch in ['L', 'R'] {
            let line = format!("3{tap}{ch}");
            replace(
                name,
                source,
                &format!("c{line}++;"),
                1,
                &format!(
                    "static PositionHead head{line};
                 double delayed{line}=head{line}.read(a{line},c{line},ld3{tap},{rate});"
                ),
            )?;
            // The original cursor guard belongs to the shorter lap.
            let guard = if matches!(
                name,
                "kWoodRoom" | "kRockstar" | "kRockstar2" | "kCyberCity"
            ) {
                String::new()
            } else {
                format!("c{line} < 0 || ")
            };
            replace(
                name,
                source,
                &format!("if ({guard}c{line} > ld3{tap}) c{line} = 0;"),
                1,
                "",
            )?;
            replace(
                name,
                source,
                &format!("a{line}[c{line}-((c{line} > ld3{tap})?c{line}+1:0)]"),
                1,
                &format!("delayed{line}"),
            )?;
        }
    }
    Ok(())
}

fn predelay(source: &mut String, name: &str) -> io::Result<()> {
    if matches!(name, "kPlateA" | "kPlateB" | "kPlateC" | "kPlateD") {
        return replace(
            name,
            source,
            "countZ++; if (countZ < 0 || countZ > adjPredelay) countZ = 0;",
            1,
            "static RoomTape predelayTape; predelayTape.tick(countZ,adjPredelay,aZL,aZR,false);",
        );
    }
    replace(
        name,
        source,
        "bez[bez_cycle] += derez;",
        1,
        "static size_t roomFrame = 0; ++roomFrame;
         bez[bez_cycle] += derez;",
    )?;
    record_delay(source, name, "Z", "adjPredelay", "predelay")
}

// The original Pear bank stores sample and slope for left and right,
// then repeats that group of four for every stage.
fn pear_bypass(source: &mut String, name: &str) -> io::Result<()> {
    replace(
        name,
        source,
        "if (freq < 1.0) {",
        1,
        r"
        static int skipped = 0;
        static double level[2] = {};
        for (int ch = 0; ch < 2; ++ch) {
            const double input = ch == 0 ? inputSampleL : inputSampleR;
            if (freq < 1.0) {
                level[ch] = fabs(input);
                if (skipped < 2048) continue;
                for (int i = ch*2; i < pear_total; i += 4) {
                    pear[i] = input;
                    pear[i+1] = 0.0;
                }
            } else {
                level[ch] = std::max(level[ch] * (511.0/512.0), std::min(fabs(input),1.0));
                if (level[ch] < 1.18e-23) level[ch] = 0.0;
                if (level[ch] >= 1.0/32768.0) continue;
                const double depth = 1.0 - level[ch]*32768.0;
                for (int i = ch*2; i < pear_total; i += 4) {
                    for (int j : {i, i+1}) {
                        pear[j] *= 1.0 - depth * depth / 128.0;
                        if (fabs(pear[j]) < 1.18e-23) pear[j] = 0.0;
                    }
                }
            }
        }
        skipped = freq < 1.0 ? 0 : std::min(2048, skipped+1);
        if (freq < 1.0) {",
    )
}

fn plate_delays(source: &mut String, name: &str) -> io::Result<()> {
    hall_delays(source, name)?;
    for lane in ["AL", "BL", "CL", "DL", "EL", "ER", "JR", "OR", "TR", "YR"] {
        let bias = format!("sb{lane}");
        let tick = format!("{bias} = sin({bias}*0.015625)*sbRebound;");
        replace(
            name,
            source,
            &tick,
            1,
            &format!("{tick} if(fabs({bias})<1.18e-23) {bias}=0.;"),
        )?;
    }
    Ok(())
}

fn hall_delays(source: &mut String, name: &str) -> io::Result<()> {
    predelay(source, name)?;
    record_delay(source, name, "VLF", "adjSubDelay", "vlfpredelay")
}

fn record_delay(
    source: &mut String,
    name: &str,
    line: &str,
    length: &str,
    maximum: &str,
) -> io::Result<()> {
    let marker = format!("count{line}++;");
    let record = format!(
        "static CompensatedHistory history{line}({maximum} + 1);
            history{line}.record(roomFrame, count{line}, {length}, a{line}L, a{line}R);
            {marker}"
    );
    replace(name, source, &marker, 1, &record)
}

fn infinity(source: &mut String, name: &str, lines: &str) -> io::Result<()> {
    room_heads(source, name, 'I'..='L')?;
    for n in 'A'..='H' {
        let fraction = if lines.contains(n) { "damping" } else { "0." };
        let advance =
            format!("count{n}++; if (count{n} < 0 || count{n} > delay{n}) {{count{n} = 0;}}");
        replace(
            name,
            source,
            &advance,
            1,
            &format!(
                "static InfinityHead head{n};
        auto tap{n}=head{n}.tick(count{n},delay{n},{fraction},a{n}L,a{n}R,getSampleRate());"
            ),
        )?;
        for (ch, side) in ['L', 'R'].into_iter().enumerate() {
            let x = format!("{n}{side}");
            let tap = format!("a{x}[count{n}-((count{n} > delay{n})?delay{n}+1:0)]");
            let primary = if lines.contains(n) {
                let preview = format!(
                    "infinite{x} += (a{x}[count{n}+1-((count{n}+1 > delay{n})?delay{n}+1:0)] * ((damping-floor(damping))) );"
                );
                replace(name, source, &preview, 1, "")?;
                format!("({tap} * (1-(damping-floor(damping))) )")
            } else {
                tap
            };
            replace(name, source, &primary, 1, &format!("tap{n}[{ch}]"))?;
        }
    }
    replace(
        name,
        source,
        "feedbackAL = (infiniteAL",
        1,
        r"for (double* gain : {&dialBackAL, &dialBackEL, &dialBackDryL,
                               &dialBackAR, &dialBackER, &dialBackDryR})
            *gain = std::max(0., *gain);
        feedbackAL = (infiniteAL",
    )?;
    Ok(())
}

fn modulated_room(source: &mut String, name: &str) -> io::Result<()> {
    fractional_taps(source, name, "ABCDEFGH")?;
    room_heads(source, name, 'A'..='M')
}

fn room_heads(
    source: &mut String,
    name: &str,
    lines: impl Iterator<Item = char>,
) -> io::Result<()> {
    // Advance the physical recording independently of the selected
    // delay. Both modulation neighbors read the same two room sizes.
    let rate = if matches!(name, "Infinity" | "Infinity2") {
        "getSampleRate()"
    } else {
        "44100."
    };
    for n in lines {
        let control = format!("static RoomHeads head{n}; head{n}.follow(delay{n},{rate});");
        let advance =
            format!("count{n}++; if (count{n} < 0 || count{n} > delay{n}) {{count{n} = 0;}}");
        let next = format!("count{n}=(count{n}+1)%(sizeof(a{n}L)/sizeof(a{n}L[0]));");
        if ('I'..='L').contains(&n) {
            let first = format!("allpass{n}L -=");
            replace(name, source, &first, 1, &format!("{control} {first}"))?;
            replace(name, source, &advance, 1, &next)?;
        } else {
            replace(name, source, &advance, 1, &format!("{control} {next}"))?;
        }
        for side in ['L', 'R'] {
            let line = format!("a{n}{side}");
            if n <= 'H' {
                for (shift, count) in [("", 2), ("+1", 1)] {
                    let tap = format!("working{n}{side}{shift}");
                    let wrapped = format!("{line}[{tap}-(({tap} > delay{n})?delay{n}+1:0)]");
                    replace(
                        name,
                        source,
                        &wrapped,
                        count,
                        &format!("head{n}.read({line},{tap})"),
                    )?;
                }
            } else {
                if n != 'M' {
                    replace(
                        name,
                        source,
                        &format!("{line}[allpasstemp]"),
                        1,
                        &format!("head{n}.read({line},count{n}+1)"),
                    )?;
                }
                let tap = format!("{line}[count{n}]");
                let old = if n == 'M' {
                    format!("= {tap};")
                } else {
                    format!("= ({tap});")
                };
                replace(
                    name,
                    source,
                    &old,
                    1,
                    &format!("= head{n}.read({line},count{n});"),
                )?;
            }
        }
    }
    Ok(())
}

fn galactic_taps(source: &mut String, name: &str) -> io::Result<()> {
    tone_filters(source, name)?;
    fractional_taps(source, name, "M")
}

// Keep the C++ blend. Use the same floor for its first tap as for its weight.
fn fractional_taps(source: &mut String, name: &str, lines: &str) -> io::Result<()> {
    for line in lines.chars() {
        for side in ['L', 'R'] {
            let offset = format!("offset{line}{side}");
            replace(
                name,
                source,
                &format!("count{line} + {offset};"),
                1,
                &format!("count{line} + static_cast<int>(floor({offset}));"),
            )?;
        }
    }
    Ok(())
}

// Keep Silken's native tap offsets and the setting-dependent dry center.
// Smooth the complete wet and dry responses at the same time.
fn silken_fir(source: &mut String) -> io::Result<()> {
    let name = "Silken";
    let start = super::unique_offset(name, source, "while (--sampleFrames >= 0)")?;
    let tune = "
        static FirFade fade, dryFade;
        static int oldWindow=-1, oldMiddle=-1;
        static double oldFreq=-1.;
        std::array<double,8192> next={}, dryNext={};
        int upper=0;
        double gain=sqrt(freq*0.6180339887498949);
        for(int i=1;i<window;++i) {
            next[unprime[i]]=fir[i]*gain;
            upper=std::max(upper,unprime[i]);
        }
        dryNext[unprime[middle]]=1.;
        bool changed=window!=oldWindow || middle!=oldMiddle || freq!=oldFreq;
        if(changed && oldWindow>=0) fade.remaining=dryFade.remaining=int(0.002*getSampleRate());
        fade.tune(next,upper,getSampleRate());
        dryFade.tune(dryNext,unprime[middle],getSampleRate());
        oldWindow=window; oldMiddle=middle; oldFreq=freq;
        ";
    let dry = super::unique_offset(name, source, "if (firp+unprime[middle] < 32768)")?;
    let after = super::unique_offset(name, source, "}//dry/wet must use a sample")? + 1;
    source.replace_range(
        dry..after,
        "double dryL,dryR; dryFade.convolve(firBufferL,firBufferR,firp,dryL,dryR);
         inputSampleL=dryL*(wet+1.)-inputSampleL*wet;
         inputSampleR=dryR*(wet+1.)-inputSampleR*wet;",
    );
    let begin = super::unique_offset(name, source, "firBufferL[firp] = inputSampleL;")?;
    let end = super::unique_offset(name, source, "firPosition--;")?;
    source.replace_range(
        begin..end,
        "firBufferL[firp]=*in1; firBufferR[firp]=*in2;
         fade.convolve(firBufferL,firBufferR,firp,inputSampleL,inputSampleR);",
    );
    source.insert_str(start, tune);
    Ok(())
}

// Keep PrimeFIR on its calibrated sparse/regular design grids.
fn fir(source: &mut String, name: &str) -> io::Result<()> {
    replace(
        name,
        source,
        "overallscale *= getSampleRate();",
        1,
        "overallscale *= 44100.;",
    )?;
    let start = super::unique_offset(name, source, "while (--sampleFrames >= 0)")?;
    let marker = "bool nonPrime = (C < 0.5);";
    let width = "std::max(2.,B*256.)";
    let scatter = "FirFade::add(next,upper,fir,nonPrime ? nullptr : prime,window,0,weight*sqrt(freq)*(nonPrime ? .25 : .5),getSampleRate());";
    let design = super::unique_offset(name, source, marker)? + marker.len();
    // Blend complete neighboring rows at their own sparse offsets.
    // Keep the pinned window and lobe arithmetic inside each invocation.
    let row = &source[design..start];
    let tune = format!(
        "
        static FirFade fade;
        std::array<double,8192> next={{}};
        int upper=0;
        auto addRow=[&](int window,int middle,double weight) {{
            {row}
            {scatter}
        }};
        auto addWindow=[&](int n,double weight) {{
            double m=floorDepth(n*positionMiddle);
            if(m>floor(m)) {{
                double end=ceil(m), angle=asin(2.*end/n);
                m=fmin(m,end-stageFraction(fmax(0.,angle-freq)*(32./M_PI)));
            }}
            int k=int(m);
            double t=m-k;
            addRow(n,k,weight*(1.-t));
            if(t>0.) addRow(n,k+1,weight*t);
        }};
        double width=floorDepth({width});
        int whole=int(width);
        double f=width-whole;
        addWindow(whole,1.-f);
        if(f>0.) addWindow(whole+1,f);
        fade.tune(next,upper,getSampleRate());
        "
    );
    let begin = super::unique_offset(name, source, "firBufferL[firp] = inputSampleL;")?;
    let end = super::unique_offset(name, source, "firPosition--;")?;
    let input = "firBufferL[firp] = inputSampleL; firBufferR[firp] = inputSampleR;";
    source.replace_range(
        begin..end,
        &format!("{input} fade.convolve(firBufferL,firBufferR,firp,inputSampleL,inputSampleR);"),
    );
    source.replace_range(design..start, &tune);
    Ok(())
}

// Integrate every incoming sample into the wet path. Reconstruct the wet
// pair before adding the same-frame dry signal and filtering the mix.
fn distance_steps(source: &mut String, name: &str) -> io::Result<()> {
    let before = super::unique_offset(name, source, "pointCycle += pointDerez;")?;
    let end = super::unique_offset(
        name,
        source,
        "//this is the linear interpolation between reverb points",
    )?;
    let mut update = String::new();
    if name != "FastDistance" {
        let open = source[before..end]
            .find('{')
            .ok_or_else(|| super::source_changed(name, "missing clock"))?
            + before
            + 1;
        let close = super::unique_offset(
            name,
            source,
            "//dry/wet is not part of the game engine reverb node",
        )?;
        let mut tank = source[open..close].to_owned();
        if name == "Ultralight2" {
            replace(
                name,
                &mut tank,
                "if (bypassVerb) {inputSampleL = oQL; inputSampleR = oQR;}",
                1,
                "inputSampleL = oQL*direct + inputSampleL*(1.f-direct);
                 inputSampleR = oQR*direct + inputSampleR*(1.f-direct);",
            )?;
        }
        if name == "Ultralight3" {
            replace(
                name,
                &mut tank,
                "if (bypassVerb) inputSampleL = inputSampleR = oQ;",
                1,
                "",
            )?;
            replace(
                name,
                &mut tank,
                "float inputSample = (inputSampleL + inputSampleR) * 0.5f;",
                1,
                "float inputSample = (float(inputSampleL)+float(inputSampleR))*0.5f;",
            )?;
            tank.push_str(
                "inputSampleL = oQ*direct + inputSampleL*(1.-direct);
                 inputSampleR = oQ*direct + inputSampleR*(1.-direct);",
            );
        }
        update = format!(
            "{limit}
            static RoomInput resample;
            if (resample.tick(inputSampleL,inputSampleR,getSampleRate())) {{
                {tank}
                pointAL=pointBL; pointBL=inputSampleL;
                pointAR=pointBR; pointBR=inputSampleR;
            }}
            double mixedL = resample.mix(*in1,pointAL,pointBL,wet);
            double mixedR = resample.mix(*in2,pointAR,pointBR,wet);
        ",
            limit = super::LIMIT_SEND
        );
    } else {
        update.push_str("double mixedL = *in1, mixedR = *in2;\n");
    }
    if name == "Ultralight3" {
        update.push_str("inputSampleL = mixedL; inputSampleR = mixedR;\n");
    } else {
        let nominal = if name == "FastDistance" { 44100 } else { 48000 };
        update.push_str("static DistancePoles polesL, polesR;\n");
        let filter = format!(
            "inputSampleL = postRoomDistance ? mixedL : polesL.filter(mixedL,distanceSteps,distance,{nominal}.,getSampleRate());
            inputSampleR = postRoomDistance ? mixedR : polesR.filter(mixedR,distanceSteps,distance,{nominal}.,getSampleRate());\n"
        );
        update.push_str(&filter);
    }
    source.replace_range(before..end, &update);
    if name == "Ultralight3" {
        for ch in ['L', 'R'] {
            let final_mix = format!("inputSample{ch} = fd{ch}C+fd{ch}D;");
            replace(
                name,
                source,
                &final_mix,
                1,
                &format!(
                    "{final_mix}
                inputSample{ch} = inputSample{ch}*fmin(1.,H*8.) + mixed{ch}*(1.-fmin(1.,H*8.));"
                ),
            )?;
        }
    }
    Ok(())
}

fn distance(source: &mut String, name: &str, lanes: [char; 2]) -> io::Result<()> {
    let marker = format!("fd{}E = distance*", lanes[0]);
    let states = lanes
        .into_iter()
        .flat_map(|ch| ('A'..='H').map(move |pole| format!("fd{ch}{pole}")));
    discharge(name, source, &marker, "distance", states)
}

fn room_return(channels: &[&str]) -> String {
    let mut code = String::from(
        r"
        auto roomReturn = [decay](float &a, float &b, float &c, float &d) {
            a *= decay; b *= decay; c *= decay; d *= decay;
            const double power = double(a)*a + double(b)*b + double(c)*c + double(d)*d;
            if (power > 1.) {
                const double inverse = 1./sqrt(power);
                const float gain = float((2.-inverse)*inverse);
                a *= gain; b *= gain; c *= gain; d *= gain;
            }
        };
    ",
    );
    for ch in channels {
        writeln!(code, "roomReturn(fA{ch},fB{ch},fC{ch},fD{ch});").expect("write to string");
    }
    code
}

fn ultralight(source: &mut String) -> io::Result<()> {
    let name = "Ultralight";
    let start = super::unique_offset(name, source, "lZ[cZ] = inputSampleL;")?;
    let end = super::unique_offset(name, source, "//end predelay")?;
    super::check_occurrences(name, &source[start..end], "cZ++;", 1)?;
    source.replace_range(
        start..end,
        "static RoomPredelay zL,zR;
        inputSampleL=zL.process(inputSampleL,preDlay);
        inputSampleR=zR.process(inputSampleR,preDlay);
        ",
    );
    distance_steps(source, name)?;
    let marker = "static RoomPredelay zL,zR;";
    replace(
        name,
        source,
        marker,
        1,
        &format!(
            "{marker}
        static ControlRamp tail,correction;
        const float gain=correction.follow(rtSixty==0.0625f ? 47.f/48.f : 1.f,96);
        const float decay=tail.follow(rtSixty,96);
        {}",
            room_return(&["L", "R"])
        ),
    )?;
    for (i, lane) in ('A'..='D').enumerate() {
        let condition = format!("furnish < {}", 4 - i);
        replace(
            name,
            source,
            &format!("if ({condition})"),
            1,
            &format!(
                "static BypassFade furnish{lane};
            const float coefficient{lane}=0.5f*float(furnish{lane}.follow({condition},48000.));
            if (coefficient{lane}>0.f)"
            ),
        )?;
        replace(
            name,
            source,
            &format!("d4{lane}+1:0)]*0.5)"),
            2,
            &format!("d4{lane}+1:0)]*double(coefficient{lane}))"),
        )?;
        for ch in ['L', 'R'] {
            replace(
                name,
                source,
                &format!("h{lane}{ch} *= 0.5;"),
                1,
                &format!("h{lane}{ch} *= coefficient{lane};"),
            )?;
            let tap = format!("f{lane}{ch}");
            let product = format!("({tap} * rtSixty)");
            replace(name, source, &product, 2, &tap)?;
        }
    }
    damping(name, source, &["L", "R"])
}

// Run each original fallthrough list in full so bypassed filters
// observe the live tank. Blend their contributions per lane.
fn damping(name: &str, source: &mut String, channels: &[&str]) -> io::Result<()> {
    let first = name == "Ultralight";
    let (low, high) = if first {
        ("reflect", "wallDns")
    } else {
        ("unReflect", "unSolid")
    };
    for control in [low, high] {
        replace(
            name,
            source,
            &format!("switch ({control})"),
            1,
            "switch (0)",
        )?;
    }
    for (i, lane) in ('A'..='D').enumerate() {
        let threshold = if first { i } else { 3 - i };
        for ch in channels {
            let x = format!("f{lane}{ch}");
            let (memory, amount, gain) = if first {
                ("0.5f", "0.0625f", "gain")
            } else {
                ("0.25f", "0.125f", "1.f")
            };
            let l = format!("{x} = ({x}+fl{lane}{ch})*0.5f; fl{lane}{ch} = {x};");
            let h = format!(
                "fh{lane}{ch} *= {memory}; {x} -= fh{lane}{ch}*{amount}; fh{lane}{ch} += {x};"
            );
            for (body, control, limit, correction) in
                [(&l, low, threshold, "1.f"), (&h, high, i, gain)]
            {
                replace(
                    name,
                    source,
                    body,
                    1,
                    &format!(
                        "{{ static BypassFade enabled;
                     float raw={x}, blend=enabled.follow({control}<={limit},48000.);
                     {body}
                     {x}=raw*(1.f-blend)+{x}*{correction}*blend; }}"
                    ),
                )?;
            }
        }
    }
    Ok(())
}

fn predelay_monitor(source: &mut String, name: &str, channels: &[&str]) -> io::Result<()> {
    let first = channels[0];
    let start = super::unique_offset(name, source, &format!("oQ{first} = oR{first} -"))?;
    let end = super::unique_offset(name, source, "if (bypassPre)")?;
    let end = end
        + source[end..]
            .find("//plugin only")
            .ok_or_else(|| super::source_changed(name, "predelay bypass"))?;
    super::check_occurrences(name, &source[start..end], "cQ++; cR++; cS++; cT++;", 1)?;
    let mut block = String::from(
        "static BypassFade bypassDelay;
        const float bypassMix=bypassDelay.follow(bypassPre,48000.);\n",
    );
    let precision = if channels.len() == 1 {
        "double"
    } else {
        "float"
    };
    write!(
        block,
        "static ControlRamp tail;
        const float decay=tail.follow(bypassVerb ? 0.059375f : damping,96);
        const {precision} direct=resample.listen(bypassVerb,getSampleRate());"
    )
    .expect("write to string");
    block.push_str(&room_return(channels));
    for ch in channels {
        write!(
            block,
            "
            static RoomPredelay delayQ{ch},delayR{ch},delayS{ch},delayT{ch};
            oQ{ch}=delayQ{ch}.process(oR{ch},dpQ,true);
            oR{ch}=delayR{ch}.process(oS{ch},dpR,true);
            oS{ch}=delayS{ch}.process(oT{ch},dpS,true);
            oT{ch}=delayT{ch}.process(inputSample{ch},dpT);
            oQ{ch}=float(inputSample{ch})*bypassMix+oQ{ch}*(1.f-bypassMix);
        "
        )
        .expect("write to string");
    }
    source.replace_range(start..end, &block);
    for lane in 'A'..='D' {
        for ch in channels {
            let feed = format!("f{lane}{ch}*damping + oQ{ch}");
            let return_only = format!("f{lane}{ch} + (1.f-float(direct))*oQ{ch}");
            replace(name, source, &feed, 1, &return_only)?;
        }
    }
    damping(name, source, channels)
}

fn bright_ambience(source: &mut String) -> io::Result<()> {
    let name = "BrightAmbience";
    replace(
        name,
        source,
        "int32_t temp;",
        1,
        r"static SettingFade sustain;
        const auto wetReturn = [](double x) {
            return fabs(x) <= 2.0 ? x : copysign(4.0 - 4.0 / fabs(x), x);
        };",
    )?;
    // All 33 banks truncate once per channel, even when Decay is zero.
    replace(
        name,
        source,
        "(int32_t)((double)temp/decay)",
        66,
        "(int64_t)((double)temp/decay)",
    )?;
    replace(
        name,
        source,
        "count = gcount;",
        1,
        "count = gcount; sustain.follow(cpu,getSampleRate());",
    )?;
    for ch in ['L', 'R'] {
        replace(
            name,
            source,
            &format!("//begin {ch}"),
            1,
            &format!("auto bank{ch}=[&](int cpu){{int64_t temp;"),
        )?;
        replace(
            name,
            source,
            &format!(
                "inputSample{ch} = (inputSample{ch}*(1-wet))+((double)(temp/(8388352.0*scale))*wet);"
            ),
            1,
            &format!(
                "return wetReturn(temp/(8388352.0*scale)*wet); }};
            inputSample{ch}=inputSample{ch}*(1.-wet)+bank{ch}(sustain.a)*(1.-sustain.mix);
            if(sustain.a!=sustain.b)inputSample{ch}+=bank{ch}(sustain.b)*sustain.mix;"
            ),
        )?;
    }
    Ok(())
}

fn bright_ambience2(source: &mut String) -> io::Result<()> {
    let name = "BrightAmbience2";
    replace(
        name,
        source,
        "double wet = D;",
        1,
        r"double wet = D;
    auto record = [](double value) {
        const double top = std::numeric_limits<float>::max();
        if (fabs(value) >= top + 0x1p103) return 0.0f;
        if (fabs(value) > top) return float(copysign(top, value));
        const float sample = float(value);
        return std::isnormal(sample) ? sample : 0.0f;
    };",
    )?;
    // The input guard still feeds the dry mix.
    for (channel, feedback) in [("L", "A"), ("R", "B")] {
        let echo = format!("((sin(feedback{feedback})/sqrt(length+1))*feedbackAmount)");
        replace(
            name,
            source,
            &format!("p{channel}[count] = inputSample{channel} + {echo};"),
            1,
            &format!(
                "p{channel}[count] = record(inputSample{channel} + (sin(feedback{feedback})/previousScale)*feedbackAmount);"
            ),
        )?;
    }
    replace(
        name,
        source,
        "gcount--;",
        1,
        r"if (fabs(feedbackA) < 1.18e-23) feedbackA = 0.;
    if (fabs(feedbackB) < 1.18e-23) feedbackB = 0.;
    if (previousScale > scale) {
        double excess = previousScale - scale;
        if (feedbackAmount < 2e-5) {
            const double depth = 1.-feedbackAmount/2e-5;
            excess *= 1.-depth*depth/128.;
        }
        const double next = scale + excess * (1.-feedbackAmount);
        previousScale = next < previousScale ? next : scale;
    }
    gcount--;",
    )?;
    discharge(
        "BrightAmbience2",
        source,
        "feedbackA = (feedbackA *",
        "feedbackAmount",
        ["feedbackA", "feedbackB"].into_iter().map(String::from),
    )
}

fn tone_filters(source: &mut String, name: &str) -> io::Result<()> {
    for bank in ['A', 'B'] {
        let marker = format!("iir{bank}L = (iir{bank}L*");
        discharge(
            name,
            source,
            &marker,
            "lowpass",
            ['L', 'R'].into_iter().map(|ch| format!("iir{bank}{ch}")),
        )?;
    }
    Ok(())
}

fn golem(source: &mut String) -> io::Result<()> {
    let start = super::unique_offset(
        "Golem",
        source,
        "if (phase == 2) inputSampleL = -inputSampleL;",
    )?;
    let end = super::unique_offset("Golem", source, "inputSampleR = inputSampleL;")?;
    let original = source
        .get(start..end)
        .ok_or_else(|| super::source_changed("Golem", "mic order"))?;
    for marker in [
        "p[count+2048] = p[count] = inputSampleL;",
        "p[count+2048] = p[count] = inputSampleR;",
        "inputSampleL = p[count+near]*nearLevel;",
        "inputSampleR += p[count+far]*farLevel;",
    ] {
        super::check_occurrences("Golem", original, marker, 1)?;
    }
    source.replace_range(start..end,r"static TimedHistory a,b;
        static TapFade position;
        static ControlRamp balance;
        const double spacing=(1./44100.)*getSampleRate();
        a.data.push_back(inputSampleL);
        b.data.push_back(inputSampleR);
        position.select(offset,phase==2||phase==4,getSampleRate());
        const double right=balance.follow(gainR,int(getSampleRate()*0.002));
        auto response=[&](int index){
            double delay=position.x[index];
            auto &mic=delay<0.?b:a;
            int near=int(fabs(delay));
            double f=fabs(delay)-near;
            double tap=mic.preciseHead(near*spacing,spacing)*(1.-f)+mic.preciseHead((near+1)*spacing,spacing)*f;
            double x=delay>0.?tap:inputSampleL;
            double y=delay<0.?tap:inputSampleR;
            return (position.y[index]?-x:x)*(1.-right)+y*right;
        };
        double first=response(position.a);
        inputSampleL=position.a==position.b?first:first*(1.-position.mix)+response(position.b)*position.mix;
        ");
    Ok(())
}
fn wider(source: &mut String) -> io::Result<()> {
    let name = "Wider";
    replace(name, source, "* 20 * overallscale", 1, "* 20")?;
    replace(
        name,
        source,
        "if (count < 1 || count > 2048)",
        1,
        "static TimedHistory line;
         line.data.push_back(side);
         if (count < 1 || count > 2048)",
    )?;
    for (tap, op) in [("near", "="), ("far", "+=")] {
        replace(
            name,
            source,
            &format!("side {op} p[count+{tap}]*{tap}Level"),
            1,
            &format!("side {op} line.audio({tap},getSampleRate())*{tap}Level"),
        )?;
    }
    Ok(())
}
fn chorus_ensemble(source: &mut String) -> io::Result<()> {
    // C++ decrements the cursor after writing. The current write is
    // therefore one slot ahead of the base used for all four taps.
    replace(
        "ChorusEnsemble",
        source,
        "count = gcount + (int)floor(offset);",
        4,
        "offset = std::max(1.0, offset);
        count = gcount + (int)floor(offset);",
    )
}
fn stereo_ensemble(source: &mut String) -> io::Result<()> {
    let name = "StereoEnsemble";
    replace(
        name,
        source,
        "int cycleEnd = floor(overallscale);",
        1,
        "int cycleEnd = 1;",
    )?;
    let start = super::unique_offset(name, source, "double temp = 0.0;")?;
    let end = super::unique_offset(name, source, "inputSampleL = (outL * outlevel)")?;
    let mut sum = source[start..end].to_owned();
    for (i, id) in ('A'..='L').enumerate() {
        let (ch, op) = if i % 2 == 0 { ("L", "=") } else { ("R", "+=") };
        let old = format!(
            "one{id}--; if (one{id} < 0 || one{id} > maxdelay{id}) {{one{id} = maxdelay{id};}} temp {op} d{id}[one{id}];"
        );
        replace(
            name,
            &mut sum,
            &format!("d{id}[one{id}] = inputSample{ch};"),
            1,
            "",
        )?;
        replace(
            name,
            &mut sum,
            &old,
            1,
            &format!("temp {op} ensemble{ch}.preciseHead(ages[{i}]*overallscale,overallscale);"),
        )?;
    }
    source.replace_range(start..end,&format!(
        "static TimedHistory ensembleL,ensembleR;
        ensembleL.data.push_back(inputSampleL); ensembleR.data.push_back(inputSampleR);
        static SettingFade voices;
        static std::array<int,12> delays[2];
        std::array<int,12> request={{maxdelayA,maxdelayB,maxdelayC,maxdelayD,maxdelayE,maxdelayF,maxdelayG,maxdelayH,maxdelayI,maxdelayJ,maxdelayK,maxdelayL}};
        if(voices.a<0) delays[0]=request;
        int slot=voices.a<0?0:voices.a;
        voices.follow(delays[slot]==request?slot:1-slot,getSampleRate());
        if(voices.start) delays[voices.b]=request;
        auto mix=[&](auto ages){{
            double outL=0.,outR=0.;
            {sum}
            return std::array<double,2>{{outL,outR}};
        }};
        auto a=mix(delays[voices.a]), b=mix(delays[voices.b]);
        outL=a[0]*(1.-voices.mix)+b[0]*voices.mix;
        outR=a[1]*(1.-voices.mix)+b[1]*voices.mix;
        static ControlRamp blend;
        double target=outlevel;
        double outlevel=blend.follow(target,int(getSampleRate()*0.002));
        dryL=dryR=1.-outlevel*0.65;
        "
    ));
    Ok(())
}
fn take_care(source: &mut String) -> io::Result<()> {
    replace(
        "TakeCare",
        source,
        "if (buf < targetBuf) buf++;",
        1,
        r"if (buf < targetBuf) {
                ++buf;
                a3AL[buf] = a3BL[buf] = a3CL[buf] = 0;
                a3DL[buf] = a3EL[buf] = a3FL[buf] = 0;
                a3GL[buf] = a3HL[buf] = a3IL[buf] = 0;
                a3AR[buf] = a3BR[buf] = a3CR[buf] = 0;
                a3DR[buf] = a3ER[buf] = a3FR[buf] = 0;
                a3GR[buf] = a3HR[buf] = a3IR[buf] = 0;
            }",
    )?;
    replace("TakeCare", source, ">buf)?buf+1:0", 36, ">=buf+1)?buf+1:0")
}
fn disintegrate(source: &mut String) -> io::Result<()> {
    // The original rings are large enough for the longest sweep. Buffer
    // size still controls the read offset. A one-slot delay reads itself.
    for (old, count, new) in [
        ("?dscBuf:0", 4, "?dscBufMax:0"),
        (">= dscBuf)", 2, ">= dscBufMax)"),
        ("]*dscBuf)", 4, "]*positionSpan)"),
        ("*= boost;", 2, "*= fmin(boost,1.+1./(x+2));"),
        (
            "if (fabs(inputSampleL)<1.18e-23) inputSampleL = fpdL * 1.18e-17;",
            1,
            "",
        ),
        (
            "if (fabs(inputSampleR)<1.18e-23) inputSampleR = fpdR * 1.18e-17;",
            1,
            "",
        ),
        (
            "inputSampleR *= topdB;",
            1,
            r"inputSampleR *= topdB;
        static StageFade<20> selection;
        selection.select(layers,getSampleRate());
        auto weight=[&](int n) {
            auto taper=[](double x){ return x*x*(3.-2.*x); };
            return (n?taper(selection.through[n-1]):1.)-(n<selection.end?taper(selection.through[n]):0.);
        };
        static GainRamp span,drive;
        int duration=int(getSampleRate()*0.002);
        double positionSpan=span.follow(dscBuf==1 ? 0. : dscBuf,duration);
        double target=boost;
        double boost=drive.follow(target,duration);",
        ),
        (
            "double wet = E;",
            1,
            r"double wet = E;
        static int idle[layersMax] = {};
        for (int layer = 0; layer < layersMax; ++layer) {
            if (layer >= layers) {
                if (idle[layer] < 2048) idle[layer] += sampleFrames;
                continue;
            }
            if (idle[layer] >= 2048) {
                for (int i = 0; i < dscBufMax; ++i)
                    dBaL[i][layer] = dBaR[i][layer] = 0;
                dBaPosL[layer] = dBaPosR[layer] = 0;
                dBaPosBL[layer] = dBaPosBR[layer] = 0;
            }
            idle[layer] = 0;
        }
        const double close = std::max(0.0, 1.0 - 50000.0*(1.0-f));
        const double release = 1.0 - close*close/128;",
        ),
        (
            "inputSampleL = outFilterL;",
            1,
            "inputSampleL = outFilterL; outFilterL *= release;",
        ),
        (
            "inputSampleR = outFilterR;",
            1,
            "inputSampleR = outFilterR; outFilterR *= release;",
        ),
    ] {
        replace("Disintegrate", source, old, count, new)?;
    }
    super::blocks(
        "Disintegrate",
        source,
        "for (int x = 0; x < layers; x++) {",
        2,
        |side, body| {
            let ch = ['L', 'R'][side];
            Ok(format!(
                "double mixed{ch}=inputSample{ch}*weight(0);
            for(int x=0;x<selection.end;++x){{ {body}
                mixed{ch}+=inputSample{ch}*weight(x+1);
            }}
            inputSample{ch}=mixed{ch};"
            ))
        },
    )
}

// Compare with the original forward-writing C++ arrays. The center tap
// has constant age at a given rate. Resize the read window around it.
fn decrackle(source: &mut String) -> io::Result<()> {
    let name = "DeCrackle";
    for (old, new) in [
        (
            "double maxHeight = 1.0*overallscale;",
            "double maxHeight = 1.0;",
        ),
        (
            "(int)(B*((double)(kshort/8)*overallscale))",
            "int(B*double(kshort/8))",
        ),
        (
            "int halfTrig =",
            r"adjDelay = std::max(0,adjDelay);
        const int center = int(round(99.*overallscale));
        iirCut = fmax(iirCut, 0.005/overallscale);
        int halfTrig =",
        ),
        (
            "int halfBez = 0.5*adjDelay;",
            r"int halfBez = 0;
        const double radius=fmax(0.,100.*B-1.);
        double width=fmin(center,radius*overallscale);
        auto peakLead=[](double n) {
            return floor(fmin(0.5+pow((n+1.)/100.,3.),0.999)*2.*n)-n;
        };
        double lead=peakLead(floor(radius));
        lead+=(peakLead(ceil(radius))-lead)*(radius-floor(radius));
        const double attack=fmax(center-width,center-lead*overallscale);",
        ),
        (
            "rect = fabs((iirCSample",
            r"PoleDelay level(iirCSample[x],rect,filterRef*filterRef,getSampleRate());
            rect = fabs((iirCSample",
        ),
        (
            "count++; if (count < 0 || count > adjDelay) count = 0;",
            r"const int oldest = (count+kshort-center)%kshort;
        auto readLevel=[&](auto *data,double age){
            int i=(count+kshort-int(age))%kshort;
            double v=fabs(data[i]);
            return v+(fabs(data[(i+kshort-1)%kshort])-v)*(age-int(age));
        };
        double floorLevel=readLevel(aCL,center+width);
        double ceilLevel=readLevel(aCL,center-width);
        double beforeL=readLevel(aAL,attack), beforeR=readLevel(aAR,attack);
        count = (count+1)%kshort;
        static TimedHistory previousL, previousR;
        previousL.data.push_back(drySampleL);
        previousR.data.push_back(drySampleR);
        static int recorded=0;
        if (recorded<kshort) ++recorded;
        if (recorded>int(center-width)) {",
        ),
        ("fmax(prevL,prevR)", "fmax(fabs(prevL),fabs(prevR))"),
        (
            "if (wet == 0.0) {\n\t\t\tinputSampleL = outL - inputSampleL;\n\t\t\tinputSampleR = outR - inputSampleR;\n\t\t}",
            "",
        ),
        (
            "if (wet < 1.0 && wet > 0.0) {",
            r"const double removedL = outL - inputSampleL;
            const double removedR = outR - inputSampleR;
            if (wet < 1.0 && wet > 0.0) {",
        ),
        (
            "if (surface > 0.0 && wet > 0.0) {",
            r"if (surface > 0.0) {
            const double gatePower = (1.-gateOnAudio)*(1.-gateOnAudio);
            PoleDelay left(prevOutL,inputSampleL,gatePower*(1.-surfaceL),getSampleRate());
            PoleDelay right(prevOutR,inputSampleR,gatePower*(1.-surfaceR),getSampleRate());",
        ),
        ("double near = rect;", "double near = ceilLevel;"),
        ("aCL[count-((count > adjDelay)?adjDelay+1:0)]", "floorLevel"),
        (
            "} //if we're also adding surface noise reduction that goes here",
            r"} else {
            prevOutL = inputSampleL;
            prevOutR = inputSampleR;
        }
        inputSampleL = removedL*monitor + inputSampleL*(1.-monitor);
        inputSampleR = removedR*monitor + inputSampleR*(1.-monitor);
        } else inputSampleL = inputSampleR = 0.0;",
        ),
    ] {
        replace(name, source, old, 1, new)?;
    }
    replace(name, source, "2.0)/overallscale;", 2, "2.0);")?;
    for side in ["L", "R"] {
        let assign = format!("iir{side}Angle[x] =");
        let delayed = format!(
            "AngleDelays pole(iir{side}Angle[x],iir{side}Sample[x],bez{side},filterOut,1.,getSampleRate()); {assign}"
        );
        replace(name, source, &assign, 1, &delayed)?;
        let preview = format!(
            "aA{side}[(count+halfRaw+offset)-(((count+halfRaw+offset) > adjDelay)?adjDelay+1:0)]"
        );
        let read = format!("previous{side}.read(fmax(center-overallscale,center-width))");
        replace(name, source, &preview, 1, &read)?;
        let trigger =
            format!("aA{side}[(count+halfTrig)-(((count+halfTrig) > adjDelay)?adjDelay+1:0)]");
        replace(name, source, &trigger, 1, &format!("before{side}"))?;
    }
    for tap in ["halfRaw", "halfBez"] {
        let read = format!("[(count+{tap})-(((count+{tap}) > adjDelay)?adjDelay+1:0)]");
        replace(name, source, &read, 2, "[oldest]")?;
    }
    Ok(())
}
