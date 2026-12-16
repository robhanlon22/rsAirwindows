//! Build the original C++ processors in isolated, test-only host processes.
#![forbid(unsafe_code)]

mod profile;

use clap::Parser;
use profile::{Profile, path_error};
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;

/// Compile and run the original C++ processors to generate reference audio.
#[derive(Debug, Parser)]
#[command(name = "make-reference")]
struct MakeReference {
    #[command(flatten)]
    profile: Profile,
    /// Path to a trusted Airwindows checkout.
    #[arg(value_name = "CHECKOUT")]
    root: PathBuf,
}

const RATES: [u32; 3] = [44_100, 48_000, 96_000];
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

fn write_signals(path: &Path, prefix: &str, tail_blocks: usize, fixed: &[f32]) -> io::Result<()> {
    let mut blocks = vec![1_u32, 7, 32, 173, 512, 257, 409, 1024, 2048];
    blocks.extend(std::iter::repeat_n(2048, tail_blocks));
    let rates = u32::try_from(RATES.len()).map_err(io::Error::other)?;
    let block_count = u32::try_from(blocks.len()).map_err(io::Error::other)?;
    for (case, rate) in RATES.into_iter().enumerate() {
        let signal = path.join(format!("{prefix}_{case}.dat"));
        let file = File::create(&signal).map_err(path_error(&signal))?;
        let mut writer = BufWriter::new(file);
        writer.write_all(&rates.to_le_bytes())?;
        writer.write_all(&rate.to_le_bytes())?;
        writer.write_all(&block_count.to_le_bytes())?;
        let mut sample = 0;
        // The automated parameter sequence repeats every 32 blocks.
        for (block, &frames) in (0_u16..32).cycle().zip(&blocks) {
            writer.write_all(&frames.to_le_bytes())?;
            for p in 0_u16..64 {
                let value = match case {
                    0 => -1.0, // Tell the reference host to keep constructor defaults.
                    1 => fixed
                        .get(usize::from(p))
                        .copied()
                        .unwrap_or_else(|| 0.13 + f32::from((p * 17 + 5) % 31) * 0.024),
                    _ => 0.18 + f32::from((p * 29 + block * 7) % 32) * 0.02,
                };
                writer.write_all(&value.to_le_bytes())?;
            }
            for channel in [0, 1] {
                for i in sample..sample + frames {
                    let t = f64::from(i) / f64::from(rate);
                    let phase = std::f64::consts::TAU * t;
                    let x: f64 = match (i, channel) {
                        (0, 0) => 1.13,
                        (3, 1) => -0.87,
                        (0..=7 | 3200.., _) => 0.0,
                        (_, 0) => 0.69 * (phase * 997.).sin() + 0.1 * (phase * 11023.).cos(),
                        _ => 0.49 * (phase * 137.).cos() - 0.2 * (phase * 7843.).sin(),
                    };
                    writer.write_all(&x.to_le_bytes())?;
                }
            }
            sample += frames;
        }
        writer.flush()?;
    }
    Ok(())
}

// Deliberate behavioral deviations. The --upstream profile skips these edits.
fn corrections(name: &str) -> &'static [(&'static str, &'static str)] {
    // Only NJAD rescales the sample immediately after bounding noise shaping.
    const NJAD_LEFT: (&str, &str) = (
        "noiseShapingL = -fabs(inputSampleL);\n\t\t\t\tinputSampleL /= 8388608.0;",
        "noiseShapingL = -fabs(inputSampleL);\n\t\t\t\tinputSampleL = outputSample / 8388608.0;",
    );
    // A reference process renders a single instance at a single precision.
    // Keep the raw signal separate from the upstream denormal protection.
    const TEXTURE_RELEASE: (&str, &str) = (
        "double inputSampleR = *in2;",
        r"double inputSampleR = *in2;
        const auto release = [](int channel, double signal, double& filtered, double& previous) {
            static bool silent[2] = {};
            const bool quiet = fabs(signal) < 1.18e-23;
            const bool decay = silent[channel] && quiet;
            silent[channel] = quiet;
            if (decay) {
                filtered = fabs(filtered) < 1e-30 ? 0.0 : filtered * (127.0 / 128.0);
                previous = fabs(previous) < 1e-30 ? 0.0 : previous * (127.0 / 128.0);
            }
            return decay;
        };",
    );
    const QUIET_LEFT: (&str, &str) = ("inputSampleL = fpdL * 1.18e-17;", "inputSampleL = 0.0;");
    const QUIET_RIGHT: (&str, &str) = ("inputSampleR = fpdR * 1.18e-17;", "inputSampleR = 0.0;");
    match name {
        "Dirt" | "Edge" => &[(
            "if (iirAmount < 0.00000001)",
            "if (iirAmount > 0.0 && iirAmount < 0.00000001)",
        )],
        "Highpass2" | "Lowpass2" => &[(
            "if (iirAmount < 0.0000001)",
            "if (iirAmount > 0.0 && iirAmount < 0.0000001)",
        )],
        "DeRez" | "DeRez2" => &[
            ("inputSampleL = fpdL * 1.18e-17;", "inputSampleL = *in1;"),
            ("inputSampleR = fpdR * 1.18e-17;", "inputSampleR = *in2;"),
        ],
        "XLowpass" => &[
            QUIET_LEFT,
            QUIET_RIGHT,
            (
                "double drySampleR = inputSampleR;",
                r"double drySampleR = inputSampleR;
        // This test process has one instance and one precision.
        static unsigned silent[2]{};
        auto feedback = [&](int channel, double input) {
            unsigned& frames = silent[channel];
            frames = input == 0.0 ? std::min(frames + 1, 2304u) : 0;
            const double fade = std::max(0.0, (double(frames) - 2048.0) / 256.0);
            return 1.0 - fade * (1.0 - 1.0 / clipFactor);
        };
        const double feedbackL = feedback(0, drySampleL);
        const double feedbackR = feedback(1, drySampleR);",
            ),
        ],
        "Creature" => &[
            QUIET_LEFT,
            QUIET_RIGHT,
            (
                "slewL[x] = inputSampleL*0.5;",
                "slewL[x] = fabs(inputSampleL*0.5) < 1.18e-23 ? 0.0 : inputSampleL*0.5;",
            ),
            (
                "slewR[x] = inputSampleR*0.5;",
                "slewR[x] = fabs(inputSampleR*0.5) < 1.18e-23 ? 0.0 : inputSampleR*0.5;",
            ),
        ],
        "ChimeyGuitar2" | "PointyDeluxe" | "PointyDeluxe2" | "PunchyDeluxe" | "PunchyDeluxe2" => &[
            (
                "inputSampleL = fpdL * 1.18e-17;",
                "inputSampleL = fpdL * 1.18e-37;",
            ),
            (
                "inputSampleR = fpdR * 1.18e-17;",
                "inputSampleR = fpdR * 1.18e-37;",
            ),
        ],
        "Distance2" => &[
            QUIET_LEFT,
            QUIET_RIGHT,
            (
                "lastSampleL = inputSampleL;",
                "if (fabs(inputSampleL) < 1.18e-23) inputSampleL = 0.0; lastSampleL = inputSampleL;",
            ),
            (
                "lastSampleR = inputSampleR;",
                "if (fabs(inputSampleR) < 1.18e-23) inputSampleR = 0.0; lastSampleR = inputSampleR;",
            ),
            (
                "if (wet !=1.0) {",
                r"static double zeroOlder = 0.0, zeroPrevious = 0.0;
                const double bias = (offsetScale - zeroPrevious) * offsetScale;
                const double driven = bias * wet * softslew;
                const double limited = std::clamp(driven, -thresholdA, thresholdA);
                const double corrected = limited * levelcorrect / softslew - bias;
                const double third = (corrected + zeroOlder * thirdfilter) / (thirdfilter + 1.0);
                zeroOlder = zeroPrevious;
                zeroPrevious = (third + zeroPrevious * secondfilter) / (secondfilter + 1.0);
                if (fabs(zeroPrevious) < 1.18e-23) zeroPrevious = 0.0;
                inputSampleL -= zeroPrevious * levelcorrect;
                inputSampleR -= zeroPrevious * levelcorrect;
                if (wet !=1.0) {",
            ),
        ],
        "Texturize" => &[
            TEXTURE_RELEASE,
            (
                "iirSampleL = (iirSampleL",
                "if (!release(0, *in1, iirSampleL, noiseCL)) { iirSampleL = (iirSampleL",
            ),
            ("noiseCL = noiseBL;", "noiseCL = noiseBL; }"),
            (
                "iirSampleR = (iirSampleR",
                "if (!release(1, *in2, iirSampleR, noiseCR)) { iirSampleR = (iirSampleR",
            ),
            ("noiseCR = noiseBR;", "noiseCR = noiseBR; }"),
        ],
        "TexturizeMS" => &[
            TEXTURE_RELEASE,
            (
                "iirSampleM = (iirSampleM",
                "if (!release(0, double(*in1)+*in2, iirSampleM, noiseCM)) { iirSampleM = (iirSampleM",
            ),
            ("noiseCM = noiseBM;", "noiseCM = noiseBM; }"),
            (
                "iirSampleS = (iirSampleS",
                "if (!release(1, double(*in1)-*in2, iirSampleS, noiseCS)) { iirSampleS = (iirSampleS",
            ),
            ("noiseCS = noiseBS;", "noiseCS = noiseBS; }"),
        ],
        "AverMatrix" => &[
            (
                "if (xLimit > 9) xLimit = 9;",
                "if (xLimit > 10) xLimit = 10;",
            ),
            (
                "int x = xLimit; x >= 0",
                "int x = std::min(9, xLimit); x >= 0",
            ),
            ("drySampleL * (1.0-wet)", "drySampleL * dry"),
            ("drySampleR * (1.0-wet)", "drySampleR * dry"),
        ],
        "Cabs" => &[
            (
                "bL[82] = bL[81];",
                "for (int i = 87; i > 82; --i) bL[i] = bL[i-1]; bL[82] = bL[81];",
            ),
            (
                "bR[82] = bR[81];",
                "for (int i = 87; i > 82; --i) bR[i] = bR[i-1]; bR[82] = bR[81];",
            ),
        ],
        "Ultralight3" => &[
            ("if (bypassVerb) inputSampleL = inputSampleR = oQ;", ""),
            (
                "//dry/wet is not part of the game engine reverb node",
                "if (bypassVerb) inputSampleL = inputSampleR = oQ;",
            ),
        ],
        "Slew4" => &[
            (
                "double depthTrim = depthAmt - (double)z;",
                "double depthTrim = depthAmt - (double)z; const double leftDepth = depthTrim;",
            ),
            (
                "(inputSampleL*(1.0-depthTrim))+(remainderSampleL*depthTrim)",
                "(inputSampleL*(1.0-leftDepth))+(remainderSampleL*leftDepth)",
            ),
        ],
        "Mastering" | "Mastering2" => &[
            ("switch (dither)", "switch (dither + 1)"),
            NJAD_LEFT,
            (
                "noiseShapingR = -fabs(inputSampleR);\n\t\t\t\tinputSampleR /= 8388608.0;",
                "noiseShapingR = -fabs(inputSampleR);\n\t\t\t\tinputSampleR = outputSample / 8388608.0;",
            ),
        ],
        "MasteringMono" => &[
            NJAD_LEFT,
            (
                "currentDither = (double(fpdL)/UINT32_MAX);",
                "currentDither = (double(fpdL)/UINT32_MAX); fpdL ^= fpdL << 13; fpdL ^= fpdL >> 17; fpdL ^= fpdL << 5;",
            ),
        ],
        "NotJustAnotherDither" => &[
            (
                "noiseShapingL += outputSample - drySampleL;",
                "noiseShapingL += outputSample - drySampleL; const double quantizedL = outputSample;",
            ),
            (
                "inputSampleL /= outScale;",
                "inputSampleL = quantizedL / outScale;",
            ),
            (
                "inputSampleR /= outScale;",
                "inputSampleR = outputSample / outScale;",
            ),
        ],
        "Shape" => &[(
            "fixA[fix_sL1] = 0.0;\n\tfixA[fix_sL2] = 0.0;\n\tfixA[fix_sR1] = 0.0;\n\tfixA[fix_sR2] = 0.0;",
            "// The filter starts at zero once per instance.",
        )],
        "Highpass" | "Lowpass" => &[
            ("frexpf((float)inputSampleL", "frexpf((float)outputSampleL"),
            ("frexpf((float)inputSampleR", "frexpf((float)outputSampleR"),
            (
                "inputSampleL += ((double(fpdL)-uint32_t(0x7fffffff)) * 5.5e-36l",
                "outputSampleL += ((double(fpdL)-uint32_t(0x7fffffff)) * 5.5e-36l",
            ),
            (
                "inputSampleR += ((double(fpdR)-uint32_t(0x7fffffff)) * 5.5e-36l",
                "outputSampleR += ((double(fpdR)-uint32_t(0x7fffffff)) * 5.5e-36l",
            ),
        ],
        "ZHighpass" => &[(
            "inputSampleR -= iirSampleAR;\n\t\t\n\t\tif (inTrim != 1.0) {inputSampleL *= inTrim; inputSampleR *= inTrim;}",
            "inputSampleR -= iirSampleAR;",
        )],
        "kAlienSpaceship" | "kCathedral5" | "kStation" => &[(
            "bezF[bez_SampR] += ((inputSampleL+bezF[bez_InR]) * derezFreq);",
            "bezF[bez_SampR] += ((inputSampleR+bezF[bez_InR]) * derezFreq);",
        )],
        "BassAmp" => &[(
            "tempSample -= LiirDriveSampleF; correction += RiirDriveSampleF;",
            "tempSample -= LiirDriveSampleF; correction += LiirDriveSampleF;",
        )],
        "ConsoleX3" | "ConsoleX3Mono" => &[(
            "if (!compBypass) {",
            "if (!compBypass && bezThresh > 0.0) {",
        )],
        "PocketVerbs" => &[(
            "while (--sampleFrames >= 0)\n    {",
            "while (--sampleFrames >= 0)\n    {\n        wetness = wetnesstarget;",
        )],
        // SoftClock3 caches step by BPM. Flavor can change at fixed BPM,
        // so evaluate its swing multiplier outside the tempo-change branch.
        "SoftClock3" => &[
            (
                "swagger = pow((0.5-fabs(step-0.5))*2.0,1.618033988749894) * 0.5 * accent;",
                "",
            ),
            (
                "double swing = (triplet+swagger)*bpmTarget*0.33333;",
                "swagger = pow((0.5-fabs(step-0.5))*2.0,1.618033988749894) * 0.5 * accent;\n\tdouble swing = (triplet+swagger)*bpmTarget*0.33333;",
            ),
        ],
        // Interpolate gain with a floating-point fraction up to each peak.
        "PurestEcho" => &[(
            "if (gcount < 0 || gcount > loopLimit) gcount = loopLimit;",
            "if (gcount < 0 || gcount >= loopLimit) gcount = loopLimit - 1;",
        )],
        "Melt" => &[
            // The mirrored writes are 16,000 samples apart. Slot 16,000
            // belongs to slot zero, so it cannot be the next write head.
            (
                "if (gcount < 0 || gcount > 16000) {gcount = 16000;}",
                "if (gcount < 0 || gcount >= 16000) {gcount = 15999;}",
            ),
            (
                "scalefactorL += (100.0 - fabs(combineL)) * 0.000001;",
                "scalefactorL += (100.0 - fabs(combineL)) * 0.000001; scalefactorL = std::clamp(scalefactorL, 0.0f, 1.0f);",
            ),
            (
                "scalefactorR += (100.0 - fabs(combineR)) * 0.000001;",
                "scalefactorR += (100.0 - fabs(combineR)) * 0.000001; scalefactorR = std::clamp(scalefactorR, 0.0f, 1.0f);",
            ),
            (
                "inputSampleL = combineL;",
                "if (!isfinite(combineL)) combineL = 0.0f; inputSampleL = combineL;",
            ),
            (
                "inputSampleR = combineR;",
                "if (!isfinite(combineR)) combineR = 0.0f; inputSampleR = combineR;",
            ),
        ],
        "Meltdown" => &[
            (
                "(double)((inFramesToProcess-sampleFrames)/highestGainPosL)",
                "((double)(inFramesToProcess-sampleFrames)/highestGainPosL)",
            ),
            (
                "(double)((inFramesToProcess-sampleFrames)/highestGainPosR)",
                "((double)(inFramesToProcess-sampleFrames)/highestGainPosR)",
            ),
            // The wet path must never amplify the dry path's denormal noise.
            (
                "prevBufferGainL < fabs(*prescanL)",
                "fabs(*prescanL) >= 1.18e-23 && prevBufferGainL < fabs(*prescanL)",
            ),
            (
                "prevBufferGainR < fabs(*prescanR)",
                "fabs(*prescanR) >= 1.18e-23 && prevBufferGainR < fabs(*prescanR)",
            ),
            (
                "highestBufferGainL < fabs(*prescanL)",
                "fabs(*prescanL) >= 1.18e-23 && highestBufferGainL < fabs(*prescanL)",
            ),
            (
                "highestBufferGainR < fabs(*prescanR)",
                "fabs(*prescanR) >= 1.18e-23 && highestBufferGainR < fabs(*prescanR)",
            ),
            (
                "inputSampleL*rampGainL",
                "(fabs(*in1) < 1.18e-23 ? 0.0 : inputSampleL*rampGainL)",
            ),
            (
                "inputSampleR*rampGainR",
                "(fabs(*in2) < 1.18e-23 ? 0.0 : inputSampleR*rampGainR)",
            ),
        ],
        // Third compressor stage, right positive detector. Include the
        // corresponding read to distinguish the left update above it.
        "Logical4" => &[(
            "targetposCL *= dynamicDivisor;\n\t\t\t\ttargetposCL += (inputpos * dynamicRemainder);\n\t\t\t\tcalcpos = pow((1.0/targetposCR),2);",
            "targetposCR *= dynamicDivisor;\n\t\t\t\ttargetposCR += (inputpos * dynamicRemainder);\n\t\t\t\tcalcpos = pow((1.0/targetposCR),2);",
        )],
        "EveryConsole" => &[(
            "int console = (int) A*11.999;",
            "int console = (int)(A*11.999);",
        )],
        "DeBess" => &[
            (
                "if (ratioAL > 1.0) inputSampleL = iirSampleBL+",
                "if (ratioBL > 1.0) inputSampleL = iirSampleBL+",
            ),
            (
                "if (ratioAR > 1.0) inputSampleR = iirSampleBR+",
                "if (ratioBR > 1.0) inputSampleR = iirSampleBR+",
            ),
        ],
        _ => level_corrections(name),
    }
}

// Keep amplitude-dependent processing in the intended signal domain.
fn level_corrections(name: &str) -> &'static [(&'static str, &'static str)] {
    match name {
        // The offline reference can convert the whole buffer on a scale
        // change. Each render case runs in a separate process.
        "Disintegrate" => &[(
            "int dscBuf =",
            r"static double previous = topdB;
            if (previous != topdB) {
                for (int i = 0; i < dscBufMax; ++i) {
                    for (int x = 0; x < layersMax; ++x) {
                        dBaL[i][x] = (dBaL[i][x] / previous) * topdB;
                        dBaR[i][x] = (dBaR[i][x] / previous) * topdB;
                    }
                }
                outFilterL = (outFilterL / previous) * topdB;
                outFilterR = (outFilterR / previous) * topdB;
                previous = topdB;
            }
            int dscBuf =",
        )],
        // Each reference process runs one rate and one Distance instance.
        // The postfilters already use unscaled samples.
        "Distance" => &[(
            "softslew *= overallscale;",
            r"softslew *= overallscale;
            static double previousSlew = softslew;
            if (softslew != previousSlew) {
                const double scale = softslew / previousSlew;
                lastL *= scale;
                clampL *= scale;
                lastR *= scale;
                clampR *= scale;
                previousSlew = softslew;
            }",
        )],
        "Pafnuty" | "Pafnuty2" => &[
            (
                "inP2 = inputSampleL * inputSampleL;",
                r"const double directL = inputSampleL, directR = inputSampleR;
                inputSampleL = std::clamp(directL, -1.0, 1.0);
                inputSampleR = std::clamp(directR, -1.0, 1.0);
                inP2 = inputSampleL * inputSampleL;",
            ),
            (
                "inputSampleL += (effxct",
                "inputSampleL = directL + (effxct",
            ),
            (
                "inputSampleR += (effxct",
                "inputSampleR = directR + (effxct",
            ),
        ],
        "Huge" => &[
            (
                "inputSampleR *= huge;",
                r"inputSampleR *= huge;
                const double directL = inputSampleL, directR = inputSampleR;
                inputSampleL = std::clamp(directL, -1.0, 1.0);
                inputSampleR = std::clamp(directR, -1.0, 1.0);",
            ),
            (
                "inputSampleL += ((chebyshev",
                "inputSampleL = directL + ((chebyshev",
            ),
            (
                "inputSampleR += ((chebyshev",
                "inputSampleR = directR + ((chebyshev",
            ),
        ],
        "RawGlitters" | "RawTimbers" => &[
            (
                "inputSampleL *= scaleFactor;",
                r"const double rawL = inputSampleL, rawR = inputSampleR;
                const double previousL = lastSampleL, previousR = lastSampleR;
                // After the denormal guard only uninitialized history can be zero.
                auto scaled = [scaleFactor](double x) {
                    return x == 0.0 ? 0.0 : x * scaleFactor + 0.381966011250105;
                };
                lastSampleL = scaled(lastSampleL);
                lastSampleR = scaled(lastSampleR);
                lastSample2L = scaled(lastSample2L);
                lastSample2R = scaled(lastSample2R);
                inputSampleL *= scaleFactor;",
            ),
            ("lastSample2L = lastSampleL;", "lastSample2L = previousL;"),
            ("lastSample2R = lastSampleR;", "lastSample2R = previousR;"),
            ("lastSampleL = inputSampleL;", "lastSampleL = rawL;"),
            ("lastSampleR = inputSampleR;", "lastSampleR = rawR;"),
        ],
        _ => &[],
    }
}

fn source_changed(name: &str, detail: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("{name} source changed, {detail}"),
    )
}

fn check_occurrences(name: &str, source: &str, marker: &str, count: usize) -> io::Result<()> {
    let found = source.matches(marker).count();
    if found != count {
        return Err(source_changed(
            name,
            &format!("expected {count} occurrences of {marker:?}, found {found}"),
        ));
    }
    Ok(())
}

// Use the original source offsets for both precision paths. Changes to the
// upstream layout must stop the render before an edit can cross a boundary.
fn precision_offsets(name: &str, source: &str, marker: &str) -> io::Result<[usize; 2]> {
    let mut positions = source.match_indices(marker).map(|(i, _)| i);
    match (positions.next(), positions.next(), positions.next()) {
        (Some(single), Some(double), None) => Ok([single, double]),
        _ => Err(source_changed(
            name,
            &format!("expected one {marker:?} per precision path"),
        )),
    }
}

fn apply_corrections(name: &str, source: &mut String) -> io::Result<()> {
    // Retain the small positive cutoff floor, but discharge stored energy
    // when the control is exactly zero. The cascades use alternating banks.
    let poles: &[&str] = match name {
        "Dirt" | "Edge" => &[""],
        "Highpass2" | "Lowpass2" => &["A", "B", "C", "D", "E", "F", "G", "H"],
        _ => &[],
    };
    for pole in poles {
        for channel in ['L', 'R'] {
            let state = format!("iirSample{pole}{channel}");
            let marker = format!("{state} = ({state} *");
            check_occurrences(name, source, &marker, 2)?;
            let closed = if pole.is_empty() {
                "iirAmount == 0.0".to_owned()
            } else {
                format!("iirAmount == 0.0 || offset{channel} <= 0.0000001")
            };
            let correction = format!(
                "{state} = {closed} ? (fabs({state}) < 1e-30 ? 0.0 : {state} * (127.0 / 128.0)) : ({state} *"
            );
            *source = source.replace(&marker, &correction);
        }
    }
    if name == "XLowpass" {
        // Five sections on each channel in both precision paths.
        let drive = "outSample *= clipFactor;";
        check_occurrences(name, source, drive, 20)?;
        *source = source.replace(
            drive,
            "outSample *= clipFactor; if (fabs(outSample) < 1.18e-23) outSample = 0.0;",
        );
        for (lane, slot) in [('L', 9), ('R', 13)] {
            let write = format!("[{slot}] = sin(outSample);");
            check_occurrences(name, source, &write, 10)?;
            *source = source.replace(
                &write,
                &format!("[{slot}] = sin(outSample) * feedback{lane};"),
            );
        }
    }
    if name == "BassAmp" {
        // Only the double path omits the half-weight for both neighbours
        // of each of the three phases of the head and sub resonators.
        for channel in ["Liir", "Riir"] {
            let marker = format!("(randy * {channel}");
            check_occurrences(name, source, &marker, 12)?;
            *source = source.replace(&marker, &format!("(randy * 0.5 * {channel}"));
        }
    }
    if MATRIX_REVERBS.contains(&name) {
        // The fifth right-channel stage advanced the preceding stage's ZB
        // cursor twice, leaving ZA stationary. Limit edits to ZA's write/read
        // pair so the original ZB update in the preceding stage is untouched.
        let stages = precision_offsets(name, source, "a6ZAR[c6ZAR] =")?;
        for start in stages.into_iter().rev() {
            let (stage, _) = source[start..]
                .split_once("a6ZAR[c6ZAR-")
                .ok_or_else(|| source_changed(name, "missing ZA delay read"))?;
            check_occurrences(name, stage, "c6ZBR++", 1)?;
            check_occurrences(name, stage, "d6ZB", 1)?;
            let fixed = stage.replace("c6ZBR", "c6ZAR").replace("d6ZB", "d6ZA");
            source.replace_range(start..start + stage.len(), &fixed);
        }
    }
    let count = match name {
        "ConsoleX3Mono"
        | "MasteringMono"
        | "NotJustAnotherDither"
        | "ZHighpass"
        | "Highpass"
        | "Lowpass" => 1,
        _ => 2, // both precision paths
    };
    for &(old, new) in corrections(name) {
        check_occurrences(name, source, old, count)?;
        *source = source.replace(old, new);
    }
    Ok(())
}

// Copy only the independent compressor envelopes and ring update. Preserve
// the single path's cubic range control and output dither.
fn correct_compresaturator(source: &mut String) -> io::Result<()> {
    let name = "Compresaturator";
    let [start32, start64] = precision_offsets(name, source, "double temp = inputSampleL;")?;
    let [end32, end64] = precision_offsets(name, source, "if (output < 1.0)")?;
    if start32 >= end32 || end32 >= start64 || start64 >= end64 {
        return Err(source_changed(name, "compressor markers are out of order"));
    }
    if !source[start32..end32].contains("//end pad R")
        || !source[start64..end64].contains("dCount--;")
    {
        return Err(source_changed(name, "compressor envelope markers changed"));
    }
    let stereo = source[start64..end64].to_owned();
    source.replace_range(start32..end32, &stereo);
    Ok(())
}

fn needs_correction(name: &str, profile: Profile) -> bool {
    !profile.upstream && (!corrections(name).is_empty() || MATRIX_REVERBS.contains(&name))
}

fn write_au(
    code: &mut impl Write,
    calls: &mut impl Write,
    src: &Path,
    name: &str,
    profile: Profile,
) -> io::Result<()> {
    if needs_correction(name, profile) {
        // Some AU sources use a legacy encoding in copyright comments.
        let path = src.join(name).join(format!("{name}.cpp"));
        let bytes = fs::read(&path).map_err(path_error(&path))?;
        let mut source = String::from_utf8_lossy(&bytes).replace(
            &format!("#include \"{name}.h\""),
            &format!("#include \"{name}/{name}.h\""),
        );
        apply_corrections(name, &mut source)?;
        writeln!(code, "{source}")?;
    } else {
        writeln!(code, "#include \"{name}/{name}.cpp\"")?;
    }
    writeln!(code, "}}")?;
    let ty = format!("ref_{name}::{name}");
    let adapter = if matches!(name, "BiquadStereo" | "Gatelinked") {
        format!("Stereo<{ty}>")
    } else {
        format!("DualMono<{ty}, {ty}::{name}Kernel>")
    };
    writeln!(
        calls,
        "render<{adapter}, ref_{name}::kNumberOfParameters>(\"{name}\");"
    )
}

fn write_vst(
    code: &mut impl Write,
    calls: &mut impl Write,
    src: &Path,
    name: &str,
    profile: Profile,
) -> io::Result<()> {
    if name == "Shape" && needs_correction(name, profile) {
        // The corrected process function preserves history between calls.
        // Initialize it in the instance instead, including the first frame.
        let path = src.join("Shape/Shape.h");
        let header = fs::read_to_string(&path).map_err(path_error(&path))?;
        check_occurrences(name, &header, "double fixA[fix_total];", 1)?;
        writeln!(
            code,
            "{}",
            header.replace("double fixA[fix_total];", "double fixA[fix_total] = {};")
        )?;
    }
    // Upstream uses up to 16 poles but allocates only 12 columns. UB here
    // would contaminate both channels at the default setting of 13 poles.
    if name == "PunchyGuitar" {
        let path = src.join("PunchyGuitar/PunchyGuitar.h");
        let header = fs::read_to_string(&path).map_err(path_error(&path))?;
        check_occurrences(name, &header, "bip[bip_total][12]", 1)?;
        writeln!(
            code,
            "{}",
            header.replace("bip[bip_total][12]", "bip[bip_total][16]")
        )?;
    }
    writeln!(code, "#include \"{name}/{name}.cpp\"")?;
    // Clang's UB sanitizer catches conversion of very large negative
    // doubles to int in these dithers, before the digit range check.
    let clamp_digit = matches!(
        name,
        "Ditherbox" | "NotJustAnotherCD" | "StudioTan" | "Righteous4"
    );
    let fix_envelopes = !profile.upstream && name == "Compresaturator";
    let corrected = needs_correction(name, profile);
    if clamp_digit || fix_envelopes || corrected {
        let path = src.join(name).join(format!("{name}Proc.cpp"));
        let mut source = fs::read_to_string(&path).map_err(path_error(&path))?;
        if fix_envelopes {
            correct_compresaturator(&mut source)?;
        }
        if clamp_digit {
            if !source.contains("floor(benfordize)") {
                return Err(source_changed(name, "missing Benford digit conversion"));
            }
            source = source.replace(
                "floor(benfordize)",
                "std::clamp<double>(floor(benfordize), INT32_MIN, INT32_MAX)",
            );
        }
        if corrected {
            apply_corrections(name, &mut source)?;
        }
        writeln!(code, "{source}")?;
    } else {
        writeln!(code, "#include \"{name}/{name}Proc.cpp\"")?;
    }
    code.write_all(
        b"}\n#undef __Gain_H\n#undef THREEBYTHREE\n#undef FOURBYFOUR\n#undef SIXBYSIX\n",
    )?;
    let signal = match name {
        "kAlienSpaceship" | "kStation" | "kCathedral4" | "kCathedral5" | "VerbSixes" => "tail",
        "AverMatrix" => "inverted",
        "Ultralight3" => "bypass",
        "PocketVerbs" => "room",
        _ => "signals",
    };
    writeln!(
        calls,
        "render<ref_{name}::{name}, ref_{name}::kNumParameters, {}>(\"{name}\", \"{signal}\");",
        profile.single
    )
}

fn build_batch(
    src: &Path,
    target: &Path,
    names: &[String],
    batch: usize,
    profile: Profile,
) -> io::Result<()> {
    let cpp = format!("batch_{batch}.cpp");
    let executable = format!("batch_{batch}");
    let path = target.join(&cpp);
    let file = File::create(&path).map_err(path_error(&path))?;
    let mut code = BufWriter::new(file);
    let mut calls = Vec::new();
    writeln!(code, "#include \"reference.hpp\"")?;
    let is_au = src.ends_with("MacAU");
    if is_au {
        writeln!(code, "#include \"AUEffectBase.h\"")?;
    }
    for name in names {
        // Headers have global constants and some share preprocessor switches.
        writeln!(code, "namespace ref_{name} {{")?;
        if is_au {
            write_au(&mut code, &mut calls, src, name, profile)?;
        } else {
            write_vst(&mut code, &mut calls, src, name, profile)?;
        }
    }
    writeln!(
        code,
        "int main(int argc, char **argv) {{if (argc != 2) return 1; testCase = argv[1];"
    )?;
    code.write_all(&calls)?;
    writeln!(code, "}}")?;
    code.flush().map_err(path_error(&path))?;
    let compiled = Command::new("clang++")
        .current_dir(target)
        .args([
            "-std=c++20",
            "-fno-access-control",
            "-fwrapv",
            "-fno-strict-float-cast-overflow",
            "-ffp-contract=off",
            "-Wno-multichar",
            "-Wno-deprecated-enum-float-conversion",
            "-Wno-unused-value",
            "-I.",
            "-I",
        ])
        .arg(src)
        .args([&cpp, "-o", &executable])
        .status()
        .map_err(|err| io::Error::new(err.kind(), format!("running clang++ for {cpp}: {err}")))?;
    if !compiled.success() {
        return Err(io::Error::other(format!(
            "compiling {cpp} failed ({compiled})"
        )));
    }
    // Some upstream kernels (e.g. DubSub) have function-local static RNG state.
    // Start a clean process for each case to reproduce a fresh plug-in instance.
    for case in 0..RATES.len() {
        let output = Command::new(target.join(&executable))
            .arg(case.to_string())
            .current_dir(target)
            .output()
            .map_err(path_error(&target.join(&executable)))?;
        if !output.status.success() {
            return Err(io::Error::other(format!(
                "{executable} failed in case {case} ({})\n{}",
                output.status,
                String::from_utf8_lossy(&output.stderr)
            )));
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let MakeReference { profile, root } = MakeReference::parse();
    let plugins = root.join("plugins");
    let source_dir = |suffix: &str| {
        let path = plugins.join(suffix);
        path.canonicalize().map_err(path_error(&path))
    };
    let au = source_dir("MacAU")?;
    let src = source_dir("LinuxVST/src")?;
    let vst_names = names_in(&src)?;
    if vst_names.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("no VST processors in {}", src.display()),
        ));
    }
    let au_names: Vec<_> = names_in(&au)?
        .into_iter()
        .filter(|n| !profile.single && vst_names.binary_search(n).is_err())
        .collect();
    let mut names: Vec<_> = vst_names
        .iter()
        .chain(&au_names)
        .map(String::as_str)
        .collect();
    names.sort_unstable();

    let target = profile.dir();
    fs::create_dir_all(target).map_err(path_error(target))?;
    let lock = profile.lock_file()?;
    lock.lock()?;
    let target = target.canonicalize()?;
    // An interrupted render must not leave a valid manifest for partial files.
    fs::write(target.join("effects.txt"), "")?;
    fs::write(
        target.join("AUEffectBase.h"),
        include_str!("../AUEffectBase.h"),
    )?;
    fs::write(
        target.join("reference.hpp"),
        include_str!("../reference.hpp"),
    )?;
    write_signals(&target, "signals", 0, &[])?;
    // kAlienSpaceship's second stage starts later than the ordinary test ends.
    write_signals(&target, "tail", 16, &[])?;
    // Use the fixed 48 kHz case to exercise ten taps in inverse mode and the
    // reverb bypass at damping zero, with no predelay or distance filtering.
    write_signals(&target, "inverted", 0, &[1.0, 0.0, 0.0])?;
    write_signals(&target, "bypass", 0, &[0., 0., 0., 0., 1., 0., 0., 0.])?;
    // Room uses the ungated wet level in its internal delay taps.
    write_signals(&target, "room", 0, &[0.58, 0.2, 1.0, 0.8])?;
    let jobs = thread::available_parallelism()?.get().min(8);
    thread::scope(|scope| {
        let mut handles = Vec::new();
        if !au_names.is_empty() {
            handles.push(scope.spawn(|| build_batch(&au, &target, &au_names, jobs, profile)));
        }
        for (index, batch) in vst_names.chunks(vst_names.len().div_ceil(jobs)).enumerate() {
            let (src, target) = (&src, &target);
            handles.push(scope.spawn(move || build_batch(src, target, batch, index, profile)));
        }
        // Join every worker, including those that finish after a failed batch.
        let mut result = Ok(());
        for handle in handles {
            let batch = handle
                .join()
                .unwrap_or_else(|_| Err(io::Error::other("reference worker panicked")));
            result = result.and(batch);
        }
        result
    })?;
    fs::write(target.join("float-effects.txt"), au_names.join("\n"))?;
    publish_manifest(&target, &names)?;
    writeln!(
        io::stdout().lock(),
        "Wrote {} references to {}",
        names.len(),
        target.display()
    )?;
    Ok(())
}

fn publish_manifest(target: &Path, names: &[&str]) -> io::Result<()> {
    // A prefix of the single-precision list can itself look like a valid run.
    let pending = target.join("effects.tmp");
    let manifest = target.join("effects.txt");
    fs::write(&pending, names.join("\n")).map_err(path_error(&pending))?;
    fs::rename(pending, &manifest).map_err(path_error(&manifest))
}

fn names_in(src: &Path) -> io::Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in src.read_dir().map_err(path_error(src))? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            let invalid = || {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("invalid effect directory {}", entry.path().display()),
                )
            };
            let name = entry.file_name().into_string().map_err(|_| invalid())?;
            if !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
                return Err(invalid());
            }
            names.push(name);
        }
    }
    names.sort_unstable();
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::{
        MakeReference, Profile, apply_corrections, correct_compresaturator, needs_correction,
    };
    use clap::{Parser, error::ErrorKind};
    use std::io;

    #[test]
    fn publishing_replaces_the_empty_manifest_in_one_step() -> io::Result<()> {
        use std::fs;

        let dir = std::env::temp_dir().join(format!("rs-reference-{}", std::process::id()));
        fs::create_dir(&dir)?;
        let manifest = dir.join("effects.txt");
        let original = dir.join("original");
        fs::write(&manifest, "")?;
        fs::hard_link(&manifest, &original)?;
        super::publish_manifest(&dir, &["Mackity", "Slew4"])?;
        let before = fs::read_to_string(original)?;
        let after = fs::read_to_string(manifest)?;
        fs::remove_dir_all(dir)?;
        assert_eq!(before, "");
        assert_eq!(after, "Mackity\nSlew4");
        Ok(())
    }

    #[test]
    fn reference_generator_requires_exactly_one_checkout() {
        let err = MakeReference::try_parse_from(["make-reference", "--upstream"]).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::MissingRequiredArgument);
        assert!(MakeReference::try_parse_from(["make-reference", "one", "two"]).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn checkout_keeps_native_path_bytes_with_flags_on_either_side() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;

        let path = OsStr::from_bytes(b"checkout \xff");
        let args = MakeReference::try_parse_from([
            OsStr::new("make-reference"),
            OsStr::new("--f32"),
            path,
            OsStr::new("--upstream"),
        ])
        .unwrap();
        assert_eq!(args.root.as_os_str(), path);
        assert!(args.profile.single && args.profile.upstream);
    }

    #[test]
    fn only_corrected_profiles_patch_both_precision_paths() {
        let name = "EveryConsole";
        let mut source = "int console = (int) A*11.999;\n".repeat(2);
        let upstream = Profile {
            upstream: true,
            ..Profile::default()
        };
        assert!(!needs_correction(name, upstream));
        assert!(needs_correction(name, Profile::default()));
        apply_corrections(name, &mut source).expect("both precision paths contain the selector");
        assert_eq!(source.matches("(int)(A*11.999)").count(), 2);
    }

    #[test]
    fn soft_clock_recomputes_swing_in_both_precision_paths() {
        let name = "SoftClock3";
        let mut source = "if (bpm != currentBPM) {
            swagger = pow((0.5-fabs(step-0.5))*2.0,1.618033988749894) * 0.5 * accent;
        }
        double swing = (triplet+swagger)*bpmTarget*0.33333;"
            .repeat(2);
        assert!(!needs_correction(
            name,
            Profile {
                upstream: true,
                ..Profile::default()
            }
        ));
        assert!(needs_correction(name, Profile::default()));
        apply_corrections(name, &mut source).expect("both swing calculations must move");
        let compact = source.split_whitespace().collect::<String>();
        assert_eq!(compact.matches("}swagger=").count(), 2);
        assert_eq!(compact.matches("accent;doubleswing=").count(), 2);
    }

    #[test]
    fn meltdown_interpolates_both_channels_in_both_precision_paths() {
        let mut source = "(double)((inFramesToProcess-sampleFrames)/highestGainPosL)
        (double)((inFramesToProcess-sampleFrames)/highestGainPosR)
        prevBufferGainL < fabs(*prescanL)
        prevBufferGainR < fabs(*prescanR)
        highestBufferGainL < fabs(*prescanL)
        highestBufferGainR < fabs(*prescanR)
        inputSampleL*rampGainL
        inputSampleR*rampGainR"
            .repeat(2);
        apply_corrections("Meltdown", &mut source).expect("both channel fractions must be present");
        assert_eq!(source.matches(">= 1.18e-23").count(), 8);
        assert_eq!(source.matches("< 1.18e-23 ? 0.0").count(), 4);
        assert_eq!(
            source
                .matches("((double)(inFramesToProcess-sampleFrames)/highestGainPos")
                .count(),
            4
        );
    }

    #[test]
    fn logical4_keeps_left_and_right_detectors_independent() {
        let right = concat!(
            "targetposCL *= dynamicDivisor;\n",
            "\t\t\t\ttargetposCL += (inputpos * dynamicRemainder);\n",
            "\t\t\t\tcalcpos = pow((1.0/targetposCR),2);"
        );
        let left = right.replace("targetposCR", "targetposCL");
        let mut source = format!("{left}\n{right}").repeat(2);
        apply_corrections("Logical4", &mut source)
            .expect("both right detector updates must be present");
        assert_eq!(source.matches(&left).count(), 2);
        assert_eq!(source.matches("targetposCR +=").count(), 2);
    }

    #[test]
    fn changed_source_is_an_error_even_when_only_one_path_matches() {
        let mut source = "int console = (int) A*11.999;".to_owned();
        let err = apply_corrections("EveryConsole", &mut source)
            .expect_err("an incomplete patch must not produce references");
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert!(err.to_string().contains("EveryConsole"));
        let mut matrix = "a6ZAR[c6ZAR] = 0;".repeat(2);
        let err = apply_corrections("kStation", &mut matrix)
            .expect_err("each ZA write requires a corresponding read");
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn compressor_edits_require_ordered_markers() {
        let start = "double temp = inputSampleL;";
        let end = "if (output < 1.0)";
        let mut malformed = format!("{end} {start} {start} {end}");
        assert!(correct_compresaturator(&mut malformed).is_err());

        let mut source = format!("cubic {start} //end pad R\n{end} dither {start} dCount--; {end}");
        correct_compresaturator(&mut source).expect("both ordered envelope blocks are present");
        assert_eq!(
            source,
            format!("cubic {start} dCount--; {end} dither {start} dCount--; {end}")
        );
    }
}
