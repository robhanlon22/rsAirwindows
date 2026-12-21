//! Validate and apply the fork's corrections to generated comparison hosts.
//! The original checkout is always read-only.
mod amps;
mod angle;
mod automation;
mod bass_rates;
mod cabinets;
mod capture;
mod channel_rates;
mod chase;
mod clip_rates;
mod crush;
mod cut_fades;
mod cuts;
mod delay_menus;
mod delay_rates;
mod delays;
mod desk;
mod drive_rates;
mod dub;
mod durations;
mod dynamics;
mod dynamics_rates;
mod edits;
mod extra_rates;
mod filter_rates;
mod gain_rates;
mod grid;
mod host_mix;
mod levels;
mod listening;
mod modulation;
mod nonlinear_rates;
mod nonlinear_space;
mod poles;
mod precision;
mod quantization;
mod recovery;
mod reducer;
mod resonators;
mod retuning;
mod rooms;
mod shift;
mod stages;
mod startup;
#[cfg(test)]
mod tests;
mod x2;

use airwindows_validation::Profile;
use std::io;

// Preserve the full dry signal. Soften only the input to the amp or room.
const LIMIT_SEND: &str = r"
        if (fabs(inputSampleL) > 8.) inputSampleL = copysign(16. - 64./fabs(inputSampleL), inputSampleL);
        if (fabs(inputSampleR) > 8.) inputSampleR = copysign(16. - 64./fabs(inputSampleR), inputSampleR);
";

const MATRIX_REVERBS: &[&str] = &[
    "kAlienSpaceship",
    "kBeyond",
    "kCathedral4",
    "kCathedral5",
    "kCyberCity",
    "kGuitarHall2",
    "kRockstar",
    "kRockstar2",
    "kStation",
    "kWoodRoom",
    "VerbSixes",
    "VerbSevens",
];

fn source_changed(name: &str, detail: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("{name} source changed, {detail}"),
    )
}

pub(super) fn check_occurrences(
    name: &str,
    source: &str,
    marker: &str,
    count: usize,
) -> io::Result<()> {
    let found = source.matches(marker).count();
    if found != count {
        return Err(source_changed(
            name,
            &format!("expected {count} occurrences of {marker:?}, found {found}"),
        ));
    }
    Ok(())
}

fn replace(name: &str, source: &mut String, old: &str, count: usize, new: &str) -> io::Result<()> {
    check_occurrences(name, source, old, count)?;
    *source = source.replace(old, new);
    Ok(())
}

fn unique_offset(name: &str, source: &str, marker: &str) -> io::Result<usize> {
    let mut matches = source.match_indices(marker);
    match (matches.next(), matches.next()) {
        (Some((offset, _)), None) => Ok(offset),
        _ => Err(source_changed(name, &format!("expected one {marker:?}"))),
    }
}

// These pinned blocks contain nested braces and line comments. Reject a
// changed block count or missing closing brace before writing the fixture.
fn blocks(
    name: &str,
    source: &mut String,
    header: &str,
    count: usize,
    mut edit: impl FnMut(usize, &str) -> io::Result<String>,
) -> io::Result<()> {
    check_occurrences(name, source, header, count)?;
    let mut cursor = 0;
    for index in 0..count {
        let start = cursor
            + source[cursor..]
                .find(header)
                .ok_or_else(|| source_changed(name, header))?;
        let begin = start + header.len();
        let mut nesting = 1;
        let mut offset = begin;
        let mut end = None;
        'lines: for line in source[begin..].split_inclusive('\n') {
            let code = line.split_once("//").map_or(line, |(code, _)| code);
            for (i, ch) in code.char_indices() {
                match ch {
                    '{' => nesting += 1,
                    '}' => nesting -= 1,
                    _ => continue,
                }
                if nesting == 0 {
                    end = Some(offset + i);
                    break 'lines;
                }
            }
            offset += line.len();
        }
        let end = end.ok_or_else(|| source_changed(name, "unclosed block"))?;
        let replacement = edit(index, &source[begin..end])?;
        source.replace_range(start..=end, &replacement);
        cursor = start + replacement.len();
    }
    Ok(())
}

fn correct_cabinet_bass(name: &str, source: &mut String) -> io::Result<()> {
    for path in ["HeadBump", "HalfHeadBump"] {
        for lane in ["AL", "AR", "BL", "BR"] {
            let x = format!("iir{path}{lane}");
            let positive = format!("if ({x} > 0) {x} -= dcblock;");
            let negative = format!("if ({x} < 0) {x} += dcblock;");
            let update = format!("{x} -= fmax(-dcblock, fmin(dcblock, {x}*0.5));");
            replace(name, source, &positive, 1, &update)?;
            replace(
                name,
                source,
                &negative,
                1,
                &format!("if (fabs({x}) < 1.18e-23) {x}=0.0;"),
            )?;
        }
    }
    Ok(())
}

// The reference reads the mirrored C++ history directly, before either
// side records the current sample. The existing loop handles the discharge.
fn resize_envelope(name: &str, source: &mut String) -> io::Result<()> {
    let span = match name {
        "Cabs" => 10,
        "BussColors4" => 44,
        "PowerSag" => 4000,
        "Desk4" => 4900,
        "TransDesk" => 9,
        "TubeDesk" => 2450,
        _ => return Ok(()),
    };
    let supply = matches!(name, "PowerSag" | "Desk4" | "TransDesk" | "TubeDesk");
    if supply {
        for ch in ["L", "R"] {
            let retire = format!("control{ch} -= (d{ch}[gcount+offsetA] / offsetA);");
            replace(name, source, &retire, 1, &format!("if (!resized) {retire}"))?;
        }
    }
    let last = if supply { "offsetA-1" } else { "offsetA" };
    let marker = format!("dL[gcount+{span}] = dL[gcount] =");
    let update = format!(
        r"const bool resized = offsetA != previousWindow && previousWindow != 0;
    if (resized) {{
        auto total = [&](const double* history, int size) {{
            double sum = 0.0;
            for (int i=1; i<=size; ++i) sum += history[gcount+i];
            return sum;
        }};
        controlL += total(dL,{last})/offsetA - total(dL,previousWindow)/previousWindow;
        controlR += total(dR,{last})/offsetA - total(dR,previousWindow)/previousWindow;
    }}
    previousWindow = offsetA;
    {marker}"
    );
    replace(name, source, &marker, 1, &update)
}

fn correct_filters(name: &str, source: &mut String) -> io::Result<()> {
    // The drive models taper the release into their closed cutoff.
    // The cascades retain a small floor and use alternating banks.
    let poles: &[&str] = match name {
        "Dirt" | "Edge" => &[""],
        "Highpass2" | "Lowpass2" => &["A", "B", "C", "D", "E", "F", "G", "H"],
        _ => &[],
    };
    for pole in poles {
        for channel in ['L', 'R'] {
            let state = format!("iirSample{pole}{channel}");
            let marker = format!("{state} = ({state} *");
            check_occurrences(name, source, &marker, 1)?;
            let correction = if pole.is_empty() {
                format!(
                    "if(iirAmount<2.e-5) {{
                    const double d=1.-iirAmount/2.e-5;
                    {state}=fabs({state})<1.e-30 ? 0. : {state}*(1.-d*d/128.);
                }}
                {marker}"
                )
            } else {
                format!(
                    "{state} = iirAmount == 0.0 || offset{channel} <= 0.0000001 ? (fabs({state}) < 1e-30 ? 0.0 : {state} * (127.0 / 128.0)) : ({state} *"
                )
            };
            *source = source.replace(&marker, &correction);
        }
    }
    if name == "XLowpass" {
        // Five sections on each channel in this precision path.
        let drive = "outSample *= clipFactor;";
        check_occurrences(name, source, drive, 10)?;
        *source = source.replace(
            drive,
            "outSample *= clipFactor; if (fabs(outSample) < 1.18e-23) outSample = 0.0;",
        );
        for (lane, slot) in [('L', 9), ('R', 13)] {
            let write = format!("[{slot}] = sin(outSample);");
            check_occurrences(name, source, &write, 5)?;
            *source = source.replace(
                &write,
                &format!("[{slot}] = sin(outSample) * feedback{lane};"),
            );
        }
    }
    Ok(())
}

/// Work on isolated method bodies. A second match in one precision must
/// never mask an absent match in the other. Publish only a complete edit.
fn vst_methods<'a>(name: &str, source: &'a str) -> io::Result<(&'a str, &'a str, &'a str)> {
    let single = unique_offset(name, source, &format!("{name}::processReplacing("))?;
    let double = unique_offset(name, source, &format!("{name}::processDoubleReplacing("))?;
    if double <= single {
        return Err(source_changed(name, "processing methods are out of order"));
    }
    Ok((
        &source[..single],
        &source[single..double],
        &source[double..],
    ))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Path {
    Single,
    Double,
    AudioUnit,
}

fn apply_path(name: &str, source: &mut String, path: Path) -> io::Result<()> {
    if name == "BassAmp" && path == Path::Double {
        // Only the double path omits the half-weight for both neighbours
        // of each of the three phases of the head and sub resonators.
        for channel in ["Liir", "Riir"] {
            let marker = format!("(randy * {channel}");
            check_occurrences(name, source, &marker, 12)?;
            *source = source.replace(&marker, &format!("(randy * 0.5 * {channel}"));
        }
    }
    if name == "X2Buss" {
        standalone_input(source, path)?;
    }
    if name == "PocketVerbs" {
        preserve_unchanged_delays(source)?;
        // Shift Z's oldest tap in all six modes. The original updates
        // it in only three, but Zarathu can read it immediately.
        for channel in ['L', 'R'] {
            let oldest = format!("dZ{channel}[3] = dZ{channel}[2];");
            let shift = format!("dZ{channel}[2] = dZ{channel}[1];");
            replace(name, source, &oldest, 3, "")?;
            replace(name, source, &shift, 6, &format!("{oldest} {shift}"))?;
        }
    }
    if name == "BrassRider" {
        for &(marker, replacement) in edits::BRASS_WINDOWS {
            check_occurrences(name, source, marker, 2)?;
            *source = source.replace(marker, replacement);
        }
    }
    if MATRIX_REVERBS.contains(&name) {
        repair_matrix_stage(name, source)?;
    }
    if matches!(name, "ConsoleR" | "ConsoleRMono") {
        limit_console_correction(name, source)?;
    }
    if console5_servo(name) {
        limit_servo(name, source)?;
    }
    listening::apply(name, source)?;
    dub::apply(name, source)?;
    dynamics::apply(name, source)?;
    chase::apply(name, source)?;
    crush::apply(name, source)?;
    x2::apply(name, source)?;
    cuts::apply(name, source)?;
    if name == "NonlinearSpace" {
        nonlinear_space::apply(source)?;
    }
    if let Some(filter) = retuning::filter(name) {
        filter.apply(name, source)?;
    }
    if let Some(delays) = levels::delays(name) {
        delays.apply(name, source)?;
    }
    if modulation::applies(name) {
        modulation::apply(name, source)?;
        shift::apply(name, source)?;
    }
    if let Some(mix) = host_mix::for_processor(name) {
        mix.apply(name, source, path)?;
    }
    if let Some(correct) = delays::for_processor(name) {
        correct(source)?;
    }
    amps::apply(name, source)?;
    startup::apply(name, source)?;
    if name == "Cabs" {
        correct_cabinet_bass(name, source)?;
    }
    resize_envelope(name, source)?;
    if desk::applies(name) {
        desk::apply(name, source)?;
    }
    correct_filters(name, source)?;
    for &(old, new) in edits::for_processor(name) {
        replace(name, source, old, 1, new)?;
    }
    automation::apply(name, source)?;
    capture::apply(name, source)?;
    stages::apply(name, source)?;
    angle::apply(name, source)?;
    grid::apply(name, source)?;
    filter_rates::apply(name, source)?;
    clip_rates::apply(name, source)?;
    delay_menus::apply(name, source)?;
    durations::apply(name, source)?;
    cabinets::apply(name, source)?;
    delay_rates::apply(name, source)?;
    poles::apply(name, source)?;
    extra_rates::apply(name, source)?;
    cut_fades::apply(name, source)?;
    recovery::apply(name, source)?;
    if matches!(name, "Chorus" | "ChorusEnsemble" | "Ensemble") {
        modulation::chorus(name, source)?;
    }
    if name == "PitchNasty" {
        shift::grain(source)?;
    }
    if matches!(name, "Air2" | "Energy2") {
        resonators::apply(name, source)?;
    }
    rooms::apply(name, source)?;
    gain_rates::apply(name, source)?;
    drive_rates::apply(name, source)?;
    nonlinear_rates::apply(name, source)?;
    dynamics_rates::apply(name, source)?;
    channel_rates::apply(name, source)?;
    bass_rates::apply(name, source)?;
    quantization::apply(name, source)
}

// The AU and single-precision VST accept a normal mix. The double
// method alone has an extra ConsoleX2 decode before the first EQ band.
fn standalone_input(source: &mut String, path: Path) -> io::Result<()> {
    let name = "X2Buss";
    for lane in ["inputSampleL", "inputSampleR"] {
        for line in [
            format!("if ({lane} > 1.0) {lane} = 1.0;"),
            format!(
                "else if ({lane} > 0.0) {lane} = -expm1((log1p(-{lane}) * 0.6180339887498949));"
            ),
            format!("if ({lane} < -1.0) {lane} = -1.0;"),
            format!("else if ({lane} < 0.0) {lane} = expm1((log1p({lane}) * 0.6180339887498949));"),
        ] {
            check_occurrences(name, source, &line, usize::from(path == Path::Double))?;
            if path == Path::Double {
                *source = source.replacen(&line, "", 1);
            }
        }
    }
    Ok(())
}

fn console5_servo(name: &str) -> bool {
    matches!(name, "Console5Channel" | "Console5Buss" | "Console5DarkCh")
}

fn limit_servo(name: &str, source: &mut String) -> io::Result<()> {
    let role = if name == "Console5Buss" {
        "Buss"
    } else {
        "Channel"
    };
    for ch in ['L', 'R'] {
        let state = format!("iirCorrect{ch}");
        let stored = format!("lastFX{role}{ch}");
        let error = format!("inputSample{ch} - difference{ch}");
        replace(
            name,
            source,
            &format!("{state} += {error};"),
            1,
            &format!(
                r"{{
                const double limit = 0.005 / 5e-7;
                const double step = {state} + ({error})*(44100./getSampleRate());
                if (fabs(step) <= limit) {state} = step;
                else {state} = std::clamp({state}, -limit, limit);
            }}"
            ),
        )?;
        let update = format!("{stored} *= (1.0 - (nearZero{ch} * bassTrim));");
        replace(
            name,
            source,
            &update,
            1,
            &format!(
                r"{update}
            if (fabs(lastSample{role}{ch}) >= 0x1p-23) quiet{ch} = 0;
            else if (quiet{ch} < unsigned(2048.*getSampleRate()/44100.)) ++quiet{ch};
            else {{
                const double retain=pow(127./128.,44100./getSampleRate());
                {state}*=retain;{stored}*=retain;
                if(fabs({state})<1.18e-23){state}=0.;
                if(fabs({stored})<1.18e-23){stored}=0.;
            }}"
            ),
        )?;
    }
    Ok(())
}

// A full-level first block can reach the existing post-EQ headroom guard.
// Both bus decoding and channel encoding write the same derivative history.
fn limit_console_correction(name: &str, source: &mut String) -> io::Result<()> {
    // A host block is not a physical detector window. Measure the input
    // before decoding on every tick, including the reference-rate path.
    let mono = name == "ConsoleRMono";
    let channels = if mono { "L" } else { "LR" };
    let peak = if mono {
        "fabs(inputSampleL)"
    } else {
        "fmax(fabs(inputSampleL),fabs(inputSampleR))"
    };
    let marker = if mono {
        "inputSampleL = fpdL * 1.18e-17;"
    } else {
        "inputSampleR = fpdR * 1.18e-17;"
    };
    replace(
        name,
        source,
        marker,
        1,
        &format!("{marker} highestSample={peak};"),
    )?;
    for channel in channels.chars() {
        let history = format!("bip[bip_dv{channel}A]");
        let delta = format!("dry{channel} - inputSample{channel}");
        let assignment = format!("{history} = {delta};");
        check_occurrences(name, source, &assignment, 2)?;
        *source = source.replace(
            &assignment,
            &format!("{history} = std::clamp({delta}, -1.0, 1.0);"),
        );
    }
    Ok(())
}

// The C++ host still explicitly clears the samples already read when the
// selected delay changes. Each channel has its own switch statement.
fn preserve_unchanged_delays(source: &mut String) -> io::Result<()> {
    for stage in 'A'..='Z' {
        let limit = format!("if (delay{stage} > maxdelay{stage}) delay{stage} = maxdelay{stage};");
        check_occurrences("PocketVerbs", source, &limit, 2)?;
        for channel in ['L', 'R'] {
            let clear =
                format!("{limit} //insanitycheck\n\t\t\t\tfor(count = alp{stage}{channel};");
            check_occurrences("PocketVerbs", source, &clear, 1)?;
        }
        let guarded = format!("{limit} if (delay{stage} == previousDelay) break;");
        *source = source.replace(&limit, &guarded);
    }
    Ok(())
}

fn repair_matrix_stage(name: &str, source: &mut String) -> io::Result<()> {
    // Restrict edits to the fifth right channel stage. The preceding
    // stage also advances ZB, and its cursor must remain untouched.
    let write = "a6ZAR[c6ZAR] =";
    let start = unique_offset(name, source, write)? + write.len();
    let after = &source[start..];
    let (stage, _) = after
        .split_once("a6ZAR[c6ZAR-")
        .ok_or_else(|| source_changed(name, "missing ZA delay read"))?;
    check_occurrences(name, stage, "c6ZBR++", 1)?;
    check_occurrences(name, stage, "d6ZB", 1)?;
    let fixed = stage.replace("c6ZBR", "c6ZAR").replace("d6ZB", "d6ZA");
    source.replace_range(start..start + stage.len(), &fixed);
    Ok(())
}

pub(super) fn apply_corrections(name: &str, source: &mut String) -> io::Result<()> {
    let (prefix, single, double) = vst_methods(name, source)?;
    let mut single = single.to_owned();
    let mut double = double.to_owned();
    precision::apply(name, &mut single, &mut double)?;
    apply_path(name, &mut single, Path::Single)?;
    apply_path(name, &mut double, Path::Double)?;
    *source = [prefix, &single, &double].concat();
    Ok(())
}

pub(super) fn correct_au(name: &str, source: &mut String) -> io::Result<()> {
    apply_path(name, source, Path::AudioUnit)
}

pub(super) fn needs_correction(name: &str, profile: Profile) -> bool {
    !profile.upstream
        && (matches!(
            name,
            "DubSub"
                | "DubCenter"
                | "BassKit"
                | "VerbThic"
                | "VerbTiny"
                | "Cans"
                | "CansAW"
                | "WoodenBox"
                | "WoodenChest"
        ) || console5_servo(name)
            || gain_rates::applies(name)
            || extra_rates::applies(name)
            || grid::applies(name)
            || delay_rates::applies(name)
            || durations::applies(name)
            || desk::applies(name)
            || automation::applies(name)
            || capture::applies(name)
            || stages::applies(name)
            || cut_fades::applies(name)
            || poles::applies(name)
            || dynamics::applies(name)
            || drive_rates::applies(name)
            || nonlinear_rates::applies(name)
            || dynamics_rates::applies(name)
            || channel_rates::applies(name)
            || bass_rates::applies(name)
            || recovery::applies(name)
            || listening::applies(name)
            || modulation::applies(name)
            || host_mix::for_processor(name).is_some()
            || precision::applies(name)
            || quantization::applies(name)
            || chase::applies(name)
            || clip_rates::applies(name)
            || delay_menus::applies(name)
            || crush::applies(name)
            || x2::applies(name)
            || cuts::filter(name).is_some()
            || retuning::filter(name).is_some()
            || levels::delays(name).is_some()
            || delays::for_processor(name).is_some()
            || startup::controls(name).is_some()
            || startup::block_ramp(name)
            || edits::for_processor(name).next().is_some()
            || MATRIX_REVERBS.contains(&name))
}

/// The original dithers can convert an unbounded digit to int. Limit the
/// conversion in both profiles, checking every precision independently.
pub(super) fn clamp_digits(name: &str, source: &mut String) -> io::Result<()> {
    let (prefix, single, double) = vst_methods(name, source)?;
    let count = if name == "Ditherbox" { 8 } else { 4 };
    let digit = "floor(benfordize)";
    check_occurrences(name, prefix, digit, 0)?;
    check_occurrences(name, single, digit, count)?;
    check_occurrences(name, double, digit, count)?;
    *source = source.replace(
        digit,
        "std::clamp<double>(floor(benfordize), INT32_MIN, INT32_MAX)",
    );
    Ok(())
}

/// Override only the declarations whose storage the test host must change.
pub(super) fn header_edit(name: &str, profile: Profile) -> Option<(&'static str, &'static str)> {
    match name {
        // The original uses 13 columns by default and up to 16 at maximum drive.
        // Prevent out-of-bounds writes even in the unmodified profile.
        "PunchyGuitar" => Some(("bip[bip_total][12]", "bip[bip_total][16]")),
        // Half a second can span 44,100 internal frames just below
        // the first rate subdivision. Size both hosts for that case.
        "kPlateA" | "kPlateB" | "kPlateC" | "kPlateD" => {
            Some(("const int predelay = 24010;", "const int predelay = 44100;"))
        }
        // Match the 64-bit long double storage on Apple Silicon. The
        // corresponding local variables are handled in the generator.
        "Mastering" => Some((
            "long double lastSinewL;\n\tlong double lastSinewR;",
            "double lastSinewL;\n\tdouble lastSinewR;",
        )),
        "MasteringMono" => Some(("long double lastSinewL;", "double lastSinewL;")),
        _ if profile.upstream => None,
        "LRFlipTimer" | "MSFlipTimer" => Some((
            "uint32_t tick;",
            "double tick = 0.0, interval = 0.0, age = 0.0; bool reversed = false;",
        )),
        "Surge" | "SurgeTide" | "SurgeMono" | "SurgeTideMono" => {
            Some(("double chaseA;", "double chaseA; AnalysisClock detector;"))
        }
        "BrassRider" => Some(("double clamp;", "double clamp; AnalysisClock detector;")),
        "Donut" => Some((
            "uint32_t fpdL;",
            "uint32_t fpdL; bool controlsReady = false;",
        )),
        "Chorus" | "ChorusEnsemble" => Some((
            "const static int totalsamples = 16386;",
            "const static int totalsamples = 72004;",
        )),
        "CrunchCoat" => Some((
            "double cycle;",
            "double cycle; double roomFade = -1.; int idleFrames = 0;",
        )),
        "Compresaturator" => Some((
            "int dCount;",
            "int dCount; int idleL=0,idleR=0,filledL=0,filledR=0,softL=0,softR=0;",
        )),
        "BigAmp" | "MidAmp" | "LilAmp" | "FireAmp" | "LeadAmp" => Some((
            "double iirSampleAL;",
            "double iirSampleAL; unsigned quietL = 0, quietR = 0;",
        )),
        "Logical4" => Some((
            "int gcount;",
            "int gcount; unsigned quietL=0,quietR=0; unsigned idle[2][2]={},missed[2][2]={};",
        )),
        "Dynamics" => Some((
            "int ZeroCrossL;",
            "int ZeroCrossL; unsigned quietL=0,quietR=0;",
        )),
        "DynamicsMono" => Some(("int ZeroCross;", "int ZeroCross; unsigned quiet=0;")),
        "curvemono" => Some(("double gain;", "double gain; GainRecovery recoverGain;")),
        "SoftClock" | "SoftClock2" | "SoftClock3" => Some((
            "double barPos;",
            "double barPos; double previousUnits = 1.0;",
        )),
        "BrightAmbience2" => Some((
            "double feedbackA;",
            "double feedbackA; double previousScale = 0.;",
        )),
        "Channel8" | "Channel9" | "ChannelX" => Some((
            "uint32_t fpdL;",
            "uint32_t fpdL; double slewPeakL = 0., slewPeakR = 0.;",
        )),
        "C5RawChannel" | "C5RawBuss" => Some((
            "uint32_t fpdL;",
            "uint32_t fpdL; unsigned quietL = 0, quietR = 0;",
        )),
        "Console5Channel" | "Console5Buss" | "Console5DarkCh" => Some((
            "double iirCorrectL;",
            "double iirCorrectL; unsigned quietL = 0, quietR = 0;",
        )),
        "Dark" | "Beam" => Some((
            "float lastSampleL[100];",
            "float lastSampleL[100]; unsigned idleL = 0, idleR = 0; float previousScale = 0.f;",
        )),
        "Aura" => Some((
            "double previousVelocityL;",
            "double previousVelocityL; double priorFeedback = 0; unsigned quietL = 0, quietR = 0;",
        )),
        "Cabs" | "BussColors4" | "PowerSag" | "Desk4" | "TransDesk" | "TubeDesk" => {
            Some(("int gcount;", "int gcount; int previousWindow = 0;"))
        }
        "Dynamics3" | "Dynamics3Mono" | "Dynamics4" | "Dynamics4Mono" => Some((
            "double bezComp[bez_total];",
            "double bezComp[bez_total]; bool detectorReady = false;",
        )),
        "SampleDelay" => Some((
            "double pL[16386];\n\tdouble pR[16386];",
            "double pL[19643] = {}, pR[19643] = {};",
        )),
        "SampleUndelay" => Some((
            "double p[16386];",
            "double p[19646]; SettingFade taps; GainRamp fractionChange,phaseChange;",
        )),
        "ADClip8" => Some((
            "double lastSampleL[8];",
            r"double lastSampleL[8];
            struct Controls { int mode, stages; double gain, ceiling, overL, overR; };",
        )),
        "Pop2" => Some((
            "double lastSampleL;",
            "double lastSampleL; double pendingL[5]={},pendingR[5]={};unsigned dryIndex=0;",
        )),
        "RawGlitters" | "RawTimbers" | "DitherMeDiskers" | "DitherMeTimbers" => Some((
            "double lastSampleL;",
            "double lastSampleL; CodeNeighbors tapL, tapR;",
        )),
        "StudioTan" => Some((
            "double lastSampleL;",
            "double lastSampleL; CodeNeighbors tapL, tapR; int lastMode = -1;",
        )),
        "Ditherbox" => Some((
            "double lastSampleL;",
            "double lastSampleL; double priorL = 0, priorR = 0, envelopeL = 0, envelopeR = 0; int lastMode = -1;",
        )),
        "Monitoring" | "Monitoring2" | "Monitoring3" => Some((
            "int ax, bx, cx, dx;",
            "int ax, bx, cx, dx; int lastMode = -1;",
        )),
        // Initialize each instance once so its filters survive block boundaries.
        "Shape" | "PurestWarm2" => {
            Some(("double fixA[fix_total];", "double fixA[fix_total] = {};"))
        }
        "AngleFilter" => Some((
            "uint32_t fpdL;",
            "uint32_t fpdL; bool controlsReady = false; unsigned idle[32] = {}, silenceL = 0, silenceR = 0;",
        )),
        "ConsoleX3" | "ConsoleX3Mono" => Some((
            "bool hBypass;",
            "bool hBypass; unsigned idleH[28] = {}, idleL[28] = {}; bool controlsReady = false; unsigned silenceL = 0, silenceR = 0;",
        )),
        _ if chase::applies(name) => Some((
            "uint32_t fpdL;",
            "uint32_t fpdL; bool chaseReady = false; double controlWeights[3] = {};",
        )),
        _ if startup::mono_ramp(name) => {
            Some(("uint32_t fpd;", "uint32_t fpd; bool controlsReady = false;"))
        }
        _ if startup::block_ramp(name) => Some((
            "uint32_t fpdL;",
            "uint32_t fpdL; bool controlsReady = false;",
        )),
        // Keep history on the kernel. In particular the mono AU creates
        // two instances that cannot share one local static variable.
        "PurestConsole4Mono" => Some((
            "double bezier[bezier_total];",
            "double bezier[bezier_total]; bool controlsReady = false; TimedCompensation lossL;",
        )),
        "PurestConsole4" | "Spiral3" | "TapeHack3" | "Weave" => Some((
            "double bezier[bezier_total];",
            "double bezier[bezier_total]; bool controlsReady = false; TimedCompensation lossL, lossR;",
        )),
        "PurestWarm3" => Some((
            "double bip[bip_total];",
            "double bip[bip_total]; TimedCompensation lossL, lossR;",
        )),
        _ if startup::controls(name).is_some() => Some((
            "double bezier[bezier_total];",
            "double bezier[bezier_total]; bool controlsReady = false;",
        )),
        "PocketVerbs" => Some(("int countdown;", "int countdown; int pendingStages = 0;")),
        "NonlinearSpace" => Some((
            "double nonlin;",
            "double nonlin; double lastEnergy = 0.0; int energyFrames = 0;",
        )),
        "kCosmos" => Some((
            "double feedbackAL;",
            "double feedbackAL; double feedbackSum = 0.0;",
        )),
        // Mirrored writes need twice the ring length, including the full pitch sweep.
        "StarChild" | "StarChild2" => Some(("double d[45102];", "double d[65536] = {};")),
        _ => None,
    }
}
