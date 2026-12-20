//! Changes to the original level detectors. Every replacement must
//! match once in each C++ method, including the float path.
use super::replace;
use std::{fmt::Write as _, io};

pub(super) fn applies(name: &str) -> bool {
    matches!(
        name,
        "Dynamics"
            | "DynamicsMono"
            | "Pressure4"
            | "Pressure4Mono"
            | "Pressure5"
            | "VariMu"
            | "Thunder"
            | "Overheads"
            | "Pop"
            | "Pop2"
            | "PurestSquish"
            | "BlockParty"
            | "Dynamics2"
            | "Dynamics2Mono"
            | "DeNoise"
            | "CStrip"
            | "Pop3"
            | "Pop3Mono"
            | "StoneFireComp"
            | "ConsoleXPre"
            | "ConsoleXChannel"
            | "ConsoleXBuss"
            | "Logical4"
            | "PointyGuitar"
            | "PunchyGuitar"
            | "Smooth"
            | "Preponderant"
            | "curve"
            | "Recurve"
            | "curvemono"
            | "kCathedral"
            | "kChamberAR"
            | "kPlateA"
            | "kPlateB"
            | "kPlateC"
            | "kPlateD"
    )
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    match name {
        "Dynamics2" | "Dynamics2Mono" => {
            replace(
                name,
                source,
                "gate+(sloRez*bezGate)) bezGate = ((bezGate*overallscale*3.0)+3.0)*(0.25/overallscale);",
                1,
                "gate) bezGate += (3.0-bezGate)*(0.25/overallscale);",
            )?;
            replace(
                name,
                source,
                "bezGate-(sloRez*sloRez)",
                1,
                "bezGate-fmax(sloRez*sloRez,0.00001/overallscale)",
            )
        }
        "DeNoise" => denoise(source),
        "Pressure4" | "Pressure4Mono" | "Pressure5" | "Thunder" => {
            pressure(name, source, &[""], "AB")
        }
        "Overheads" => overheads(source),
        "VariMu" | "Pop" | "Pop2" => pressure(name, source, &["L", "R"], "AB"),
        "PurestSquish" | "BlockParty" => pressure(name, source, &["L", "R"], "ABCDE"),
        "Dynamics" | "DynamicsMono" | "CStrip" | "PointyGuitar" | "PunchyGuitar" => {
            let channels: &[&str] = if name == "DynamicsMono" {
                &[""]
            } else {
                &["L", "R"]
            };
            for ch in channels {
                let detector = if matches!(name, "Dynamics" | "DynamicsMono") {
                    classic(name, source, ch)?;
                    "drySample"
                } else if matches!(name, "PointyGuitar" | "PunchyGuitar") {
                    let index = usize::from(*ch == "R");
                    replace(name,source,&format!("if (inputSample{ch} > 0.0)"),1,
                        &format!("double key{ch}=guitarSidechain ? guitarDetector[{index}] : inputSample{ch};
                         if (key{ch} > 0.0)"))?;
                    for threshold in ["onthreshold", "offthreshold"] {
                        replace(
                            name,
                            source,
                            &format!("fabs(inputSample{ch}) > {threshold}"),
                            1,
                            &format!("fabs(key{ch}) > {threshold}"),
                        )?;
                    }
                    "key"
                } else {
                    "inputSample"
                };
                gate(name, source, ch, detector)?;
            }
            Ok(())
        }
        "Pop3" | "Pop3Mono" => pop_band(name, source, "pop", ""),
        "StoneFireComp" | "ConsoleXPre" | "ConsoleXChannel" | "ConsoleXBuss" => {
            pop_band(name, source, "fire", "F")?;
            pop_band(name, source, "stone", "S")
        }
        "Compresaturator" => {
            empty_window(source, "L", "in1")?;
            empty_window(source, "R", "in2")
        }
        "Logical4" => logical(source),
        "Smooth" => smooth(source),
        "Preponderant" => balance(source),
        "curve" | "Recurve" => {
            let maximum = if name == "curve" { 1. } else { 2. };
            recover(name, source, "gain", maximum, "L", "R")
        }
        "curvemono" => {
            replace(
                name,
                source,
                "\tgain = 1.0;",
                1,
                "\tgain = 1.0; recoverGain = {};",
            )?;
            recover(name, source, "gain", 1., "", "")
        }
        "kPlateA" | "kPlateB" | "kPlateC" | "kPlateD" | "kCathedral" | "kChamberAR" => {
            if name.starts_with("kPlate") {
                recover(name, source, "gainIn", 1., "L", "R")?;
            }
            for ch in ["L", "R"] {
                recover(name, source, &format!("gainOut{ch}"), 1., ch, ch)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

fn denoise(source: &mut String) -> io::Result<()> {
    let name = "DeNoise";
    let marker = "double wet = H;";
    replace(
        name,
        source,
        marker,
        1,
        "double wet = H;
         auto bandGain = [](double& level, double threshold) {
             if (threshold == 0.0) level = fmax(level, 1.0);
             else if (level < 1.18e-23) level = 0.0;
             return fmin(level, 1.0);
         };",
    )?;
    for ch in ['L', 'R'] {
        for band in ["top", "pearA", "pearB", "pearC", "pearD", "pearE"] {
            let level = if band == "top" {
                format!("topLevl{ch}")
            } else {
                format!("{band}[levl{ch}]")
            };
            replace(
                name,
                source,
                &format!("fmin({level},1.0)"),
                1,
                &format!("bandGain({level},{band}Thresh)"),
            )?;
        }
    }
    Ok(())
}

// Check the level separately from the threshold used to calculate
// gain. A zero gate threshold still responds to any nonzero level.
fn pop_band(name: &str, source: &mut String, band: &str, id: &str) -> io::Result<()> {
    let mono = name == "Pop3Mono";
    let input = if band == "pop" { "inputSample" } else { band };
    let gain = format!("{band}Comp");
    if !mono {
        stereo_link(name, source, &gain, &format!("comp{id}Attack"))?;
    }
    let channels: &[&str] = if mono { &[""] } else { &["L", "R"] };
    for side in channels {
        let level = format!("fabs({input}{side})");
        let attack = format!("{level} > comp{id}Thresh");
        replace(
            name,
            source,
            &attack,
            1,
            &format!("{attack} && {level}>=1.18e-23"),
        )?;
        let g = format!("{gain}{side}");
        let clamp = format!("{g} = fmax(fmin({g},1.0),0.0);");
        replace(
            name,
            source,
            &clamp,
            1,
            &format!("{clamp} if ({g}<std::numeric_limits<double>::min()) {g}=0.;"),
        )?;
        if name != "StoneFireComp" {
            let open = format!("{level} > gate{id}Thresh");
            replace(
                name,
                source,
                &open,
                1,
                &format!("{open} && (gate{id}Thresh==0. || {level}>=1.18e-23)"),
            )?;
        }
    }
    if name != "StoneFireComp" {
        let gate = format!("{band}Gate");
        replace(
            name,
            source,
            &format!("if ({gate} < 0.0)"),
            1,
            &format!("if ({gate} < std::numeric_limits<double>::min())"),
        )?;
    }
    Ok(())
}

// Keep both original comparisons. A step stops at the other gain,
// so the second comparison cannot reverse the first one.
fn stereo_link(name: &str, source: &mut String, gain: &str, attack: &str) -> io::Result<()> {
    for (side, other) in [('L', 'R'), ('R', 'L')] {
        let high = format!("{gain}{side}");
        let low = format!("{gain}{other}");
        let test = format!("if ({high} > {low})");
        replace(
            name,
            source,
            &format!("{test} {high} -= ({high} * {attack});"),
            1,
            &format!("{test} {high} = fmax({low}, {high} - ({high} * {attack}));"),
        )?;
    }
    Ok(())
}

// The corrected reference still uses the original signed taps and
// mirror buffer. Its two removal sites handle fixed and shrinking widths.
fn empty_window(source: &mut String, channel: &str, input: &str) -> io::Result<()> {
    let name = "Compresaturator";
    let width = format!("lastWidth{channel}");
    let pad = format!("padFactor{channel}");
    let filled = format!("filled{channel}");
    let idle = format!("idle{channel}");
    let release = format!("if (bridgerectifier < 0.01) {pad} *= 0.9999;");
    replace(
        name,
        source,
        &release,
        1,
        &format!("const bool quiet{channel}=bridgerectifier < 0.01; {release}"),
    )?;
    let subtract = format!("{pad} -= d{channel}[dCount+{width}];");
    replace(
        name,
        source,
        &subtract,
        2,
        &format!("if ({filled}>={width}) {subtract}"),
    )?;
    let floor = format!("if ({pad} < 0) {pad} = 0;");
    let retire = format!(
        "{floor}
         {filled}=std::min({width},{filled}+1);
         {idle}=(fabs(*{input})<1.18e-23 || satComp==0. || (quiet{channel} && d{channel}[dCount]==0.)) ?
             std::min({width},{idle}+1) : 0;
         soft{channel}=(quiet{channel} || satComp==0.) ? std::min({width},soft{channel}+1) : 0;
         if ({idle}=={width} || (soft{channel}=={width} && {pad}>{width}*1.e-6)) {{
            {pad}=0.; {filled}=0;
         }}"
    );
    replace(name, source, &floor, 1, &retire)
}

// Trigger on the monitored signal, which can differ from the
// sample passing through the gate. Keep the higher retrigger level.
fn gate(name: &str, source: &mut String, ch: &str, detector: &str) -> io::Result<()> {
    let input = format!("fabs({detector}{ch})");
    let hold = format!("gateroller{ch}");
    let length = format!("ZeroCross{ch}");
    replace(
        name,
        source,
        &format!("if (gate{ch} == 0.0)\n"),
        1,
        &format!("if ({hold} < 1.)\n"),
    )?;
    replace(
        name,
        source,
        &format!("if ({hold} == 0.0)"),
        1,
        &format!("if ({hold} < 1.)"),
    )?;
    if name != "CStrip" {
        replace(
            name,
            source,
            &format!("{input} > offthreshold"),
            1,
            &format!("{input} > ({length} <= 1 ? onthreshold : offthreshold)"),
        )?;
        replace(
            name,
            source,
            &format!("if ({hold} < 1.) {hold} = {length};"),
            1,
            &format!("if ({hold} < 1.) {hold} = fmax(1.0, {length});"),
        )?;
        replace(
            name,
            source,
            &format!("if ({hold} < {length}) {hold} = {length};"),
            1,
            &format!("if ({length} <= 1 || {hold} < {length}) {hold} = fmax(1.0, {length});"),
        )?;
    }
    replace(
        name,
        source,
        &format!("{hold} -= release;"),
        4,
        &format!("{hold}=fmax({hold}-release, {input}>onthreshold ? 1. : 0.);"),
    )
}

// The sign of the sample selects the gain. After 2,048 quiet frames
// also release the opposite gain without any boost.
fn classic(name: &str, source: &mut String, ch: &str) -> io::Result<()> {
    let dry = format!("if (fabs(inputSample{ch})<1.18e-23)");
    replace(
        name,
        source,
        &dry,
        1,
        &format!(
            "quiet{ch}=fabs(inputSample{ch})<1.18e-23 ? std::min(2049u,quiet{ch}+1) : 0; {dry}"
        ),
    )?;
    for (active, idle) in [("pos", "neg"), ("neg", "pos")] {
        let target = format!("target{active}{ch}");
        let update = format!("{target} += (input{active} * remainder);");
        replace(
            name,
            source,
            &update,
            1,
            &format!("{update} {target}=fmax({target},1e-30);"),
        )?;
        for bank in ['A', 'B'] {
            let gain = format!("control{bank}{active}{ch}");
            let other = format!("control{bank}{idle}{ch}");
            let update = format!("{gain} += (calc{active}*remainder);");
            replace(
                name,
                source,
                &update,
                1,
                &format!(
                    "{update}
                 {gain}=fmin(4.,{gain});
                 if(quiet{ch}>2048)
                    {other}={other}*divisor+(1./fmax(1.,target{idle}{ch}))*remainder;"
                ),
            )?;
        }
    }
    Ok(())
}

// Keep the original per-polarity updates and the left-to-right
// link. The ceiling applies to the stored result, after the attack.
fn logical(source: &mut String) -> io::Result<()> {
    let input = "inputSampleR = *in2;";
    let mut timing = String::from(
        r"inputSampleR = *in2;
        quietL = fabs(inputSampleL)<1.18e-23 ? std::min(2049u,quietL+1) : 0;
        quietR = fabs(inputSampleR)<1.18e-23 ? std::min(2049u,quietR+1) : 0;
        auto resume = [&](int stage,int ch,unsigned quiet,double& supply,
                          double& avg,double& nvg,std::initializer_list<double*> gains) {
            unsigned& lapse=idle[stage-1][ch];
            unsigned& skippedQuietFrames=missed[stage-1][ch];
            if(ratioselector<stage) {
                lapse=std::min(2048u,lapse+1);
                if(quiet>2048) skippedQuietFrames=std::min(2048u,skippedQuietFrames+1);
            } else if(lapse) {
                if(lapse>=2048) supply=0.;
                double retained=lapse>=2048 ? 0. : pow(127./128.,skippedQuietFrames);
                if(retained!=1.) {
                    avg*=retained;
                    nvg*=retained;
                    for(double* value:gains) *value=1.+(*value-1.)*retained;
                }
                lapse=skippedQuietFrames=0;
            }
        };
    ",
    );
    for (stage, index, limit) in [("", 0, 4), ("B", 1, 4), ("C", 2, 11)] {
        for (ch, side) in ["L", "R"].into_iter().enumerate() {
            let end = format!("{stage}{side}");
            if index > 0 {
                writeln!(
                    timing,
                    "resume({index},{ch},quiet{side},control{end},avg{end},nvg{end},
                    {{&targetpos{end},&targetneg{end},&controlApos{end},&controlAneg{end},
                      &controlBpos{end},&controlBneg{end}}});"
                )
                .expect("writing to a string cannot fail");
            }
            for bank in ["A", "B"] {
                for (active, idle) in [("pos", "neg"), ("neg", "pos")] {
                    let gain = format!("control{bank}{active}{end}");
                    let other = format!("control{bank}{idle}{end}");
                    let update = format!("{gain} += (calc{active}*remainder{stage});");
                    replace(
                        "Logical4",
                        source,
                        &update,
                        1,
                        &format!(
                            "{update}
                         {gain}=std::min({limit}.,{gain});
                         if(quiet{side}>2048) {{
                            const double release=1./std::max(1.,target{idle}{end});
                            {other}={other}*divisor{stage}+release*release*(1.-divisor{stage});
                         }}"
                        ),
                    )?;
                }
            }
        }
    }
    replace("Logical4", source, input, 1, &timing)
}

fn smooth(source: &mut String) -> io::Result<()> {
    for channel in ["L", "R"] {
        for stage in 'A'..='E' {
            let gain = format!("gain{stage}{channel}");
            let update = format!("{gain} *= (1.0 - chase);");
            replace(
                "Smooth",
                source,
                &update,
                1,
                &format!(
                    "if(chase<2e-5) {{
                    const double difference = {gain}-1.;
                    const double depth = 1.-chase/2e-5;
                    const double tiny = chase==0. ? 1e-12 : 1e-30;
                    {gain} = fabs(difference)<tiny ? 1. : 1.+difference*(1.-depth*depth/128.);
                }}
                {update}"
                ),
            )?;
            replace(
                "Smooth",
                source,
                &format!("if ({gain} < 0.0)"),
                1,
                &format!("if ({gain} < 1e-100)"),
            )?;
        }
    }
    Ok(())
}

fn balance(source: &mut String) -> io::Result<()> {
    for (ch, input) in [("L", "in1"), ("R", "in2")] {
        let update = format!("quickness{ch} *= (1.0-chase);");
        replace(
            "Preponderant",
            source,
            &update,
            1,
            &format!(
                "const bool bandsQuiet{ch} = fabs(*{input}) < 1.18e-23 &&
                 bassTrack{ch}<=quickness{ch} && midTrack{ch}<=quickness{ch} &&
                 highTrack{ch}<=quickness{ch};
             {update}"
            ),
        )?;
        let first = format!("if (bassTrack{ch} > midTrack{ch})");
        let last = format!("if (highBalance{ch} > 0.618033988749894848204586)");
        replace(
            "Preponderant",
            source,
            &first,
            1,
            &format!("if (!bandsQuiet{ch}) {{ {first}"),
        )?;
        replace("Preponderant", source, &last, 1, &format!("}} {last}"))?;
    }
    Ok(())
}

fn recover(
    name: &str,
    source: &mut String,
    gain: &str,
    maximum: f64,
    left: &str,
    right: &str,
) -> io::Result<()> {
    let first = format!("inputSample{left} *= {gain};");
    let last = format!(
        "{gain} += sin((fabs(inputSample{right}*4)>1)?4:fabs(inputSample{right}*4))*pow(inputSample{right},4);"
    );
    let state = format!("recover_{gain}");
    let peak = if left == right {
        format!("fabs(inputSample{left})")
    } else {
        "std::max(fabs(inputSampleL),fabs(inputSampleR))".to_owned()
    };
    let (before, room) = if gain.starts_with("gainOut") {
        let scale = match name {
            "kCathedral" => 4,
            "kChamberAR" => 1,
            _ => 2,
        };
        (
            format!("const double room_{gain}={peak}*{scale};"),
            format!(",room_{gain},std::max(fabs(drySampleL),fabs(drySampleR))"),
        )
    } else {
        (String::new(), String::new())
    };
    // Each VST comparison process owns one instance. The AU comparison
    // has two independent mono kernels, so those counters live in the kernel.
    let setup = if name == "curvemono" {
        format!("auto& {state}=recoverGain;")
    } else {
        format!("static GainRecovery {state};")
    };
    replace(
        name,
        source,
        &first,
        1,
        &format!("{setup} {before} {first}"),
    )?;
    replace(
        name,
        source,
        &last,
        1,
        &format!("{last} {state}.update({gain},{peak},{maximum}{room});"),
    )
}

fn pressure(name: &str, source: &mut String, channels: &[&str], banks: &str) -> io::Result<()> {
    let moving = matches!(name, "PurestSquish" | "BlockParty");
    let pop2 = name == "Pop2";
    let scale = if name == "VariMu" {
        "(overallscale*0.5)"
    } else {
        "overallscale"
    };
    if pop2 {
        super::clip_rates::clip_only2(name, source, false)?;
    }
    if moving {
        for ch in channels {
            replace(
                name,
                source,
                &format!("release{ch} /= overallscale;"),
                1,
                "",
            )?;
        }
        if name == "BlockParty" {
            replace(
                name,
                source,
                "if (overallscale > 0.0) voicing /= overallscale;",
                1,
                "",
            )?;
        } else {
            replace(
                name,
                source,
                "pow(B,4)/overallscale",
                1,
                "1.-pow(1.-pow(B,4),1./overallscale)",
            )?;
        }
    } else if pop2 {
        replace(name, source, ")*overallscale;", 2, ");")?;
    } else {
        let normalized = if name == "VariMu" {
            "release /= 2.;"
        } else {
            ""
        };
        replace(name, source, "release /= overallscale;", 1, normalized)?;
        if name == "Pressure5" {
            replace(name, source, "fastest /= overallscale;", 1, "")?;
            pressure_five(name, source)?;
        }
    }
    for ch in channels {
        for bank in banks.chars() {
            let speed = format!("muSpeed{bank}{ch}");
            let step = format!("muNewSpeed{ch} / {speed}");
            for (expression, count) in [
                (format!("sqrt(fabs({speed}))"), 1),
                (format!("({speed} * {speed})"), 2),
            ] {
                replace(
                    name,
                    source,
                    &expression,
                    count,
                    &format!("detectorDuration({expression},{scale})"),
                )?;
            }
            let mut next = if pop2 {
                step.clone()
            } else {
                format!("fmax(1.,fmin({step},{speed}+10000.))")
            };
            next = format!("detectorStep({speed},{next},{scale})");
            if !moving && !pop2 {
                next = format!("fmin({next},40.*release+fastest)");
            }
            replace(
                name,
                source,
                &format!("{speed} = {step};"),
                if pop2 { 2 } else { 1 },
                &format!("{speed} = {next};"),
            )?;
        }
        if name == "VariMu" {
            let first = format!("if (fabs(inputSample{ch}) > fabs(previous{ch}))");
            replace(
                name,
                source,
                &first,
                1,
                &format!(
                    "static TimedHistory recent{ch};recent{ch}.data.push_back(inputSample{ch});previous{ch}=recent{ch}.read({scale});{first}"
                ),
            )?;
        }
    }
    Ok(())
}

fn overheads(source: &mut String) -> io::Result<()> {
    let name = "Overheads";
    replace(name, source, "16.0 * overallscale", 1, "16.0")?;
    replace(name,source,"double inputSampleR = *in2;",1,
        "double inputSampleR = *in2;
         static unsigned quiet = 0;
         static GainRamp amount,blend;
         double drive=amount.follow(ovhTrim,int(0.002*getSampleRate()));
         double mix=blend.follow(wet,int(0.002*getSampleRate()));
         double ovhTrim=drive,wet=mix;
         bool silent = fmax(fabs(inputSampleL),fabs(inputSampleR)) < std::numeric_limits<float>::epsilon();")?;
    replace(
        name,
        source,
        "ovhCount--;",
        1,
        "static ParallelCorrection<4> clock(getSampleRate());clock.origin=clock.half;
         static SettingFade sharp;
         double analysisL=drySampleL, analysisR=drySampleR;
         const double direct=1.-wet+ovhTrim*wet;
         if (clock.capture(analysisL,analysisR,{drySampleL*direct,drySampleR*direct},{ovhTrim,wet,double(offset),double(silent)})) {
             const double ovhTrim=clock.controls[0],wet=clock.controls[1];
             const int offset=int(clock.controls[2]);
             quiet = clock.controls[3] && fmax(fabs(analysisL),fabs(analysisR)) < std::numeric_limits<float>::epsilon() ? std::min(quiet+1,2049u) : 0;
             sharp.follow(offset,44100.);
             ovhCount--;",
    )?;
    for ch in ["L", "R"] {
        let tap = |offset: &str| {
            format!("ovh{ch}[(ovhCount+{offset})-(((ovhCount+{offset}) > 128)?129:0)]")
        };
        replace(
            name,
            source,
            &format!("ovh{ch}[ovhCount] = inputSample{ch};"),
            1,
            &format!("ovh{ch}[ovhCount] = analysis{ch};"),
        )?;
        replace(
            name,
            source,
            &format!("inputSample{ch} - {}", tap("offset")),
            1,
            &format!(
                "analysis{ch}*ovhTrim - ({}*(1.-sharp.mix)+{}*sharp.mix)*ovhTrim",
                tap("sharp.a"),
                tap("sharp.b")
            ),
        )?;
    }
    replace(name,source,"double ovhClamp = sin(",1,
        "if (ovhTrim==1. || quiet>2048) {
             double difference=ovhGain-1.;
             ovhGain=fabs(difference)<1.e-12 ? 1. : 1.+difference*(ovhTrim==1. ? 47./48. : 127./128.);
         } else { double ovhClamp = sin(")?;
    replace(
        name,
        source,
        "inputSampleL *= ovhGain; inputSampleR *= ovhGain;",
        1,
        "    }
             clock.wet.push_back({analysisL*ovhTrim*(ovhGain-1.)*wet,analysisR*ovhTrim*(ovhGain-1.)*wet});
         }
         double originalL,originalR;
         clock.output(inputSampleL,inputSampleR,originalL,originalR);
         inputSampleL+=originalL;inputSampleR+=originalR;wet=1.;",
    )
}

fn pressure_five(name: &str, source: &mut String) -> io::Result<()> {
    // Keep the original biquad calculations and bypass tests. Use the
    // passband fit only where both ultrasonic sections are active.
    let start = super::unique_offset(
        name,
        source,
        "double norm = 1.0 / (1.0 + K / fixA[fix_reso]",
    )?;
    let stop = super::unique_offset(name, source, "//for the fixed-position biquad filter")?;
    if stop <= start {
        return Err(super::source_changed(
            name,
            "reversed Pressure5 filter setup",
        ));
    }
    let second = source[start..stop].replace("fixA", "fixB");
    let marker = "double K = tan(M_PI * fixA[fix_freq]);";
    replace(name,source,marker,1,&format!("static DriveMatch matchDrive;
        double qAfter=fixA[fix_reso];
        matchDrive.tune(getSampleRate(),44100.,fixA[fix_freq]<0.4999 ? 24000. : 0.,fixA[fix_reso],qAfter);
        {marker}"))?;
    let marker = "for (int x = 0; x < fix_sL1; x++) fixB[x] = fixA[x];";
    replace(
        name,
        source,
        marker,
        1,
        &format!("{marker} {{ fixB[fix_reso]=qAfter;{second} }}"),
    )?;
    let marker = "double inputSense = fabs(inputSampleL);";
    replace(name,source,marker,1,&format!("if(fixA[fix_freq]<0.4999){{
        inputSampleL=matchDrive.before(0,inputSampleL); inputSampleR=matchDrive.before(1,inputSampleR);
    }}{marker}"))?;
    let marker = "if (fixB[fix_freq] < 0.49999) {";
    replace(name,source,marker,1,&format!("{marker}
        inputSampleL=matchDrive.after(0,inputSampleL); inputSampleR=matchDrive.after(1,inputSampleR);"))?;
    // Each phase measures the current input against its own pending
    // sample. Read the next pair after advancing the clipper.
    let start = super::unique_offset(name, source, "slewMax = fabs(inputSampleL - lastSampleL);")?;
    let end = super::unique_offset(name, source, "//begin ClipOnly2 stereo")?;
    if end <= start {
        return Err(super::source_changed(
            name,
            "reversed Pressure5 slew markers",
        ));
    }
    let slew = source[start..end].replace("slewMax", "phaseSlew");
    source.replace_range(start..end, "");
    let marker = "//begin ClipOnly2 stereo";
    replace(name, source, marker, 1, &format!("{marker}\n{slew}\n//"))?;
    super::clip_rates::clip_only2(name, source, false)?;
    let marker = "//end ClipOnly2";
    replace(
        name,
        source,
        marker,
        1,
        &format!(
            "slewMax=channel.phases[channel.tick%frames].slew;
        if(period!=frames){{
            double next=channel.shorter[channel.tick%(frames-1)].slew;
            if(next!=slewMax)slewMax+=(next-slewMax)*(frames-period);
        }}
        {marker}"
        ),
    )
}
