use super::*;

const INPUT_GUARDS: &str = "inputSampleL = fpdL * 1.18e-17;\ninputSampleR = fpdR * 1.18e-17;\n";

#[test]
fn both_directions_of_the_stereo_link_are_required_in_each_path() {
    let name = "Pop3";
    let left = "if (popCompL > popCompR) popCompL -= (popCompL * compAttack);";
    let right = "if (popCompR > popCompL) popCompR -= (popCompR * compAttack);";
    let detector = "double compAttack = 1./(100.*overallscale);
                   double compRelease = 1./(200.*overallscale);
                   double gateRelease = 1./(300.*overallscale);
                   while (--sampleFrames >= 0)
                   inputSampleL = fpdL * 1.18e-17;
                   inputSampleR = fpdR * 1.18e-17;
                   if (fabs(inputSampleL) > compThresh)
                   if (fabs(inputSampleR) > compThresh)
                   if (fabs(inputSampleL) > gateThresh)
                   if (fabs(inputSampleR) > gateThresh)
                   if (popGate < 0.0)
                   popCompL = fmax(fmin(popCompL,1.0),0.0);
                   popCompR = fmax(fmin(popCompR,1.0),0.0);";
    let both = format!("{detector} {left} {right}");
    let left = format!("{detector} {left}");
    let right = format!("{detector} {right}");
    let mut source = paths(name, &both, &both);
    assert!(needs_correction(name, Profile::default()));
    apply_corrections(name, &mut source).unwrap();
    assert_eq!(source.matches("gateThresh==0. ||").count(), 4);
    assert!(!source.contains("1.18e-17"));
    assert_eq!(source.matches("fmax(popCompL, popCompR -").count(), 2);
    assert_eq!(source.matches("fmax(popCompR, popCompL -").count(), 2);
    for (single, double) in [(&*left, &*both), (&*both, &*right)] {
        let mut partial = paths(name, single, double);
        assert!(apply_corrections(name, &mut partial).is_err());
    }
}

#[test]
fn only_corrected_profiles_patch_both_precision_paths() {
    let name = "EveryConsole";
    let selector = "int console = (int) A*11.999; switch (console) {} if (outTrim != 1.0) {}";
    let mut source = paths(name, selector, selector);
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
    let method = "overallscale *= getSampleRate();
        double bpmTarget = (getSampleRate()*60.0)/((double)bpm*notes);
        if (bpm != currentBPM) {
            swagger = pow((0.5-fabs(step-0.5))*2.0,1.618033988749894) * 0.5 * accent;
        }
        double swing = (triplet+swagger)*bpmTarget*0.33333;
        (beatMax*1.618033988749894)
        if (beatCode > 0) beatAccent[1] = 0.9;
        int beatMax = beatTable[beatCode];
        barPos += 1.0;
        if (barPos>bpmTarget) {barPos=0.0;}
        if ((barPos < (pulseWidth+beatSwing[beatPos])) && (barPos > beatSwing[beatPos]))
        sinePos += inc;
        if (sinePos > 6.283185307179586) sinePos -= 6.283185307179586;
        inputSampleL = inputSampleR = sin(sin(sinePos)*inc*5.0);";
    let mut source = paths(name, method, method);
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
    assert_eq!(
        compact
            .matches("beatAccent[1]=(beatCode==0)?0.0:0.9;")
            .count(),
        2
    );
    assert_eq!(compact.matches("barPos-=period;").count(), 2);
    assert_eq!(compact.matches("}swagger=").count(), 2);
    assert_eq!(compact.matches("accent;doubleswing=").count(), 2);
}

#[test]
fn meltdown_interpolates_both_channels_in_both_precision_paths() {
    let method = "if (highestBufferGainL < 1.0-meltdown) highestBufferGainL = 1.0-meltdown;
        if (highestBufferGainL > 0.0) highestBufferGainL = 1.0/highestBufferGainL;
        if (highestBufferGainR < 1.0-meltdown) highestBufferGainR = 1.0-meltdown;
        if (highestBufferGainR > 0.0) highestBufferGainR = 1.0/highestBufferGainR;
        double rampGainL = highestBufferGainL;
        (double)((inFramesToProcess-sampleFrames)/highestGainPosL)
        (double)((inFramesToProcess-sampleFrames)/highestGainPosR)
        prevBufferGainL < fabs(*prescanL)
        prevBufferGainR < fabs(*prescanR)
        highestBufferGainL < fabs(*prescanL)
        highestBufferGainR < fabs(*prescanR)
        inputSampleL*rampGainL
        inputSampleR*rampGainR";
    let mut source = paths("Meltdown", method, method);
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
    use std::fmt::Write as _;
    let right = concat!(
        "targetposCL *= dynamicDivisor;\n",
        "\t\t\t\ttargetposCL += (inputpos * dynamicRemainder);\n",
        "\t\t\t\tcalcpos = pow((1.0/targetposCR),2);"
    );
    let left = right.replace("targetposCR", "targetposCL");
    let counter = "if (gcount < 0 || gcount > 499) {gcount = 499;}";
    let mut method = format!(
        "inputSampleR = *in2;\n{INPUT_GUARDS}{counter}\nif (ratioselector > 0) {{\n{left}\n{right}"
    );
    for stage in ["", "B", "C"] {
        for bank in ["A", "B"] {
            for sign in ["pos", "neg"] {
                for side in ["L", "R"] {
                    writeln!(
                        method,
                        "control{bank}{sign}{stage}{side} += (calc{sign}*remainder{stage});"
                    )
                    .unwrap();
                }
            }
        }
    }
    let mut source = paths("Logical4", &method, &method);
    apply_corrections("Logical4", &mut source)
        .expect("both right detector updates must be present");
    assert_eq!(source.matches("gcount >= 499) {gcount = 498;}").count(), 2);
    assert_eq!(source.matches("if (ratioselector <= 0)").count(), 2);
    assert_eq!(source.matches("if (ratioselector <= 1)").count(), 2);
    assert_eq!(source.matches(&left).count(), 2);
    assert_eq!(source.matches("targetposCR +=").count(), 2);
    assert_eq!(source.matches("=std::min(4.,control").count(), 32);
    assert_eq!(source.matches("=std::min(11.,control").count(), 16);
    assert_eq!(source.matches("quietL>2048").count(), 24);
    let missing = method.replace("controlBnegCR +=", "controlBnegCL +=");
    let mut source = paths("Logical4", &method, &missing);
    assert!(apply_corrections("Logical4", &mut source).is_err());
}

#[test]
fn fractional_taps_require_both_channels_in_each_precision() {
    let name = "GalacticVibe";
    let left = "int workingML = countM + offsetML;";
    let both = format!(
        "overallscale *= getSampleRate();
        vibM += (oldfpd*drift);
        {left} int workingMR = countM + offsetMR;
        //predelay that applies vibrato
        if (wet != 1.0) {{}}"
    );
    let mut source = paths(name, &both, &both);
    apply_corrections(name, &mut source).unwrap();
    assert_eq!(source.matches("motion.read(0,getSampleRate())").count(), 2);
    assert_eq!(source.matches("motion.read(1,getSampleRate())").count(), 2);

    let mut partial = paths(name, &both, &both.replace("countM + offsetMR;", "countM;"));
    assert!(apply_corrections(name, &mut partial).is_err());
}

#[test]
fn changed_source_is_an_error_even_when_only_one_path_matches() {
    let mut source = paths("EveryConsole", "int console = (int) A*11.999;", "");
    let err = apply_corrections("EveryConsole", &mut source)
        .expect_err("an incomplete patch must not produce references");
    assert_eq!(err.kind(), io::ErrorKind::InvalidData);
    assert!(err.to_string().contains("EveryConsole"));
    let incomplete = "a6ZAR[c6ZAR] = 0;";
    let mut matrix = paths("kStation", incomplete, incomplete);
    let err = apply_corrections("kStation", &mut matrix)
        .expect_err("each ZA write requires a corresponding read");
    assert_eq!(err.kind(), io::ErrorKind::InvalidData);
}

#[test]
fn compressor_edits_require_ordered_markers() {
    let start = "if (dCount < 1 || dCount > 5000) dCount=5000; double temp = inputSampleL;";
    let end = "if (output < 1.0)";
    let name = "Compresaturator";
    let mut malformed = paths(name, &format!("{end} {start}"), &format!("{start} {end}"));
    assert!(apply_corrections(name, &mut malformed).is_err());

    let double = format!(
        "{start}
        double randy = double(fpdL);
        if (bridgerectifier < 0.01) padFactorL *= 0.9999;
        dL[dCount + 5000] = dL[dCount] = overspill * satComp;
        padFactorL -= dL[dCount+lastWidthL];
        padFactorL -= dL[dCount+lastWidthL];
        if (padFactorL < 0) padFactorL = 0;
        randy = double(fpdR);
        if (bridgerectifier < 0.01) padFactorR *= 0.9999;
        dR[dCount + 5000] = dR[dCount] = overspill * satComp;
        padFactorR -= dR[dCount+lastWidthR];
        padFactorR -= dR[dCount+lastWidthR];
        if (padFactorR < 0) padFactorR = 0;
        dCount--; {end}"
    );
    let single = format!("int widestRange = C*C*C*5000; {start} //end pad R\n{end} dither");
    let mut source = paths(name, &single, &double);
    apply_corrections(name, &mut source).expect("both ordered envelope blocks are present");
    let (_, single_method, double_method) = vst_methods(name, &source).unwrap();
    assert!(single_method.contains("int widestRange = C*C*5000;"));
    assert!(single_method.contains("dither"));
    for method in [single_method, double_method] {
        for lane in ['L', 'R'] {
            let subtract = format!("padFactor{lane} -= d{lane}[dCount+lastWidth{lane}];");
            let mirror = format!("d{lane}[dCount + 5000] = d{lane}[dCount];");
            assert!(method.find(&subtract).unwrap() < method.find(&mirror).unwrap());
            assert_eq!(
                method
                    .matches(&format!("if (filled{lane}>=lastWidth{lane})"))
                    .count(),
                2
            );
            assert!(method.contains(&format!("quiet{lane} && fabs(d{lane}[dCount])<1.e-18")));
            assert!(method.contains(&format!("if (idle{lane}==lastWidth{lane} ||")));
            assert!(method.contains(&format!(
                "soft{lane}==lastWidth{lane} && padFactor{lane}>lastWidth{lane}*1.e-6"
            )));
        }
    }
    let missing = double.replace("if (padFactorR < 0)", "if (changed)");
    let mut source = paths(name, &single, &missing);
    let original = source.clone();
    assert!(apply_corrections(name, &mut source).is_err());
    assert_eq!(source, original);
}

#[test]
fn gain_and_word_size_corrections_touch_only_the_affected_method() {
    let single = "double drySampleL = inputSampleL;\nif (inputgain != 1.0)";
    let method =
        format!("inputSampleL = fpdL * 1.18e-17;\ninputSampleR = fpdR * 1.18e-17;\n{single}");
    let mut source = paths("Tape", &method, &method);
    apply_corrections("Tape", &mut source).expect("both Tape methods are present");
    let (_, updated, original) = vst_methods("Tape", &source).expect("distinct methods");
    assert!(updated.contains("if (inputgain < 1.0)"));
    assert!(updated.contains("if (inputgain > 1.0)"));
    assert!(original.contains(single));
    assert_eq!(source.matches("1.18e-37;").count(), 4);

    let original = "iirAmount += fabs(tight);";
    let mut single = original.to_owned();
    let mut double = single.clone();
    precision::apply("Lowpass2", &mut single, &mut double).expect("the offset is present");
    assert_eq!(single, original);
    assert!(double.is_empty());

    let mut missing = paths("DustBunny", "double inputSampleL;", "double inputSampleR;");
    let before = missing.clone();
    assert!(apply_corrections("DustBunny", &mut missing).is_err());
    assert_eq!(missing, before);
}

#[test]
fn bass_release_requires_every_phase_in_both_methods() {
    use std::fmt::Write as _;
    let mut method = String::from("clamp *= 0.00001;\n");
    for voice in ["iirHeadBump", "iirSubBump"] {
        for phase in ['A', 'B', 'C'] {
            let x = format!("{voice}{phase}");
            writeln!(
                method,
                "if ({x} > 0) {x} -= clamp;\nif ({x} < 0) {x} += clamp;"
            )
            .expect("write the reference method");
        }
    }
    method.push_str(INPUT_GUARDS);
    let mut source = paths("DubCenter", &method, &method);
    apply_corrections("DubCenter", &mut source).expect("all six phases are present");
    assert_eq!(source.matches("copysign(fmax").count(), 12);
    assert_eq!(source.matches("&iirSampleZ").count(), 2);

    let mut kit = paths("BassKit", &method, &method);
    apply_corrections("BassKit", &mut kit).expect("BassKit also has two sub filter pairs");
    for letter in ['A', 'B'] {
        assert!(!kit.contains(&format!("&iirDriveSample{letter}")));
    }
    for letter in ['C', 'D', 'E', 'F'] {
        assert_eq!(kit.matches(&format!("&iirDriveSample{letter}")).count(), 2);
    }

    let mut incomplete = paths(
        "DubCenter",
        &method,
        &method.replace("iirSubBumpB", "other"),
    );
    let before = incomplete.clone();
    assert!(apply_corrections("DubCenter", &mut incomplete).is_err());
    assert_eq!(incomplete, before);
}

fn paths(name: &str, single: &str, double: &str) -> String {
    format!(
        "void {name}::processReplacing(float **inputs) {{\n{single}\n}}\n\
             void {name}::processDoubleReplacing(double **inputs) {{\n{double}\n}}\n"
    )
}

#[test]
fn an_extra_edit_in_one_precision_cannot_hide_a_missing_edit_in_the_other() {
    let marker = "int console = (int) A*11.999;";
    let name = "EveryConsole";
    let twice = marker.repeat(2);
    for (single, double) in [(twice.as_str(), ""), ("", twice.as_str())] {
        let mut source = paths(name, single, double);
        let before = source.clone();
        let err = apply_corrections(name, &mut source).expect_err("unbalanced selector edits");
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert!(err.to_string().contains(name));
        assert_eq!(source, before);
    }
}

#[test]
fn a_matrix_stage_cannot_pair_a_write_with_the_next_precisions_read() {
    let write = "a6ZAR[c6ZAR] = inputSampleR; c6ZBR++; if (c6ZBR > d6ZB) c6ZBR = 0;";
    let read = "x = a6ZAR[c6ZAR-1];";
    let name = "kBeyond";
    let mut source = paths(name, write, &format!("{read} {write} {read}"));
    let before = source.clone();
    assert!(apply_corrections(name, &mut source).is_err());
    assert_eq!(source, before);
}

#[test]
fn partial_edits_leave_the_original_source_intact() {
    let name = "EveryConsole";
    let mut source = paths(name, "int console = (int) A*11.999;", "int console = 0;");
    let before = source.clone();
    assert!(apply_corrections(name, &mut source).is_err());
    assert_eq!(source, before);
}

#[test]
fn check_each_precision_even_when_protecting_unmodified_references() {
    let name = "StudioTan";
    let digit = "floor(benfordize);";
    let mut source = paths(name, &digit.repeat(4), &digit.repeat(4));
    clamp_digits(name, &mut source).unwrap();
    assert_eq!(source.matches("std::clamp<double>").count(), 8);
    let mut changed = paths(name, &digit.repeat(5), &digit.repeat(3));
    assert!(clamp_digits(name, &mut changed).is_err());
}

#[test]
fn third_points_are_reordered_once_per_channel_and_method() {
    let method = "overallscale *= getSampleRate();
        cycle++;
        if (fabs(hiIntensity) > 0.0001) {}
        if (fabs(tripletIntensity) > 0.0001) {}
        if (fabs(airIntensity) > 0.0001) {
            if (flop) {a = a + airFactorAL; b = b + airFactorAR;}
            else {a = a + airFactorBL; b = b + airFactorBR;}
        }
        if (drymix < 1.0) {drySampleL *= drymix; drySampleR *= drymix;}
        inputSampleL += drySampleL;
        lastRefL[2] = (lastRefL[0]+lastRefL[0]+inputSampleL)/3;
        lastRefL[1] = (lastRefL[0]+inputSampleL+inputSampleL)/3;
        lastRefR[2] = (lastRefR[0]+lastRefR[0]+inputSampleR)/3;
        lastRefR[1] = (lastRefR[0]+inputSampleR+inputSampleR)/3;";
    let mut source = paths("Air2", method, method);
    apply_corrections("Air2", &mut source).expect("both ramps must be complete");
    for channel in ['L', 'R'] {
        let slot = format!("lastRef{channel}");
        let first = format!("{slot}[1] = ({slot}[0]+{slot}[0]+inputSample{channel})/3;");
        let second =
            format!("{slot}[2] = ({slot}[0]+inputSample{channel}+inputSample{channel})/3;");
        assert_eq!(source.matches(&first).count(), 2);
        assert_eq!(source.matches(&second).count(), 2);
    }

    for marker in [
        "lastRefR[1] =",
        " + airFactorAL",
        "fabs(hiIntensity)",
        "fabs(tripletIntensity)",
        "fabs(airIntensity)",
    ] {
        let incomplete = method.replace(marker, "missing");
        let mut changed = paths("Air2", &incomplete, method);
        assert!(apply_corrections("Air2", &mut changed).is_err());
        assert_eq!(changed, paths("Air2", &incomplete, method));
    }
}

fn room_delay_markers() -> String {
    use std::fmt::Write;

    let mut source = String::new();
    for stage in 'A'..='Z' {
        for lane in ['L', 'R'] {
            writeln!(
                source,
                "if (delay{stage} > maxdelay{stage}) delay{stage} = maxdelay{stage}; //insanitycheck\n\t\t\t\tfor(count = alp{stage}{lane};"
            ).unwrap();
        }
    }
    source
}

#[test]
fn room_length_checks_cover_each_channel_before_clearing_history() {
    let mut source = room_delay_markers();
    // Two occurrences in the same channel cannot cover a missing clear.
    let mut bad = source.replace("alpZR;", "alpZL;");
    assert!(preserve_unchanged_delays(&mut bad).is_err());
    preserve_unchanged_delays(&mut source).unwrap();
    assert_eq!(source.matches("== previousDelay) break;").count(), 52);
}

#[test]
fn pocket_verbs_advances_the_oldest_feedback_tap_in_all_six_modes() {
    use std::fmt::Write;

    let name = "PocketVerbs";
    let mut method = String::new();
    for &(marker, _) in edits::for_processor(name) {
        writeln!(method, "{marker}").unwrap();
    }
    method.push_str(&room_delay_markers());
    method.push_str("wetness *= peakL; wetness *= peakR;");
    method.push_str("switch (verbtype)\n\t\t{}\nswitch (verbtype)\n\t\t{}\n");
    for mode in 0..6 {
        for ch in ['L', 'R'] {
            if matches!(mode, 0 | 1 | 5) {
                writeln!(method, "dZ{ch}[3] = dZ{ch}[2];").unwrap();
            }
            writeln!(method, "dZ{ch}[2] = dZ{ch}[1];").unwrap();
        }
    }
    let mut both = paths(name, &method, &method);
    apply_corrections(name, &mut both).unwrap();
    let (_, single, double) = vst_methods(name, &both).unwrap();
    for ch in ['L', 'R'] {
        let oldest = format!("dZ{ch}[3] = dZ{ch}[2];");
        let shift = format!("dZ{ch}[2] = dZ{ch}[1];");
        for path in [single, double] {
            assert_eq!(path.matches(&format!("{oldest} {shift}")).count(), 6);
        }
        for marker in [oldest, shift] {
            let incomplete = method.replacen(&marker, "", 1);
            for mut source in [
                paths(name, &method, &incomplete),
                paths(name, &incomplete, &method),
            ] {
                let before = source.clone();
                assert!(apply_corrections(name, &mut source).is_err());
                assert_eq!(source, before);
            }
        }
    }
}

#[test]
fn filter_reference_requires_both_precision_paths() {
    let name = "Cabs2";
    let method = "pow(fmax(A,0.002),overallscale);
    pow(B,overallscale+2.0); //the highpass
    if (hFreq > 0.0) {
        iirHAngleL[count] = (iirHAngleL[count]*x);
        iirHPositionL[count] = ((iirHPositionL[count]+x));
        iirHAngleR[count] = (iirHAngleR[count]*x);
        iirHPositionR[count] = ((iirHPositionR[count]+x));
    }
    if (lFreq < 1.0) {
        iirLAngleL[count] = (iirLAngleL[count]*x);
        iirLPositionL[count] = ((iirLPositionL[count]+x));
        iirLAngleR[count] = (iirLAngleR[count]*x);
        iirLPositionR[count] = ((iirLPositionR[count]+x));
    }";
    let mut source = paths(name, method, method);
    assert!(needs_correction(name, Profile::default()));
    assert!(!needs_correction(
        name,
        Profile {
            upstream: true,
            ..Profile::default()
        }
    ));
    apply_corrections(name, &mut source).expect("both paths");
    assert_eq!(source.matches("AngleDelays delays(").count(), 8);
    assert_eq!(source.matches("Ramp.follow(hFreq,").count(), 2);
    for band in ['L', 'H'] {
        for channel in ['L', 'R'] {
            for state in ["Position", "Angle"] {
                let term = format!("iir{band}{state}{channel}[count] * keep");
                assert_eq!(source.matches(&term).count(), 2);
            }
        }
    }
    for mut broken in [paths(name, method, ""), paths(name, "", method)] {
        assert!(apply_corrections(name, &mut broken).is_err());
    }
}

#[test]
fn mono_bass_correction_never_writes_a_right_channel() {
    let mut source = "rbSampleL = (rbSampleL * feedback);".to_owned();
    cuts::apply("ConsoleRMono", &mut source).expect("one mono history");
    assert!(source.contains("rbSampleL * keep"));
    assert!(!source.contains("rbSampleR"));
}

#[test]
fn control_startup_requires_every_history_in_each_method() {
    let name = "PurestConsole4";
    let cycle = "if (bezier[bezier_cycle] > bezierTrim) {bezier[bezier_cycle] = 0.0;";
    let end = "//end expensive control calculations";
    let left = "bezier[bezierGainL_C] = bezier[bezierGainL_B];";
    let right = "bezier[bezierGainR_C] = bezier[bezierGainR_B];";
    let setup = "/overallscale,0.00001) bezierRez = 0.99999999/stepped;";
    let loss = |lane: &str, ch: &str| {
        format!(
        "bip[bip_dv{lane}A] = dry{ch} - inputSample{ch};
        inputSample{ch} *= (1.0+(fabs(bip[bip_dv{lane}C])*0.0618)+(fabs(bip[bip_dv{lane}D])*-0.05982)+(fabs(bip_dvE)*0.0206));"
    )
    };
    let stereo = [loss("L", "L"), loss("R", "R")].concat();
    let method = format!(
        "{setup} while (--sampleFrames >= 0){{{stereo}{cycle}{left}{right}{end}\n}}{stereo}"
    );
    let mut source = paths(name, &method, &method);
    apply_corrections(name, &mut source).expect("both channels");
    assert_eq!(source.matches("controlsReady = true;").count(), 2);
    assert_eq!(source.matches("bezier_cycle == 2 * 4").count(), 2);
    assert_eq!(source.matches("lossR.apply").count(), 4);
    for missing in [method.replace(right, ""), method.replacen(&stereo, "", 1)] {
        let mut broken = paths(name, &method, &missing);
        assert!(apply_corrections(name, &mut broken).is_err());
    }

    let mut mono = method
        .replace("--sampleFrames >= 0", "nSampleFrames-- > 0")
        .replace(right, "")
        .replace(&stereo, &loss("", "L"));
    correct_au("PurestConsole4Mono", &mut mono).expect("one channel");
    assert!(mono.contains("bezier_cycle == 1 * 4"));
}

#[test]
fn console_correction_checks_both_sides_of_the_mode_switch() {
    let left = "bip[bip_dvLA] = dryL - inputSampleL;";
    let right = "bip[bip_dvRA] = dryR - inputSampleR;";
    let mut mono = format!("inputSampleL = fpdL * 1.18e-17;{left}{left}");
    limit_console_correction("ConsoleRMono", &mut mono).expect("mono encode and decode");
    assert_eq!(mono.matches("std::clamp").count(), 2);

    assert!(mono.contains("highestSample=fabs(inputSampleL)"));
    let input = "inputSampleR = fpdR * 1.18e-17;";
    let mut stereo = format!("{input}{left}{right}{left}{right}");
    limit_console_correction("ConsoleR", &mut stereo).expect("stereo encode and decode");
    assert_eq!(stereo.matches("std::clamp").count(), 4);
    assert!(stereo.contains("highestSample=fmax(fabs(inputSampleL),fabs(inputSampleR))"));
    let mut missing = format!("{input}{left}{right}{left}");
    assert!(
        limit_console_correction("ConsoleR", &mut format!("{left}{right}{left}{right}")).is_err()
    );
    assert!(limit_console_correction("ConsoleR", &mut missing).is_err());
}

#[test]
fn first_filter_response_checks_each_method_before_editing() {
    let name = "PurestDualPan";
    let body = &format!(
        "while (--sampleFrames >= 0) {{{INPUT_GUARDS} double temp = (double)sampleFrames/inFramesToProcess; }}"
    );
    let mut source = paths(name, body, body);
    apply_corrections(name, &mut source).expect("both precision paths");
    assert_eq!(
        source
            .matches("const bool interpolate = controlsReady;")
            .count(),
        2
    );
    for broken in [
        body.replace("while", "if"),
        body.replace("fpdR * 1.18e-17", "0."),
        body.repeat(2),
        body.replace("sampleFrames/", "other/"),
    ] {
        let original = paths(name, body, &broken);
        let mut changed = original.clone();
        assert!(apply_corrections(name, &mut changed).is_err());
        assert_eq!(original, changed);
    }
}

#[test]
fn hold_preserves_the_original_ramp_and_requires_both_precisions() {
    let name = "DeRez3";
    let method = "while (--sampleFrames >= 0) {
        double temp = (double)sampleFrames/inFramesToProcess;
        double rez = (rezA*temp)+(rezB*(1.0-temp));
        double bit = (bitA*temp)+(bitB*(1.0-temp));
        double wet = (wetA*temp)+(wetB*(1.0-temp));
    }";
    let mut both = paths(name, method, method);
    apply_corrections(name, &mut both).expect("all three ramps are present");
    for var in ["rez", "bit", "wet"] {
        let old = format!("({var}A*temp)+({var}B*(1.0-temp))");
        assert_eq!(both.matches(&old).count(), 2);
        assert_eq!(both.matches(&format!("{var}A == {var}B")).count(), 2);
        let missing = method.replace(&old, "0.");
        let original = paths(name, method, &missing);
        let mut partial = original.clone();
        assert!(apply_corrections(name, &mut partial).is_err());
        assert_eq!(partial, original);
    }
}

#[test]
fn mono_tape_keeps_the_drive_before_emphasis_and_after_hysteresis() {
    let drive = "inputSampleL *= inputGain;";
    let head = "hdbA[hdb_freq] = hz;\nhdbB[hdb_b2] = (1.0 - K / hdbB[hdb_reso] + K * K) * norm;";
    let windows = ["avg","post"].map(|bank|format!("if (slewsing > 31) {{}} if (slewsing > 15) {{}} if (slewsing > 7) {{}} if (slewsing > 3) {{}} if (slewsing > 1) {{{bank}2L[avgPos%2] = darkSampleL;}}")).join("\n");
    let emphasis = ["Enc","Dec"].map(|phase|format!(
        "iir{phase}L = (iir{phase}L * (1.0 - iir{phase}Freq)) + (inputSampleL * iir{phase}Freq);"
    )).join("\n");
    let original = format!(
        "inputSampleL = fpdL * 1.18e-17;\n{emphasis}\n{windows}\nfabs(lastDarkL-inputSampleL)*0.12*overallscale\n{head}\n{drive}\n//begin Left\n\t\t{drive}"
    );
    let mut corrected = original.clone();
    correct_au("ToTape9Mono", &mut corrected).expect("both drive stages");
    assert!(corrected.contains("inputSampleL = fpdL * 1.18e-37;"));
    assert!(corrected.ends_with(&format!("{drive}\n//begin Left\n\t\t{drive}")));
    assert_eq!(corrected.matches("moveHead(hdb").count(), 2);
    assert!(!corrected.contains("hdb_sR"));
    assert_eq!(corrected.matches("PoleDelay signal(").count(), 2);
    assert!(corrected.contains(&windows));
    assert!(corrected.contains("fabs(lastDarkL-inputSampleL)*0.12*overallscale"));
    assert!(correct_au("ToTape9Mono", &mut corrected).is_err());
    let mut duplicate_drive = format!("{original}\n//begin Left\n\t\t{drive}");
    assert!(correct_au("ToTape9Mono", &mut duplicate_drive).is_err());
    let mut missing_drive = original.replacen(drive, "", 1);
    assert!(correct_au("ToTape9Mono", &mut missing_drive).is_err());
    assert!(correct_au("ToTape9Mono", &mut original.repeat(2)).is_err());
}

#[test]
fn mono_ramps_use_the_au_frame_counter() {
    for name in ["Console9ChannelMono", "Console9BussMono"] {
        let mut source =
        "while (nSampleFrames-- > 0) { double temp = (double)nSampleFrames/inFramesToProcess; }"
            .to_owned();
        correct_au(name, &mut source).expect("mono AU");
        assert!(source.contains("controlsReady || nSampleFrames > 0;"));
        assert!(source.contains("interpolate ? (double)nSampleFrames/inFramesToProcess : 0.0;"));
    }
}

#[test]
fn mono_ring_keeps_its_au_clock_and_zero_input() {
    let method = "incA = incB; incB = pow(GetParameter( kParam_A ),5)/overallscale;
        while (nSampleFrames-- > 0) {
        if (fabs(inputSample)<1.18e-23) inputSample = fpd * 1.18e-17;
        double temp = (double)nSampleFrames/inFramesToProcess;
        double inc = (incA*temp)+(incB*(1.0-temp));
        sinePos += inc;
    }";
    let mut source = method.to_owned();
    correct_au("RingModulatorMono", &mut source).expect("mono AU");
    assert!(source.contains("interpolate ? (double)nSampleFrames/inFramesToProcess : 0.0;"));
    assert!(source.contains("inputSample = 0.0;"));
    assert!(source.contains("incA == incB ? incB"));
    let mut missing = method.replace("fpd * 1.18e-17", "0.");
    assert!(correct_au("RingModulatorMono", &mut missing).is_err());
}

#[test]
fn standalone_decoder_removal_requires_both_channels_in_double_only() {
    let left = "if (inputSampleL > 1.0) inputSampleL = 1.0;";
    standalone_input(&mut String::new(), Path::Single).expect("ordinary input");
    assert!(standalone_input(&mut left.to_owned(), Path::Single).is_err());
    assert!(standalone_input(&mut left.to_owned(), Path::Double).is_err());
}

#[test]
fn chase_correction_checks_both_control_updates_before_the_sample_loop() {
    let name = "VoiceTrick";
    let method = "double lowpassSpeed = 300 / (fabs( lastLowpass - lowpassChase)+1.0);
        lastLowpass = lowpassChase;
        while (--sampleFrames >= 0) {
            lowpassAmount = (((lowpassAmount*lowpassSpeed)+lowpassChase)/(lowpassSpeed+1.0));
        }";
    let mut method = method.to_string();
    for (code, count) in [('A', 6), ('B', 3), ('C', 3), ('D', 2), ('E', 2), ('F', 2)] {
        let state = format!("iirLowpass{code}");
        let line = format!(
            "{state} = ({state} * invLowpass) + (inputSample * lowpassAmount); inputSample = {state};"
        );
        method.push_str(&line.repeat(count));
    }
    let method = method.as_str();
    let mut source = paths(name, method, method);
    apply_corrections(name, &mut source).expect("both updates");
    assert_eq!(
        source
            .matches("chaseReady && lastLowpass != lowpassChase")
            .count(),
        2
    );
    let broken = method.replace("lastLowpass = lowpassChase;", "");
    let mut source = paths(name, method, &broken);
    let original = source.clone();
    assert!(apply_corrections(name, &mut source).is_err());
    assert_eq!(source, original);
}

#[test]
fn all_four_chorus_heads_are_checked_in_both_paths() {
    let name = "ChorusEnsemble";
    let one = "count = gcount + (int)floor(offset);";
    let banks = "airOddL = (airOddL - ((airOddL - airEvenL)/256.0)) / 1.0001;
        airEvenL = (airEvenL - ((airEvenL - airOddL)/256.0)) / 1.0001;
        airOddR = (airOddR - ((airOddR - airEvenR)/256.0)) / 1.0001;
        airEvenR = (airEvenR - ((airEvenR - airOddR)/256.0)) / 1.0001;";
    let heads = format!(
        "{one}
        ((dL[count]-dL[count+1])-(dL[count+1]-dL[count+2]))/50;
        ((dR[count]-dR[count+1])-(dR[count+1]-dR[count+2]))/50;"
    )
    .repeat(4);
    let method = format!(
        "speed *= overallscale;
        int loopLimit = (int)(totalsamples * 0.499);
        double range = pow(B,3) * loopLimit * 0.12;
        airFactorL = airPrevL - inputSampleL;
        airFactorR = airPrevR - inputSampleR;
        {banks} offset = start[0] + (modulation * sin(sweep));
        {heads} sweep += speed; if (wet !=1.0) {{}}"
    );
    assert!(needs_correction(name, Profile::default()));
    assert!(!needs_correction(
        name,
        Profile {
            upstream: true,
            ..Profile::default()
        }
    ));
    let mut source = paths(name, &method, &method);
    apply_corrections(name, &mut source).expect("four taps per method");
    assert_eq!(source.matches("offset = std::max(1.0, offset);").count(), 8);
    assert_eq!(source.matches("*= decay;").count(), 8);
    assert_eq!(source.matches("speed /= overallscale;").count(), 2);
    assert_eq!(source.matches("dR[count+3]").count(), 8);
    assert_eq!(source.matches("motion.select(").count(), 2);
    for partial in [
        method.replacen(one, "", 1),
        method.replacen("dR[count+2]", "missing", 1),
        method.replacen("airEvenR =", "missing =", 1),
    ] {
        let mut broken = paths(name, &method, &partial);
        let original = broken.clone();
        assert!(apply_corrections(name, &mut broken).is_err());
        assert_eq!(broken, original);
    }
}

fn add_nonlinear_space_markers(method: &mut String) {
    use std::fmt::Write as _;

    method.push_str(
        "drySampleR = inputSampleR;
                 drySampleL *= dryness; flip = !flip;
                 dpreR[onepre] = inputSampleR;
                 inputSampleL = (dpreL[onepre]);
                 mid -= dMid[allpasstemp]*constallpass;
                 dMid[oneMid] = mid;
                 side -= dSide[allpasstemp]*constallpass;
                 dSide[oneSide] = side;",
    );
    for c in 'A'..='Z' {
        writeln!(
            method,
            "tre{c}--; if (tre{c} < 0 || tre{c} > delay{c}) {{tre{c} = delay{c};}}"
        )
        .unwrap();
    }
    for (prefix, ch) in [("lowpassSample", 'L'), ("rowpassSample", 'R')] {
        writeln!(method, "verbout{ch} = verbout{ch} - iirSample{ch};").unwrap();
        for tap in [
            "AA", "BA", "CA", "DA", "E", "AB", "BB", "CB", "DB", "F", "G",
        ] {
            let state = format!("{prefix}{tap}");
            writeln!(method, "{state} = ({state} *").unwrap();
            if tap == "G" {
                writeln!(method, "inputSample{ch} = ({state} *").unwrap();
            } else {
                writeln!(method, "inputSample{ch} = {state};").unwrap();
            }
        }
    }
}

fn strip_markers(name: &str, method: &mut String) {
    use std::fmt::Write as _;
    method.push_str("if (fabs(inputSampleL)<1.18e-23)");
    if name == "CStrip" {
        method.push_str("if (fabs(inputSampleR)<1.18e-23)");
    }
    if name == "CStrip2" {
        method.push_str("if (engageCapacitor) {");
        for ch in ['L', 'R'] {
            for (code, count) in [('A', 6), ('B', 3), ('C', 3), ('D', 2), ('E', 2), ('F', 2)] {
                for (pass, amount, op) in [
                    ("Highpass", "highpassAmount", "-="),
                    ("Lowpass", "lowpassAmount", "="),
                ] {
                    let state = format!("iir{pass}{code}{ch}");
                    let line = format!(
                        "{state} = ({state} * (1.0-{amount})) + (inputSample{ch} * {amount}); inputSample{ch} {op} {state};"
                    );
                    method.push_str(&line.repeat(count));
                }
            }
        }
        method.push('}');
    } else {
        method.push_str("(((G*G*1570.0)+30.0)*1.0)/overallscale");
        for pass in ["Highpass", "Lowpass"] {
            writeln!(method, "if (engage{pass}) {{").unwrap();
            for ch in ['L', 'R'] {
                for code in [
                    "AA", "BA", "CA", "DA", "AB", "BB", "CB", "DB", "E", "F", "G",
                ] {
                    let state = format!("{}Sample{ch}{code}", pass.to_ascii_lowercase());
                    writeln!(method, "{state} = ({state} * (1 - k));").unwrap();
                }
            }
            method.push('}');
        }
    }
}

#[test]
fn timing_and_detector_changes_require_both_paths_and_preserve_the_raw_profile() {
    for name in [
        "PitchDelay",
        "TapeDelay2",
        "NonlinearSpace",
        "kCosmos",
        "BezEQ2",
        "Pop2",
        "ADClip8",
        "ADClip9",
        "TapeDelay",
        "TapeFat",
        "DigitalBlack",
        "ButterComp",
        "ButterComp2",
        "CStrip",
        "CStrip2",
    ] {
        assert!(needs_correction(name, Profile::default()));
        assert!(!needs_correction(
            name,
            Profile {
                upstream: true,
                ..Profile::default()
            }
        ));
        let mut method = edits::for_processor(name)
            .map(|&(marker, _)| marker)
            .collect::<Vec<_>>()
            .join("\n");
        if name == "BezEQ2" {
            method.insert_str(0, "bezA[bez_cycle] += derezA; double midR = CBAR;\nbezB[bez_cycle] += derezB; double bassR = CBAR;\n");
            for marker in [
                "bezA[bez_cycle]",
                "bezB[bez_cycle]",
                "double midR",
                "double bassR",
            ] {
                let partial = method.replacen(marker, "missing", 1);
                let mut broken = paths(name, &method, &partial);
                let original = broken.clone();
                assert!(apply_corrections(name, &mut broken).is_err());
                assert_eq!(broken, original);
            }
        }
        if name == "ADClip8" {
            method.insert_str(0, "double overshootL = 0.0;");
        }
        if name == "ADClip9" {
            method.insert_str(
                0,
                "switch (mode)\n//this is our output mode switch\ndouble overshootL = lastDryL;",
            );
            method.push_str("switch (mode)\n//this is our output mode switch");
        }
        if name == "DigitalBlack" {
            method.push_str("if (inputSampleL > 0) { } ZeroCrossL += 1; ZeroCrossR += 1;");
        }
        if name.starts_with("ButterComp") {
            method.push_str("if (inputSampleL > 0) if (inputSampleR > 0)");
        }
        if name == "ButterComp2" {
            method.push_str("lastOutputL = inputSampleL; lastOutputR = inputSampleR;");
        }
        if name == "Pop2" {
            use std::fmt::Write as _;
            method.push_str("attack=()*overallscale; release=()*overallscale;\n//begin ClipOnly2 stereo\n//end ClipOnly2");
            for ch in ["L", "R"] {
                for bank in ["A", "B"] {
                    let speed = format!("muSpeed{bank}{ch}");
                    writeln!(
                        method,
                        "sqrt(fabs({speed})) ({speed} * {speed}) ({speed} * {speed})"
                    )
                    .unwrap();
                    for _ in 0..2 {
                        writeln!(method, "{speed} = muNewSpeed{ch} / {speed};").unwrap();
                    }
                }
            }
        }
        if name == "NonlinearSpace" {
            add_nonlinear_space_markers(&mut method);
            for marker in ["treZ--", "allpasstemp", "dpreL[onepre]", "rowpassSampleG ="] {
                let partial = method.replacen(marker, "missing", 1);
                let mut broken = paths(name, &partial, &method);
                let original = broken.clone();
                assert!(apply_corrections(name, &mut broken).is_err());
                assert_eq!(broken, original);
            }
        }
        if matches!(name, "CStrip" | "CStrip2") {
            strip_markers(name, &mut method);
        }
        if name == "CStrip" {
            method.push_str(
                "if (engageTiming)\n\t\t{ pL[count+far]*farLevel pR[count+far]*farLevel }",
            );
            for suffix in ["L", "R"] {
                use std::fmt::Write as _;
                writeln!(
                    method,
                    "if (gate{suffix} == 0.0)\nif (gateroller{suffix} == 0.0)"
                )
                .unwrap();
                for _ in 0..4 {
                    writeln!(method, "gateroller{suffix} -= release;").unwrap();
                }
            }
        }
        if name == "kCosmos" {
            method.push_str(
                "
            overallscale *= getSampleRate();
            double inputSampleL = *in1;
            double drySampleL = inputSampleL;
            double drySampleR = inputSampleR;
            bez[bez_cycle] += derez;
            countZ++;
            inputSampleL = (inputSampleL * wet)+(drySampleL * (1.0-wet));",
            );
        }
        if matches!(name, "PitchDelay" | "TapeDelay2") {
            method.push_str(
                "overallscale *= getSampleRate();
                double K = tan(M_PI * regenFilterR[0]); double vibSpeed = 1.;
                while (--sampleFrames >= 0) {
                    double drySampleL = inputSampleL;",
            );
            if name == "TapeDelay2" {
                method.push_str("double drySampleR = inputSampleR;");
            }
            if name == "PitchDelay" {
                method.push_str(
                    "double speedL = baseSpeed; sweepL*vibDepth sweepOffsetL*vibDepth
                sweepR*vibDepth sweepOffsetR*vibDepth
                pos = floor(newTapB); inputSampleL += dL[pos]*tapAmplitudeB;
                pos = floor(newTapB); inputSampleR += dR[pos]*tapAmplitudeB;",
                );
            }
            method.push_str(
                "cycle++;
                    double tempSample = (newSample * regenFilterL[2]) + regenFilterL[7];
                    regenFilterL[8] = (newSample * regenFilterL[4]) - (tempSample * regenFilterL[6]);
                    regenFilterR[8] = (newSample * regenFilterR[4]) - (tempSample * regenFilterR[6]);
                    tempSample = (inputSampleL * outFilterL[2]) + outFilterL[7];
                    outFilterL[8] = (inputSampleL * outFilterL[4]) - (tempSample * outFilterL[6]);
                    outFilterR[8] = (inputSampleR * outFilterR[4]) - (tempSample * outFilterR[6]);
                    if (wet < 1.0) {}
                }",
            );
            for marker in [
                "overallscale *= getSampleRate();",
                "cycle++;",
                "if (wet < 1.0)",
                "regenFilterL[7]",
                "outFilterL[7]",
                "regenFilterL[6]",
                "regenFilterR[6]",
                "outFilterL[6]",
                "outFilterR[6]",
            ] {
                let partial = method.replacen(marker, "missing", 1);
                let mut broken = paths(name, &method, &partial);
                let original = broken.clone();
                assert!(apply_corrections(name, &mut broken).is_err());
                assert_eq!(broken, original);
            }
        }
        let mut source = paths(name, &method, &method);
        apply_corrections(name, &mut source).expect("both processing methods are present");
        let mut broken = paths(name, &method, "");
        let original = broken.clone();
        assert!(apply_corrections(name, &mut broken).is_err());
        assert_eq!(broken, original);
    }
}

#[test]
fn quantizer_and_monitor_corrections_require_the_original_control_paths() {
    let raw = Profile {
        upstream: true,
        ..Profile::default()
    };
    for name in [
        "StudioTan",
        "Ditherbox",
        "Monitoring",
        "Monitoring2",
        "Monitoring3",
    ] {
        assert!(!needs_correction(name, raw));
        assert!(header_edit(name, raw).is_none());
        assert!(needs_correction(name, Profile::default()));
        assert!(header_edit(name, Profile::default()).is_some());
        let mut changed = paths(name, "while (--sampleFrames >= 0)", "return;");
        let before = changed.clone();
        assert!(apply_corrections(name, &mut changed).is_err());
        assert_eq!(changed, before);
    }
    let mut reversed = paths("Ditherbox", "case 14: case 12:", "case 12: case 14:");
    assert!(apply_corrections("Ditherbox", &mut reversed).is_err());
}

#[test]
fn shelf_correction_checks_every_state_in_each_method() {
    use std::fmt::Write as _;

    let name = "Baxandall2";
    let mut method = String::from(
        "double trebleGain = 1.; double bassGain = 1.;\nwhile (--sampleFrames >= 0) {\n",
    );
    method.push_str(INPUT_GUARDS);
    for band in ["treble", "bass"] {
        for bank in ['A', 'B'] {
            for ch in ['L', 'R'] {
                for index in [7, 8] {
                    writeln!(
                        method,
                        "{band}{bank}{ch}[{index}] = (inputSample{ch} * 0.5);"
                    )
                    .unwrap();
                }
            }
        }
    }
    method.push_str("flip = !flip;}");
    assert!(needs_correction(name, Profile::default()));
    assert!(!needs_correction(
        name,
        Profile {
            upstream: true,
            ..Profile::default()
        }
    ));
    let mut all = paths(name, &method, &method);
    apply_corrections(name, &mut all).unwrap();
    assert_eq!(all.matches("static Shelf ").count(), 16);
    let missing = method.replace("bassBR[8]", "bassBR[7]");
    for mut input in [
        paths(name, &missing, &method),
        paths(name, &method, &missing),
    ] {
        let original = input.clone();
        assert!(apply_corrections(name, &mut input).is_err());
        assert_eq!(input, original);
    }
}

#[test]
fn both_pitch_directions_and_splice_sites_are_required() {
    let name = "TripleSpread";
    let mut method =
        String::from("if (lastwidth != width) {} positionL -= speed; positionR += speed;");
    for side in ['L', 'R'] {
        use std::fmt::Write as _;
        let splice = format!("position{side} = offset{side}[best]-sincezerocross{side};");
        writeln!(method,
        "p{side}[count+width] = p{side}[count] = (int)((inputSample{side}*8388352.0)); {splice} {splice} temp{side} /= 2;"
        ).expect("String writer");
    }
    method.push_str("fourthtempL = thirdtempL;");
    let mut valid = method.clone();
    shift::apply(name, &mut valid).expect("both pitch directions present");
    assert!(valid.contains("{speed, -speed}"));
    for broken in [
        method.replace("positionR += speed;", "positionR -= speed;"),
        method.replacen("offsetL[best]", "offsetR[best]", 1),
        method.replacen("lastwidth", "width", 1),
        method.replace("tempR /= 2;", "tempL /= 2;"),
    ] {
        let mut source = broken.clone();
        assert!(shift::apply(name, &mut source).is_err());
        assert_eq!(broken, source);
    }
}

#[test]
fn host_mix_checks_both_dry_captures_and_the_precision_boundary() {
    let name = "Doublelay";
    let method = "cycle++; double drySampleL = inputSampleL; double drySampleR = inputSampleR;
        inputSampleL = (inputSampleL * wet) + (drySampleL * (1.0-wet));
        inputSampleR = (inputSampleR * wet) + (drySampleR * (1.0-wet));
        //begin 32 bit stereo floating point dither";
    let apply = |source: &mut String| {
        host_mix::for_processor(name)
            .expect("doubler")
            .apply(name, source, Path::Single)
    };
    let mut ok = method.to_owned();
    apply(&mut ok).expect("complete mix");
    let (capture, blend) = ok.split_once("cycle++;").expect("internal clock");
    assert_eq!(capture.matches("double drySample").count(), 2);
    assert_eq!(blend.matches("1.0-wet").count(), 2);
    for mut broken in [
        method.replace("drySampleR", "drySampleL"),
        method.replace("32 bit", "64 bit"),
        method.replace("cycle++;", "cycle++; cycle++;"),
    ] {
        assert!(apply(&mut broken).is_err());
    }
}

#[test]
fn preponderant_needs_all_three_bands_in_both_precision_paths() {
    use std::fmt::Write as _;

    let name = "Preponderant";
    let mut method = String::from("while (--sampleFrames >= 0) {\n");
    for band in ['A', 'B', 'C'] {
        for (ch, a, b) in [('L', 7, 8), ('R', 9, 10)] {
            let f = format!("biquad{band}");
            writeln!(
                method,
                "tempSample{ch} = (inputSample{ch} * {f}[2]) + {f}[{a}];\n\t\t\
                 {f}[{a}] = -(tempSample{ch} * {f}[5]) + {f}[{b}]; //BANDPASS form\n\t\t\
                 {f}[{b}] = (inputSample{ch} * {f}[4]) - (tempSample{ch} * {f}[6]);"
            )
            .unwrap();
        }
    }
    for ch in ['L', 'R'] {
        writeln!(
            method,
            "quickness{ch} *= (1.0-chase);
             if (bassTrack{ch} > midTrack{ch})
             if (highBalance{ch} > 0.618033988749894848204586)"
        )
        .unwrap();
    }
    method.push('}');
    let mut source = paths(name, &method, &method);
    apply_corrections(name, &mut source).unwrap();
    assert_eq!(source.matches("if (!bandsQuiet").count(), 4);
    assert_eq!(source.matches("= bandpass(inputSample").count(), 12);
    let damaged = method.replace("biquadC[10]", "biquadC[8]");
    for mut source in [
        paths(name, &method, &damaged),
        paths(name, &damaged, &method),
    ] {
        let pristine = source.clone();
        assert!(apply_corrections(name, &mut source).is_err());
        assert_eq!(source, pristine);
    }
}

#[test]
fn both_z_highpass_guards_change_but_only_double_has_duplicate_trim() {
    use std::fmt::Write as _;
    let name = "ZHighpass";
    let mut common = String::from(
        "biquadA[0] = ((pow(B,4)*9500.0)/getSampleRate())+0.00076;\n\
        double trim = 0.1+(3.712*biquadA[0]);\n\
        while (--sampleFrames >= 0) {\ninputSampleL = fpdL * 1.18e-17;\ninputSampleR = fpdR * 1.18e-17;\n",
    );
    for bank in 'A'..='D' {
        let f = format!("biquad{bank}");
        for (i, lane) in [(7, 'L'), (11, 'R')] {
            writeln!(
                common,
                "{f}[{}] = {f}[{i}]; {f}[{i}] = inputSample{lane}; {f}[{}] = {f}[{}];",
                i + 1,
                i + 3,
                i + 2
            )
            .unwrap();
        }
    }
    let repeated = format!(
        "{common}inputSampleR -= iirSampleAR;\n\t\t\n\t\tif (inTrim != 1.0) {{inputSampleL *= inTrim; inputSampleR *= inTrim;}}"
    );
    let mut source = paths(name, &common, &repeated);
    apply_corrections(name, &mut source).unwrap();
    assert_eq!(source.matches(" * 1.18e-37;").count(), 4);
    assert!(!source.contains("inputSampleL *= inTrim;"));
    let missing = common.replace("fpdR * 1.18e-17", "0");
    for (single, double) in [
        (&common, &common),
        (&repeated, &repeated),
        (&missing, &repeated),
    ] {
        let mut broken = paths(name, single, double);
        let original = broken.clone();
        assert!(apply_corrections(name, &mut broken).is_err());
        assert_eq!(broken, original);
    }
}

#[test]
fn bright_ambience_requires_all_bank_conversions_in_both_methods() {
    let name = "BrightAmbience";
    let method = |banks| {
        format!(
            "int32_t temp; count = gcount; {} //begin L
            inputSampleL = (inputSampleL*(1-wet))+((double)(temp/(8388352.0*scale))*wet);
            //begin R
            inputSampleR = (inputSampleR*(1-wet))+((double)(temp/(8388352.0*scale))*wet);
            if (gcount < 0 || gcount > 12680) {{gcount = 12680;}}",
            "(int32_t)((double)temp/decay)".repeat(banks)
        )
    };
    let mut source = paths(name, &method(66), &method(66));
    apply_corrections(name, &mut source).unwrap();
    assert_eq!(source.matches("(int64_t)((double)temp/decay)").count(), 132);
    let mut missing = paths(name, &method(65), &method(67));
    let before = missing.clone();
    assert!(apply_corrections(name, &mut missing).is_err());
    assert_eq!(before, missing);
}

#[test]
fn de_essers_match_each_filter_lane_in_each_precision() {
    use std::fmt::Write as _;
    for name in ["DeBess", "DeEss"] {
        assert!(needs_correction(name, Profile::default()));
        assert!(!needs_correction(
            name,
            Profile {
                upstream: true,
                ..Profile::default()
            }
        ));
        let mut method = edits::for_processor(name)
            .map(|&(old, _)| old)
            .collect::<Vec<_>>()
            .join("\n");
        for lane in ["AL", "AR", "BL", "BR"] {
            write!(method, "\niirSample{lane} = (iirSample{lane} *").unwrap();
        }
        let mut valid = paths(name, &method, &method);
        apply_corrections(name, &mut valid).unwrap();
        assert_eq!(valid.matches("const double keep =").count(), 8);
        let short = method.replace("iirSampleBR = (iirSampleBR *", "missing");
        let mut broken = paths(name, &method, &short);
        let before = broken.clone();
        assert!(apply_corrections(name, &mut broken).is_err());
        assert_eq!(broken, before);
    }
}

#[test]
fn recovery_requires_both_precision_paths_and_preserves_the_mono_limit() {
    let method = "inputSampleL *= gain; inputSampleR *= gain;
        gain += sin((fabs(inputSampleR*4)>1)?4:fabs(inputSampleR*4))*pow(inputSampleR,4);";
    for name in ["curve", "Recurve"] {
        let mut source = paths(name, method, method);
        apply_corrections(name, &mut source).unwrap();
        assert_eq!(source.matches("recover_gain.update(").count(), 2);
        let mut broken = paths(name, method, "inputSampleL *= gain;");
        let original = broken.clone();
        assert!(apply_corrections(name, &mut broken).is_err());
        assert_eq!(broken, original);
    }

    let mut mono = String::from(
        "\tgain = 1.0;\nif (gain > 1.0) gain = 1.0;
        inputSample *= gain;
        gain += sin((fabs(inputSample*4)>1)?4:fabs(inputSample*4))*pow(inputSample,4);",
    );
    correct_au("curvemono", &mut mono).unwrap();
    assert_eq!(mono.matches("recoverGain = {};").count(), 1);
    assert!(mono.contains("if (gain > 1.0) gain = 1.0;\n"));
    assert!(mono.contains("recover_gain=recoverGain"));
}

#[test]
fn acceleration_retunes_both_channels_in_both_precisions() {
    let name = "Acceleration2";
    let block = "while (--sampleFrames >= 0) {
        double tempSample = (inputSampleL * biquadA[2]) + biquadA[7];
        tempSample = (inputSampleR * biquadA[2]) + biquadA[9];
        sL[0] = inputSampleL; sR[0] = inputSampleR;
    }";
    assert!(needs_correction(name, Profile::default()));
    assert!(!needs_correction(
        name,
        Profile {
            upstream: true,
            single: false
        }
    ));
    let mut source = paths(name, block, block);
    apply_corrections(name, &mut source).unwrap();
    assert_eq!(source.matches("retune(0, biquadA[5]").count(), 2);
    // Clocking Acceleration2 at 44.1 kHz retains its original
    // two-period spacing without a second fractional history.
    assert_eq!(
        source
            .matches("sL[0] = inputSampleL; sR[0] = inputSampleR;")
            .count(),
        2
    );
    assert!(!source.contains("flanksL"));
    let mut broken = paths(name, block, &block.replace("biquadA[9]", "biquadA[8]"));
    assert!(apply_corrections(name, &mut broken).is_err());
}

#[test]
fn curvature_checks_every_clock_branch_before_replacing_a_method() {
    let row = |step| {
        format!("if (cycleEnd == {step}) {{softL[0] = inputSampleL; softR[0] = inputSampleR;}}")
    };
    let method = [4, 2, 1].map(row).join("\n");
    let mut both = paths("Hype", &method, &method);
    apply_corrections("Hype", &mut both).expect("both methods have all three clocks");
    assert_eq!(both.matches("curveR.read(").count(), 2);
    // Only the Console8 input has a low-rate mode tied to its ultrasonic
    // filter. Standalone Hype still interpolates at 44.1 kHz.
    assert_eq!(both.matches("interval=getSampleRate()/48000.").count(), 2);
    let mut console = method.clone();
    grid::apply("Console8BussHype", &mut console).unwrap();
    assert!(console.contains("interval=getSampleRate()<=49000. ? 1. : getSampleRate()/48000."));
    for step in [1, 2, 4] {
        let incomplete = method.replace(&row(step), "");
        let original = paths("Hype", &method, &incomplete);
        let mut edited = original.clone();
        assert!(apply_corrections("Hype", &mut edited).is_err());
        assert_eq!(edited, original);
    }
}
