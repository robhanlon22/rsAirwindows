//! Controls interpolated in normalized space before entering the original
//! C++ processor. Bit zero selects the first parameter. Unselected controls
//! and the unmodified reference retain the original callback timing.
pub(super) fn control_mask(name: &str) -> u64 {
    match name {
        "Baxandall" | "Beam" | "Capacitor2" | "Texturize" | "Creature" | "kCyberCity"
        | "StarChild" | "StarChild2" | "Chorus" | "ChorusEnsemble" | "Swell" | "Cans" => 0b100,
        "Baxandall3" | "ConsoleR" | "ConsoleRMono" | "Silken" | "Righteous4" | "DubPlate2"
        | "LRConvolve3" | "Apicolypse" | "Calibre" | "Cider" | "Crystal" | "Luxor"
        | "Neverland" | "Precious" | "FastDistance2" | "TapeFat" | "Silhouette"
        | "VoiceOfTheStarship" | "PurestConsole4" | "PurestConsole4Mono" | "PurestWarm3"
        | "Meltdown" | "ConsoleMCBuss" | "ConsoleMDBuss" | "SoftGate" | "SoftGateMono" => 0b1,
        "ConsoleMCChannel" | "ConsoleMDChannel" => 0b101001,
        "CStrip2" => 0b1011011111,
        "ConsoleHChannel" => (1 << 26) - 2,
        "ConsoleHPre" => (1 << 25) - 2,
        "ConsoleHBuss"
        | "ConsoleX2Buss"
        | "Aura"
        | "BassAmp"
        | "Bite"
        | "Coils2"
        | "Console6Buss"
        | "EdIsDim"
        | "Exciter"
        | "Floor"
        | "HipCrush"
        | "Mackity"
        | "Pafnuty2"
        | "Remap"
        | "RetroBass"
        | "StereoFX"
        | "Trianglizer"
        | "UnBox"
        | "PurestWarm2"
        | "Console8ChannelOut"
        | "Console8LiteChannel"
        | "Console8SubOut"
        | "Console8BussOut"
        | "Console8LiteBuss"
        | "Nikola"
        | "Shape"
        | "SlewSonic"
        | "Hull"
        | "LRConvolve2"
        | "SweetWide"
        | "Wider"
        | "Fracture"
        | "GoldenSlew"
        | "Slew"
        | "Sinew"
        | "C5RawChannel"
        | "C5RawBuss"
        | "ShortBuss"
        | "BassDrive"
        | "ZOutputStage"
        | "HardVacuum"
        | "NCSeventeen"
        | "Drive"
        | "DrumSlam"
        | "Dyno"
        | "Loud"
        | "Spiral2"
        | "SquareRoot"
        | "Facet"
        | "Mojo"
        | "PurestDrive"
        | "PurestAir"
        | "PurestSaturation"
        | "OneCornerClip"
        | "Coils"
        | "Longhand"
        | "TapeHack"
        | "TapeHack2"
        | "uLawEncode"
        | "uLawDecode"
        | "MultiBandDistortion"
        | "Pafnuty"
        | "PearEQ"
        | "PearLiteEQ"
        | "FatEQ"
        | "SmoothEQ3"
        | "PunchyDeluxe2"
        | "PointyDeluxe2"
        | "ChimeyDeluxe"
        | "Srsly2"
        | "Srsly3"
        | "MackEQ"
        | "Parametric"
        | "Pressure4"
        | "Pressure4Mono"
        | "Pressure5"
        | "Pressure6"
        | "Pressure6Mono"
        | "Pyewacket"
        | "PyewacketMono"
        | "Dynamics2"
        | "Dynamics2Mono"
        | "VariMu"
        | "PurestSquish"
        | "Thunder"
        | "Pop"
        | "Pop2"
        | "SurgeMono"
        | "Surge"
        | "SurgeTide"
        | "SurgeTideMono"
        | "Dirt"
        | "Edge"
        | "ZLowpass2"
        | "ZHighpass2"
        | "ZBandpass2"
        | "ZNotch2"
        | "YNotBandpass"
        | "YNotLowpass"
        | "YNotHighpass"
        | "YNotNotch"
        | "CrickBass"
        | "Dubly"
        | "Dubly3"
        | "MidSide"
        | "TapeDust"
        | "TapeBias"
        | "Tape"
        | "BassKit"
        | "DubCenter"
        | "DubSub"
        | "ToTape5"
        | "ToTape6"
        | "Flutter"
        | "Flutter2"
        | "BigAmp"
        | "MidAmp"
        | "LilAmp"
        | "FireAmp"
        | "LeadAmp"
        | "GrindAmp"
        | "Cabs2"
        | "BiquadStack"
        | "Isolator2"
        | "Isolator3"
        | "ZRegion2"
        | "ZAcidLowpass"
        | "DCVoltage"
        | "PurestDualPan"
        | "Console6Channel"
        | "Console9Channel"
        | "Console9Buss"
        | "Console9ChannelMono"
        | "Console9BussMono"
        | "RingModulator"
        | "RingModulatorMono"
        | "DubSub2"
        | "Deckwrecka"
        | "FathomFive"
        | "DarkNoise"
        | "SmoothEQ2"
        | "Stonefire"
        | "SmoothEQ"
        | "Preponderant"
        | "Air"
        | "Energy"
        | "Highpass"
        | "Highpass2"
        | "Holt"
        | "Holt2"
        | "Kalman"
        | "Lowpass"
        | "Lowpass2"
        | "MidBump"
        | "SideDull"
        | "Sidepass"
        | "Weight"
        | "AQuickVoiceClip"
        | "BeziComp"
        | "BeziCompMono"
        | "BlockParty"
        | "ButterComp"
        | "ButterComp2"
        | "Compresaturator"
        | "DeEss"
        | "EverySlew"
        | "Logical4"
        | "PlatinumSlew"
        | "Podcast"
        | "PodcastDeluxe"
        | "Point"
        | "PowerSag"
        | "Slew2"
        | "Slew3"
        | "Slew4"
        | "Desk4"
        | "FromTape"
        | "Distance2"
        | "TapeDustFix"
        | "Capacitor" => u64::MAX,
        "ConsoleX2Channel" => (1 << 18) - 2,
        "ConsoleX2Pre" => (1 << 17) - 2,
        "ConsoleXChannel" | "ConsoleXPre" | "ConsoleXBuss" => (1 << 37) - 1,
        "Dark"
        | "NotJustAnotherDither"
        | "PaulDither"
        | "PaulWide"
        | "RawGlitters"
        | "RawTimbers"
        | "SpatializeDither"
        | "TPDFDither"
        | "TPDFWide"
        | "TapeDither"
        | "VinylDither"
        | "PhaseNudge"
        | "TremoSquare"
        | "PDBuss"
        | "PDChannel"
        | "Channel4"
        | "GalacticVibe"
        | "Hombre"
        | "IronOxideClassic"
        | "IronOxideClassic2"
        | "BrassRider"
        | "PowerSag2"
        | "CloudCoat"
        | "Biquad2" => 0b10,
        "BezEQ2" | "BezEQ" => 0b10101,
        "ConsoleX3" | "ConsoleX3Mono" => 0b10100011100011110000,
        "ResEQ" | "ChimeyGuitar" | "ChimeyGuitar2" => 0b100000000,
        "ToTape7" | "ToTape7Mono" => 0b1101111111,
        "ToTape8" | "ToTape8Mono" | "ToTape9" | "ToTape9Mono" => 0b101111111,
        "XHighpass" | "XLowpass" | "XBandpass" | "XNotch" | "ZLowpass" | "ZHighpass" | "ZNotch"
        | "ZBandpass" | "BezEQ3" | "BezEQ4" | "ADClip9" | "DeCrackle" | "Air4" | "ToVinyl4"
        | "SingleEndedTriode" | "Melt" => 0b1111,
        "Density3" | "Distortion" | "BitGlitter" | "DeBess" | "Hypersoft" => 0b1101,
        "Srsly" | "XRegion" | "ZRegion" | "Cojones" => 0b11111,
        "Hull2" | "AngleFilter" | "Isolator" | "DeRez3" | "DeBez" | "Pockey" | "AverMatrix"
        | "Dattorro" | "Suzan" | "Smooth" | "ADClip7" | "TapeDelay" => 0b111,
        "EQ" => 0b10111111,
        "CStrip" => 0b100110110111,
        "BiquadOneHalf" | "Density" | "Density2" | "BiquadPlus" | "Verbity2" | "CrunchCoat"
        | "Biquad" | "BiquadDouble" | "BiquadTriple" | "BiquadStereo" => 0b1110,
        "kRockstar" | "Chamber2" | "Verbity" | "BrightAmbience2" | "BrightAmbience3"
        | "Ensemble" | "DeRez2" => 0b1000,
        "PocketVerbs" => 0b1010,
        "BrightAmbience" | "Distance3" => 0b101,
        "X2Buss" => (1 << 10) - 1,
        "Pockey2" | "HighImpact" | "Channel5" | "Channel6" | "Channel7" | "Channel8"
        | "Channel9" | "ChannelX" | "EveryConsole" | "IronOxide5" => 0b110,
        "Dynamics4" | "Dynamics4Mono" | "Hermepass" | "Elliptical" | "Distance" | "ADClip8"
        | "Average" | "ChromeOxide" | "GrooveWear" | "Huge" | "CrunchyGrooveWear" | "Air3"
        | "Acceleration" | "Acceleration2" => 0b11,
        "Focus" => 0b11011,
        "TexturizeMS" => 0b100100,
        "AutoPan" => 0b1100,
        "YBandpass" | "YHighpass" | "YLowpass" | "YNotch" => 0b100110,
        "OrbitKick" | "OrbitKickMono" | "Ultralight" | "TapeDelay2" | "Galactic3" => 0b100000,
        "Ultralight2" | "kRockstar2" | "Chamber" | "kChamberAR" | "Galactic" => 0b10000,
        "PurestEcho" | "BiquadNonLin" => 0b11110,
        "ElectroHat" | "Vibrato" | "Fracture2" => 0b11100,
        "ADT" => 0b110101,
        "Ultralight3" => 0b11110000,
        "Noise" => 0b111001,
        "Disintegrate" => 0b11001,
        "Donut" | "Dubly2" => 0b1111111,
        "Dynamics" | "Dynamics3" | "Dynamics3Mono" | "DynamicsMono" => 0b1001,
        "Pop3" | "Pop3Mono" => 0b110011,
        "StoneFireComp" => 0b1110001000,
        _ => 0,
    }
}

#[test]
fn continuous_control_selection_excludes_menus() {
    let mut selected = 0;
    for d in airwindows_catalog::CATALOG {
        let bits = control_mask(d.name);
        for (index, knob) in d.params.iter().enumerate() {
            if bits & (1 << index) != 0 {
                assert_eq!(d.menu_steps(index), 0, "{} {}", d.name, knob.name);
                selected += 1;
            }
        }
    }
    assert_eq!(selected, 1334);
}
