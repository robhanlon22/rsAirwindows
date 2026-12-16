//! The comparison hosts keep the C++ delay arrays, write directions and
//! interpolation arithmetic. Each host renders one case in its own process.
use super::check_occurrences;
use std::io;

pub(super) type Correction = fn(&mut String) -> io::Result<()>;

pub(super) fn for_processor(name: &str) -> Option<Correction> {
    match name {
        "ChorusEnsemble" => Some(chorus_ensemble),
        "Disintegrate" => Some(disintegrate),
        "Golem" => Some(golem),
        "StereoEnsemble" => Some(stereo_ensemble),
        "TakeCare" => Some(take_care),
        "Wider" => Some(wider),
        _ => None,
    }
}

fn replace(name: &str, source: &mut String, old: &str, count: usize, new: &str) -> io::Result<()> {
    check_occurrences(name, source, old, count)?;
    *source = source.replace(old, new);
    Ok(())
}

fn golem(source: &mut String) -> io::Result<()> {
    for (old, new) in [
        ("p[count+2048] = p[count] = inputSampleL;", ""),
        ("p[count+2048] = p[count] = inputSampleR;", ""),
        (
            "inputSampleR = p[count+near]",
            "inputSampleR = right[count+near]",
        ),
        (
            "inputSampleR += p[count+far]",
            "inputSampleR += right[count+far]",
        ),
        (
            "if (offset > 0)",
            r"static double right[4099] = {};
        p[count+2048] = p[count] = inputSampleL;
        right[count+2048] = right[count] = inputSampleR;
        if (offset > 0)",
        ),
    ] {
        replace("Golem", source, old, 1, new)?;
    }
    Ok(())
}
fn wider(source: &mut String) -> io::Result<()> {
    replace(
        "Wider",
        source,
        "count -= 1;",
        1,
        "if (offset == 0) p[count+2048] = p[count] = side;
        count -= 1;",
    )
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
    // Keep twelve separate rings. Read the selected age in each complete
    // array before advancing its write head.
    for id in 'A'..='L' {
        let op = if "ACEGIK".contains(id) { "=" } else { "+=" };
        let old = format!(
            "one{id}--; if (one{id} < 0 || one{id} > maxdelay{id}) {{one{id} = maxdelay{id};}} temp {op} d{id}[one{id}];"
        );
        let new = format!(
            "const int len{id} = sizeof(d{id}) / sizeof(d{id}[0]);
            temp {op} d{id}[(one{id}+maxdelay{id}) % len{id}];
            if (--one{id} < 0) one{id} = len{id}-1;"
        );
        replace("StereoEnsemble", source, &old, 1, &new)?;
    }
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
        ("dBdly++;", 2, "if (dscBuf != 1) ++dBdly;"),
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
    Ok(())
}
