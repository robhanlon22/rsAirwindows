//! Capabilities that cannot be inferred from the kernel's channel layout.
//! Resolve names at build time. Rendering never looks up a processor name.
use std::io::{self, Write};

// Random draws affect audio, including conditional modes and long feedback
// paths. A generator used solely for input protection doesn't qualify.
// ToTape6 advertises its own seed through CleanKernel.
const SEEDED: &[&str] = &[
    "ADClip9",
    "Apicolypse",
    "AutoPan",
    "BassAmp",
    "BassKit",
    "BigAmp",
    "BuildATPDF",
    "Calibre",
    "ChromeOxide",
    "Cider",
    "ClipOnly3",
    "ClipOnly3Mod",
    "Compresaturator",
    "ContentHideD",
    "Crystal",
    "DarkNoise",
    "Deckwrecka",
    "DitherFloat",
    "Ditherbox",
    "DoublePaul",
    "DubCenter",
    "DubSub",
    "Elation",
    "ElectroHat",
    "FireAmp",
    "Flutter",
    "Flutter2",
    "FromTape",
    "Galactic",
    "Galactic3",
    "GalacticVibe",
    "GrindAmp",
    "HighGlossDither",
    "IronOxide5",
    "LeadAmp",
    "LilAmp",
    "Luxor",
    "Mastering",
    "Mastering2",
    "MasteringMono",
    "MatrixVerb",
    "MidAmp",
    "NaturalizeDither",
    "Neverland",
    "NodeDither",
    "Noise",
    "PaulDither",
    "PaulWide",
    "Precious",
    "Reverb",
    "Silhouette",
    "SpatializeDither",
    "TPDFDither",
    "TPDFWide",
    "TakeCare",
    "TapeDither",
    "TapeDust",
    "TapeDustFix",
    "Texturize",
    "TexturizeMS",
    "ToTape5",
    "ToTape7",
    "ToTape7Mono",
    "ToTape8",
    "ToTape8Mono",
    "ToTape9",
    "ToTape9Mono",
    "Verbity2",
    "VinylDither",
    "VoiceOfTheStarship",
    "X2Buss",
    "kCathedral2",
    "kCathedral3",
    "kCyberCity",
    "kGuitarHall",
    "kPlate140",
    "kPlate240",
    "kRockstar",
    "kRockstar2",
];

// A setting exists that generates output without prior input. Includes
// room tone, clock pulses, DC and explicit dither in selectable modes.
const SOURCES: &[&str] = &[
    "BuildATPDF",
    "DCVoltage",
    "DarkNoise",
    "DitherFloat",
    "Ditherbox",
    "DoublePaul",
    "HighGlossDither",
    "Mastering",
    "Mastering2",
    "MasteringMono",
    "NaturalizeDither",
    "NodeDither",
    "PaulDither",
    "PaulWide",
    "SoftClock",
    "SoftClock2",
    "SoftClock3",
    "SpatializeDither",
    "TPDFDither",
    "TPDFWide",
    "TapeDither",
    "TapeDust",
    "TapeDustFix",
    "VinylDither",
    "VoiceOfTheStarship",
    "kCyberCity",
    "kRockstar",
    "kRockstar2",
];

// Independent designs from validation/design-rates.csv. Their gain,
// routing, transfer functions and per-word decisions can run directly
// on the graph clock. Ramps, timers and the 20 Hz cut already use Hz.
const GRAPH_RATE: &[&str] = &[
    "Balanced",
    "BitDualPan",
    "BitShiftGain",
    "BitShiftPan",
    "Console6Buss",
    "Console6Channel",
    "Console9Buss",
    "Console9BussMono",
    "Console9Channel",
    "Console9ChannelMono",
    "DCVoltage",
    "DitherFloat",
    "Dyno",
    "EdIsDim",
    "EveryConsole",
    "EveryTrim",
    "Facet",
    "Flipity",
    "Fracture",
    "Fracture2",
    "HermeTrim",
    "Inflamer",
    "Infrasonic",
    "LRConvolve",
    "LRConvolve2",
    "LRFlipTimer",
    "LeftoMono",
    "Longhand",
    "MSFlipTimer",
    "MidSide",
    "MoNoam",
    "Mojo",
    "NaturalizeDither",
    "Pafnuty",
    "Pafnuty2",
    "PurestConsoleBuss",
    "PurestConsoleChannel",
    "PurestDualPan",
    "PurestSaturation",
    "PurestWarm",
    "Remap",
    "RightoMono",
    "SingleEndedTriode",
    "Spiral",
    "SquareRoot",
    "SweetWide",
    "TPDFDither",
    "TPDFWide",
    "TapeHack",
    "Trianglizer",
    "Zoom",
    "uLawDecode",
    "uLawEncode",
];

// A return filter would destroy the exact word length or sample codes
// produced by these processors. Setup-dependent latency is checked separately.
const OUTPUT_GRID: &[&str] = &[
    "Beam",
    "BuildATPDF",
    "Dark",
    "DitherMeDiskers",
    "DitherMeTimbers",
    "Ditherbox",
    "DoublePaul",
    "HighGlossDither",
    "Mastering",
    "Mastering2",
    "MasteringMono",
    "Monitoring",
    "Monitoring2",
    "Monitoring3",
    "NodeDither",
    "NotJustAnotherCD",
    "NotJustAnotherDither",
    "PaulDither",
    "PaulWide",
    "RawGlitters",
    "RawTimbers",
    "Righteous4",
    "SpatializeDither",
    "StudioTan",
    "TapeDither",
    "VinylDither",
];

// Controls with similar labels that retain gain, delay or other processing
// at the endpoint, have a control chase, or select difference monitoring.
const PROCESSED_DRY: &[&str] = &[
    "BigAmp",
    "Biquad2",
    "DeCrackle",
    "DeNoise",
    "Elation",
    "FireAmp",
    "GrindAmp",
    "LeadAmp",
    "LilAmp",
    "Longhand",
    "MidAmp",
    "Noise",
    "TapeDelay",
    "Ultralight",
    "Ultralight2",
    "Ultralight3",
];

pub(super) fn check() {
    for group in [SEEDED, SOURCES, GRAPH_RATE, OUTPUT_GRID, PROCESSED_DRY] {
        let mut seen = std::collections::HashSet::new();
        for &name in group {
            assert!(seen.insert(name), "duplicate profile entry {name}");
            assert!(
                airwindows_catalog::entries().any(|e| e.metadata.name == name),
                "unknown processor {name}"
            );
        }
    }
}

pub(super) fn write(out: &mut impl Write, entry: airwindows_catalog::Entry) -> io::Result<()> {
    let meta = entry.metadata;
    let name = meta.name;
    if SEEDED.contains(&name) {
        write!(out, ".with_seed()")?;
    }
    if SOURCES.contains(&name) {
        write!(out, ".with_source()")?;
    }
    if GRAPH_RATE.contains(&name) {
        write!(out, ".at_graph_rate()")?;
    } else if meta.setup_parameter().is_none() && !OUTPUT_GRID.contains(&name) {
        write!(out, ".with_conversion()")?;
    }
    if !PROCESSED_DRY.contains(&name) {
        for (i, param) in meta.params.iter().enumerate() {
            let value = match param.name {
                "Dry/Wet" | "Wetness" | "Wet" => "0.",
                "Invert/Dry/Wet" | "Difference/Dry/Sag" => "0.5",
                _ => continue,
            };
            write!(out, ".with_dry({i}, {value})")?;
        }
    }
    Ok(())
}
