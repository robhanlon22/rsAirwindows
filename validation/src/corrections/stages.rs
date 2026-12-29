//! Retain the original pole and shaper calculations. Accumulate each
//! complete stage's contribution outside those calculations.
use super::{blocks, check_occurrences, replace};
use std::{fmt::Write as _, io};

pub(super) fn applies(name: &str) -> bool {
    matches!(
        name,
        "AngleEQ"
            | "AngleFilter"
            | "Creature"
            | "SubTight"
            | "ChimeyGuitar"
            | "ChimeyGuitar2"
            | "PointyGuitar"
            | "PunchyGuitar"
            | "PointyDeluxe"
            | "PunchyDeluxe"
            | "PointyDeluxe2"
            | "PunchyDeluxe2"
    )
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    match name {
        "ConsoleX3" | "ConsoleX3Mono" => return console_depth(name, source),
        "AngleFilter" | "Creature" => return variable_depth(name, source),
        "SubTight" => return sub_tight(source),
        "PointyDeluxe2" | "PunchyDeluxe2" => return fixed_guitar(name, source),
        _ => {}
    }
    if !applies(name) {
        return Ok(());
    }
    let deluxe = name.ends_with("Deluxe");
    let marker = "double inputSampleL = *in1;";
    let duration = match name {
        "PointyDeluxe" => 0.008,
        "PunchyDeluxe" => 0.004,
        _ => 0.002,
    };
    let mut settings = format!(
        "const double stageRate = getSampleRate();
         const int stageTime = int(stageRate * {duration});\n",
    );
    let targets: &[&str] = match name {
        "AngleEQ" => &["highVol", "midVol", "lowVol", "wet", "dry"],
        "ChimeyGuitar" | "ChimeyGuitar2" => &["output"],
        "PointyDeluxe" => &["drive"],
        _ if deluxe => &["drive", "pad"],
        _ => &["drive", "output"],
    };
    for target in targets {
        writeln!(
            &mut settings,
            "static GainRamp ramp{target};
             double target{target} = {target};
             double {target} = ramp{target}.level(target{target},stageTime);"
        )
        .expect("write to string");
    }
    if name == "PointyDeluxe" {
        settings.push_str(
            "static GainRamp rampPad;
             const double targetPad = pad;
             const double shaped = sqrt(sqrt(targetPad));
             const double level = rampPad.level(shaped,stageTime);
             double pad = level == shaped ? targetPad : (level*level)*(level*level);\n",
        );
    }
    if name != "AngleEQ" {
        let bands = if deluxe { 13 } else { 10 };
        writeln!(
            &mut settings,
            "static GainRamp bandRamps[{bands}];
             const double *bandGains = angG;
             double angG[{bands}];
             for (int i=0; i<{bands}; ++i) angG[i] = bandRamps[i].level(bandGains[i],stageTime);"
        )
        .expect("write to string");
        if name == "ChimeyGuitar2" {
            settings.push_str(
                "static ControlRamp detector;
                 double requestedThreshold = threshold;
                 double threshold = poles ? detector.follow(requestedThreshold,stageTime) : detector.current;\n"
            );
        }
        guitar(name, source, deluxe)?;
    }
    settings.push_str(marker);
    replace(name, source, marker, 1, &settings)?;
    if !deluxe {
        if name == "AngleEQ" {
            split(name, source, "hFreq", None, true)?;
            split(name, source, "mlFreq", Some("inputSample"), true)?;
            split(name, source, "mhFreq", Some("midSample"), false)?;
            split(name, source, "lFreq", Some("lowSample"), false)?;
        } else {
            split(name, source, "lFreq", None, true)?;
            split(name, source, "hFreq", Some("inputSample"), false)?;
        }
    }
    Ok(())
}

fn guitar(name: &str, source: &mut String, deluxe: bool) -> io::Result<()> {
    let depth = match name {
        "ChimeyGuitar" => "pow(A,2)*20.0",
        "ChimeyGuitar2" => "pow(A,3.0)*20.0",
        _ if deluxe => "drive*11.0",
        _ => "drive*10.0",
    };
    replace(
        name,
        source,
        &format!("int poles = (int)({depth});"),
        1,
        &format!(
            "const double requestedDepth=floorDepth({depth}); const int poles=int(ceil(requestedDepth));"
        ),
    )?;
    let tap = match name {
        "ChimeyGuitar" => "sin(v)",
        "ChimeyGuitar2" => "sin(fmin(fmax(v,-M_PI_2),M_PI_2))",
        _ => "v",
    };
    if tap != "v" {
        for ch in ['L', 'R'] {
            let sample = format!("inputSample{ch}");
            let shaped = tap.replace('v', &sample);
            replace(name, source, &format!("{sample} = {shaped};"), 1, "")?;
        }
    }
    let depth = if deluxe {
        "floorDepth(drive * 11.)"
    } else {
        "requestedDepth"
    };
    let header = "for (int x = 0; x < poles; x++) {";
    blocks(
        name,
        source,
        header,
        if deluxe { 1 } else { 2 },
        |i, body| {
            let sides = if deluxe { "LR" } else { ["L", "R"][i] };
            let mut code = format!(
                "{{ static StageFade<20> taps; taps.select({depth},stageRate);
                 auto shapeTap=[](double v) {{ return {tap}; }};\n",
            );
            for ch in sides.chars() {
                check_occurrences(
                    name,
                    body,
                    &format!("double band = inputSample{ch};"),
                    usize::from(ch == 'L' || !deluxe),
                )?;
                writeln!(
                    &mut code,
                    "double result{ch} = shapeTap(inputSample{ch})*taps.tap(0);"
                )
                .expect("write to string");
                if name == "ChimeyGuitar2" {
                    writeln!(
                        &mut code,
                        "double heldComp = muComp{ch}, heldSpd = muSpd{ch};"
                    )
                    .expect("write to string");
                }
            }
            code.push_str("for (int x=0; x<taps.end; ++x) {");
            if name == "ChimeyGuitar" {
                code.push_str(
                    "double fullStep = bezRez; double bezRez = fullStep*taps.through[x];",
                );
            } else if name == "ChimeyGuitar2" {
                writeln!(&mut code, "double comp=muComp{sides},speed=muSpd{sides};")
                    .expect("write to string");
            }
            code.push_str(body);
            if name == "ChimeyGuitar2" {
                writeln!(
                    &mut code,
                    "if (taps.through[x]<1.) {{
                    muComp{sides}=comp+(muComp{sides}-comp)*taps.through[x];
                    muSpd{sides}=speed+(muSpd{sides}-speed)*taps.through[x];
                }}"
                )
                .expect("write to string");
            }
            for ch in sides.chars() {
                writeln!(
                    &mut code,
                    "result{ch} += shapeTap(inputSample{ch})*taps.tap(x+1);"
                )
                .expect("write to string");
            }
            code.push_str("}\n");
            for ch in sides.chars() {
                writeln!(&mut code, "inputSample{ch} = result{ch};").expect("write to string");
                if name == "ChimeyGuitar2" {
                    writeln!(
                        &mut code,
                        "if (!poles) {{ muComp{ch}=heldComp; muSpd{ch}=heldSpd; }}"
                    )
                    .expect("write to string");
                }
            }
            code.push('}');
            Ok(code)
        },
    )
}

fn split(
    name: &str,
    source: &mut String,
    freq: &str,
    low: Option<&str>,
    residual: bool,
) -> io::Result<()> {
    let header = format!("for(int count = 0; count < (3.0+({freq}*32.0)); count++) {{");
    let stereo = name == "AngleEQ";
    blocks(
        name,
        source,
        &header,
        if stereo { 1 } else { 2 },
        |i, body| {
            let sides = if stereo { "LR" } else { ["L", "R"][i] };
            let mut body = body.to_owned();
            let mut code = format!(
                "{{ static StageFade<35> taps;
            double depth = 3.0 + {freq}*32.0;
            taps.select(ceilingDepth(depth),stageRate);
            double target = {freq};
            double {freq} = taps.cutoff.follow(target,stageTime);\n"
            );
            if residual {
                code.push_str("double weight = taps.residual(depth,stageTime);\n");
                replace(
                    name,
                    &mut body,
                    &format!("(1.0/(3.0+({freq}*32.0)))"),
                    sides.len(),
                    "weight * taps.through[count]",
                )?;
            }
            if low.is_some() {
                code.push_str("double sumL = 0., sumR = 0.;\n");
            }
            writeln!(
                &mut code,
                "for(int count=0; count<taps.end; ++count) {{{body}"
            )
            .expect("write to string");
            if let Some(tap) = low {
                for ch in sides.chars() {
                    writeln!(&mut code, "sum{ch} += {tap}{ch} * taps.tap(count+1);")
                        .expect("write to string");
                }
            }
            code.push_str("}\n");
            if let Some(tap) = low {
                for ch in sides.chars() {
                    writeln!(&mut code, "{tap}{ch} = sum{ch};").expect("write to string");
                }
            }
            code.push('}');
            Ok(code)
        },
    )
}

fn console_depth(name: &str, source: &mut String) -> io::Result<()> {
    let mono = name.ends_with("Mono");
    let rate = if mono {
        "GetSampleRate()"
    } else {
        "getSampleRate()"
    };
    let sides = if mono { "L" } else { "LR" };
    for (bank, gate) in [('H', "> 0.0"), ('L', "< 1.0")] {
        let q = if mono {
            format!("GetParameter( kParam_{bank}PQ )")
        } else {
            format!("{bank}PQ")
        };
        let old = format!("const int {bank}poles = pow({q}*3.0,3.0)+1;");
        replace(
            name,
            source,
            &old,
            1,
            &format!(
                "const double raw{bank}=pow({q}*3.0,3.0)+1.;
            const double depth{bank}=floorDepth(raw{bank});
            const int {bank}poles=int(ceil(depth{bank}));"
            ),
        )?;
        let marker = format!("if (bezier[bezier{bank}Freq] {gate}) {{");
        replace(
            name,
            source,
            &marker,
            1,
            &format!(
                "static const auto* owner{bank}=this;
             static StageFade<28> stages{bank}[2];
             auto& fade{bank}=stages{bank}[this!=owner{bank}];
             {marker}"
            ),
        )?;
        let bypass = format!("{}Bypass = true;", bank.to_ascii_lowercase());
        replace(
            name,
            source,
            &bypass,
            1,
            &format!("{bypass} fade{bank}.loaded=false;"),
        )?;
        let marker = format!("for(int count = 0; count < {bank}poles; count++) {{");
        blocks(name, source, &marker, 1, |_, body| {
            let mut body = body.to_owned();
            let reset = format!("idle{bank}[count] = 0;");
            replace(
                name,
                &mut body,
                &reset,
                1,
                &format!("if(count<{bank}poles) {reset}"),
            )?;
            let mut setup = format!("fade{bank}.select(depth{bank},{rate});\n");
            let mut after = String::new();
            if bank == 'H' {
                setup.push_str("double total=0.;for(double v:fadeH.through)total+=v;\n");
                replace(
                    name,
                    &mut body,
                    "(1.0/(double)Hpoles)",
                    sides.len(),
                    "(1./total)*fadeH.through[count]",
                )?;
            } else {
                for ch in sides.chars() {
                    writeln!(setup, "double sum{ch}=0.;").expect("write to string");
                    writeln!(body, "\nsum{ch}+=inputSample{ch}*fadeL.tap(count+1);")
                        .expect("write to string");
                    writeln!(after, "inputSample{ch}=sum{ch};").expect("write to string");
                }
            }
            Ok(format!(
                "{{ {setup} for(int count=0;count<fade{bank}.end;++count) {{{body}}} {after} }}"
            ))
        })?;
    }
    Ok(())
}

fn variable_depth(name: &str, source: &mut String) -> io::Result<()> {
    if name == "AngleFilter" {
        for ch in ['L', 'R'] {
            replace(
                name,
                source,
                &format!("inputSample{ch} = sin(inputSample{ch});"),
                1,
                &format!("inputSample{ch} = mixed{ch};"),
            )?;
        }
        // The existing retirement clock still runs from the requested depth.
        replace(
            name,
            source,
            "idle[count] = 0;",
            1,
            "if (count < poles*32) idle[count] = 0;",
        )?;
        return blocks(
            name,
            source,
            "for(int count = 0; count < poles*32; count++) {",
            1,
            |_, body| {
                Ok(format!(
                    "static StageFade<32> depth;
             depth.select(int(ceil(poles*32)),getSampleRate());
             double mixedL = sin(inputSampleL)*depth.tap(0);
             double mixedR = sin(inputSampleR)*depth.tap(0);
             for (int count=0; count<depth.end; ++count) {{{body}
                 mixedL += sin(inputSampleL)*depth.tap(count+1);
                 mixedR += sin(inputSampleR)*depth.tap(count+1);
             }}"
                ))
            },
        );
    }
    blocks(name, source, "if (stages % 2 > 0) {", 1, |_, _| {
        Ok(String::from(
            "inputSampleL = mixedL; inputSampleR = mixedR;",
        ))
    })?;
    blocks(
        name,
        source,
        "for (int x = 0; x < stages; x++) {",
        1,
        |_, body| {
            Ok(format!(
                "static StageFade<67> depth;
         depth.select(floorDepth(pow(B,2)*32.*sqrt(overallscale)+1.),getSampleRate());
         static ControlRamp gain;
         int length = int(getSampleRate()*0.002);
         double driveTarget = source;
         double source = gain.follow(driveTarget,length);
         // Protect the wet cascade only. The original dry copy is still live.
         const auto excite=[](double x){{
             const double f=std::clamp(fabs(x)*0x1p53-1.,0.,1.);
             return x*(f*f*(3.-2.*f));
         }};
         inputSampleL=excite(inputSampleL);
         inputSampleR=excite(inputSampleR);
         double mixedL = 0., mixedR = 0.;
         for (int x=0; x<depth.end; ++x) {{{body}
             double weight = (x%2 ? 1. : -1.) * depth.tap(x+1);
             mixedL += inputSampleL * weight;
             mixedR += inputSampleR * weight;
         }}"
            ))
        },
    )
}

// At neutral gain all fourteen bands can sum to silence while individual
// slow poles retain an excitation. Discharge their position and slope
// together on the 44.1 kHz design clock.
fn fixed_guitar(name: &str, source: &mut String) -> io::Result<()> {
    let stages = if name == "PointyDeluxe2" { 14 } else { 9 };
    let marker = "double inputSampleR = *in2;";
    let mut discharge = String::from(marker);
    for ch in ['L', 'R'] {
        writeln!(
            &mut discharge,
            "
            static int quiet{ch} = 0;
            quiet{ch} = fabs(inputSample{ch}) < 1.18e-23 ? std::min(quiet{ch}+1,3585) : 0;
            if (quiet{ch} > 2048 && quiet{ch} <= 3584) {{
                const int age = quiet{ch} - 2048;
                const double gain = age == 1536 ? 0. : 1. - std::min(age,64)/2048.;
                for (int x = 0; x < {stages}; ++x) {{
                    for (int y = 0; y < 14; ++y) {{
                        auto decay = [gain](double v) {{
                            v *= gain;
                            return fabs(v) < 1.18e-23 ? 0. : v;
                        }};
                        angA{ch}[x][y] = decay(angA{ch}[x][y]);
                        angS{ch}[x][y] = decay(angS{ch}[x][y]);
                    }}
                }}
            }}"
        )
        .expect("write to string");
    }
    replace(name, source, marker, 1, &discharge)
}

fn sub_tight(source: &mut String) -> io::Result<()> {
    let name = "SubTight";
    for ch in ['L', 'R'] {
        let gain = format!("0.5+fabs(subSample{ch}*0.5)");
        replace(
            name,
            source,
            &format!("{gain};"),
            1,
            &format!("std::min(1.,{gain});"),
        )?;
    }
    let right = "double inputSampleR = *in2;";
    replace(
        name,
        source,
        right,
        1,
        &format!(
            "{right}
         static int quietL = 0, quietR = 0;
         quietL = fabs(inputSampleL) < 1.18e-23 ? quietL+1 : 0;
         quietR = fabs(inputSampleR) < 1.18e-23 ? quietR+1 : 0;"
        ),
    )?;
    // Run the pinned, gain-bounded extraction twice during a slope
    // transition. Only the new path rescales its copy of the old tail.
    let start = "double subSampleL = inputSampleL * subTrim;";
    replace(
        name,
        source,
        start,
        1,
        &format!(
            "struct Path {{
            double left[16] = {{}}, right[16] = {{}}, trim = 0.;
            int skipped[16] = {{}}, previous = 0;
         }};
         struct Head {{ Path high,low; bool split=false; }};
         static Head state[2];
         static SettingBlend<double> select;
         double request = floorDepth(fmax(1.,pow(B,2)*16.));
         select.follow(request,getSampleRate());
         if (select.start) state[1] = state[0];
         if (select.promote) state[0] = state[1];
         double baseTrim=subTrim;
         auto extract = [&](Path& path, int subStages) {{
            double *subL = path.left, *subR = path.right;
            double subTrim = path.trim;
            for (int n=0; n<16; ++n) {{
                if (n>=subStages) {{
                    ++path.skipped[n];
                    if (quietL>2048) subL[n] = 0.;
                    if (quietR>2048) subR[n] = 0.;
                }} else {{
                    if (path.skipped[n]>=2048) subL[n]=subR[n]=0.;
                    path.skipped[n]=0;
                }}
            }}
            if (path.previous && subStages > path.previous) {{
                double gain = ldexp(1.0, path.previous - subStages);
                for (int i = 0; i < subStages; ++i) {{
                    subL[i] *= gain;
                    subR[i] *= gain;
                }}
            }}
            path.previous = subStages;
            {start}"
        ),
    )?;
    replace(name, source, "inputSampleL -= (subSampleL*16.0);", 1, "")?;
    replace(
        name,
        source,
        "inputSampleR -= (subSampleR*16.0);",
        1,
        "return std::array<double,2>{{subSampleL*16.,subSampleR*16.}};
         };
         auto blend = [&](Head& dest,double order) {
             int n=int(ceil(order));
             if(dest.high.previous!=n && dest.split) {
                 if(n<dest.high.previous) dest.high=dest.low;
                 dest.split=false;
             }
             double part=n-order;
             if(part>0. && !dest.split) dest.low=dest.high;
             dest.split=part>0.;
             if(request==order) {
                 dest.high.trim=dest.split?pow((A*0.3)+(pow(B,2)*0.2),n):baseTrim;
                 dest.low.trim=baseTrim;
             }
             auto result=extract(dest.high,n);
             if(dest.split) {
                auto lower=extract(dest.low,n-1);
                for(int c=0;c<2;++c) result[c]=result[c]*(1.-part)+lower[c]*part;
             }
             return result;
         };
         auto bass = blend(state[0],select.a);
         if (select.a != select.b) {
             auto next = blend(state[1],select.b);
             for (int i=0; i<2; ++i) bass[i] += (next[i]-bass[i])*select.mix;
         }
         inputSampleL -= bass[0];
         inputSampleR -= bass[1];",
    )
}
