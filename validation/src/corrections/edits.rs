//! Literal edits to temporary copies of the original C++ methods.
type Edit = (&'static str, &'static str);

const QUIET_LEFT: (&str, &str) = ("inputSampleL = fpdL * 1.18e-17;", "inputSampleL = 0.0;");
const QUIET_RIGHT: (&str, &str) = ("inputSampleR = fpdR * 1.18e-17;", "inputSampleR = 0.0;");

pub(super) fn for_processor(name: &str) -> impl Iterator<Item = &'static Edit> {
    [
        block_state(name),
        feedback(name),
        reconstruction(name),
        envelopes(name),
        overload(name),
        delays(name),
        quiet_inputs(name),
        signal_history(name),
        quantization(name),
        channels(name),
        clock(name),
        timing(name),
        levels(name),
    ]
    .into_iter()
    .flatten()
}

fn block_state(name: &str) -> &'static [Edit] {
    match name {
        "Dynamics3" | "Dynamics3Mono" | "Dynamics4" | "Dynamics4Mono" => &[(
            "double bezRez =",
            "if (!detectorReady) {bezComp[bez_comp] = 1.0; detectorReady = true;}\n double bezRez =",
        )],
        // Both constructors already initialize chaseMax. A local with the
        // same name was shadowing the detector at the start of every call.
        "Surge" => &[("double chaseMax = 0.0;", "")],
        "SurgeMono" => &[("Float64 chaseMax = 0.0;", "")],
        // Move both original tap calculations inside the sample loop.
        "ResEQ" => &[
            ("while (--sampleFrames >= 0)\n    {", ""),
            (
                "//each process frame",
                "while (--sampleFrames >= 0) {\n    //each process frame",
            ),
        ],
        // Keep both full switch statements and the original divisor search.
        // The first frame sets all lengths. Size automation schedules one
        // stage per sample without restarting at Z on every new target.
        "PocketVerbs" => &[
            ("while (--sampleFrames >= 0)\n    {", ""),
            (
                "if (savedRoomsize != roomsize) {savedRoomsize = roomsize; countdown = 26;}",
                "if (roomsize > 1.0) roomsize = 1.0;
              bool starting = savedRoomsize < 0.0;
              if (savedRoomsize != roomsize) {savedRoomsize = roomsize; pendingStages = 26;}
              while (--sampleFrames >= 0) {
                wetness = wetnesstarget;
                int steps = starting ? 26 : 1;
                starting = false;
                while (pendingStages > 0 && steps-- > 0) {
                    if (countdown < 1) countdown = 26;
                    const int delays[] = {delayA, delayB, delayC, delayD, delayE, delayF,
                        delayG, delayH, delayI, delayJ, delayK, delayL, delayM,
                        delayN, delayO, delayP, delayQ, delayR, delayS, delayT,
                        delayU, delayV, delayW, delayX, delayY, delayZ};
                    int previousDelay = delays[countdown - 1];",
            ),
            (
                "countdown--; //every buffer we'll do one of the recalculations for prime buffer sizes",
                "countdown--; pendingStages--; }",
            ),
        ],
        "OneCornerClip" => &[
            (
                "double inputGain = pow(10.0,(((A*36.0)-12.0)/20.0));",
                "double inputGain = A == 1.0f/3.0f ? 1.0 : pow(10.0,(((A*36.0)-12.0)/20.0));",
            ),
            ("if (voicing == 0.618)", "if (D == 0.618f)"),
            // The phase-local targets live in the timing adapter.
            ("double posTargetL = posThreshold;", ""),
            ("double posTargetR = posThreshold;", ""),
            ("double negTargetL = negThreshold;", ""),
            ("double negTargetR = negThreshold;", ""),
        ],
        _ => &[],
    }
}

fn feedback(name: &str) -> &'static [Edit] {
    match name {
        "CreamCoat" | "CrunchCoat" => &[
            (
                "double drySampleR = inputSampleR;",
                "double drySampleR = inputSampleR;
                 if (fabs(*in1)<1.18e-23) inputSampleL = 0.;
                 if (fabs(*in2)<1.18e-23) inputSampleR = 0.;",
            ),
            (
                "feedbackPR = outMR - (outAR + outER + outIR);",
                "feedbackPR = outMR - (outAR + outER + outIR);
                 for (auto sample : {&feedbackAL, &feedbackBL, &feedbackCL, &feedbackDL,
                                     &feedbackDR, &feedbackHR, &feedbackLR, &feedbackPR}) {
                     if (fabs(*sample)<1.18e-23) *sample = 0.;
                 }",
            ),
        ],
        "kGuitarHall" | "kCathedral3" => &[(
            "if (bez[bez_cycle] > 1.0) {",
            "if (bez[bez_cycle] > 1.0) {
                const double targetDamping = pear;
                static double damping = targetDamping;
                damping = std::max(damping - 0.005, std::min(damping + 0.005, targetDamping));
                const double pear = damping;",
        )],
        "kPlate140" | "kPlate240" => &[(
            "double sbRebound = (pow(B,2)*24.448)+39.552;",
            "double sbRebound = std::min(63.96875, (pow(B,2)*24.448)+39.552);",
        )],
        "Biquad2" => &[
            (
                "double gain = average;",
                "static const double initial = frequencytarget;
                 static bool swept = false;
                 swept |= frequencytarget != initial;
                 static FilterHistory<int> priorMode;
                 int& previous=priorMode.get();
                 if(!previous) previous=type;
                 if (previous != type) {
                     // Resolve the outgoing filter into its next two residuals
                     // at the old cutoff, then set up the new input/output pairs.
                     const double b1 = biquad[5], b2 = biquad[6];
                     const double a1 = type == 1 ? 2*K*K*norm : type == 2 ? -2*norm : type == 3 ? 0. : b1;
                     const double a2 = type == 1 ? K*K*norm : type == 2 ? norm :
                         type == 3 ? -K/biquad[1]*norm : (1.+K*K)*norm;
                     for (int ch : {7,11}) {
                         double *p = biquad + ch;
                         const double z1 = biquad[3]*p[0]+biquad[4]*p[1]-b1*p[2]-b2*p[3];
                         const double z2 = biquad[4]*p[0]-b2*p[2];
                         const double norm2 = 1./(a2*a2 + b2*b2);
                         p[0] = a2*(z2*norm2);
                         p[2] = -b2*(z2*norm2);
                         const double pending = (z1 - a1*p[0] + b1*p[2])*norm2;
                         p[1] = a2*pending;
                         p[3] = -b2*pending;
                     }
                     previous = type;
                 }
                 average = std::max(1.0, average);
                 double gain = average;",
            ),
            ("double fasterchase = 1000 * overallscale;", "if (outputtarget == 0. && fabs(outputchase) < 1e-100) outputchase = 0.;
             if (wettarget == 0. && fabs(wetchase) < 1e-100) wetchase = 0.;
             double fasterchase = 1000 * overallscale;"),
            ("if (biquad[0] != frequencychase)", "const double lastK = K; if (biquad[0] != frequencychase)"),
            ("if (biquad[1] != resonancechase)", "if (swept && K < lastK) {
                for (int tap : {9, 13}) {
                    const double mean = (biquad[tap] + biquad[tap+1]) * 0.5;
                    const double slope = (biquad[tap] - biquad[tap+1]) * 0.5 * (K / lastK);
                    biquad[tap] = mean + slope;
                    biquad[tap+1] = mean - slope;
                }
             }
             if (K != lastK || biquad[1] != resonancechase)"),
        ],
        "BrightAmbience3" => &[
            (
                "feedbackA = sin(tempSample) * feedbackAmount;",
                r"static unsigned idleL=0;
            if (feedbackAmount!=0. || fabs(inputSampleL)>=1.18e-23) idleL=0;
            else if (idleL<2048) ++idleL;
            else figureL[7]=figureL[8]=0.;
            feedbackA = sin(tempSample) * feedbackAmount;
            if (fabs(feedbackA)<1.18e-23) feedbackA = 0.;",
            ),
            (
                "feedbackB = sin(tempSample) * feedbackAmount;",
                r"static unsigned idleR=0;
            if (feedbackAmount!=0. || fabs(inputSampleR)>=1.18e-23) idleR=0;
            else if (idleR<2048) ++idleR;
            else figureR[7]=figureR[8]=0.;
            feedbackB = sin(tempSample) * feedbackAmount;
            if (fabs(feedbackB)<1.18e-23) feedbackB = 0.;",
            ),
        ],
        "Echojam" => &[(
            "fPR = hDL*2.0f + hEL;",
            r"fPR = hDL*2.0f + hEL;
              for (double* f : {&fAL, &fBL, &fCL, &fDL, &fDR, &fHR, &fLR, &fPR})
                  if (fabs(*f) < 1.18e-23) *f = 0.;",
        )],
        "Aura" => &[
            (
                "double drySampleL;",
                "double drySampleL;
              const double feedback = pow(trim,2);
              double retained = 1.0 - fabs(feedback - priorFeedback);
              if (feedback > 0.99 && feedback > priorFeedback)
                  retained *= (1.0 - feedback) / (1.0 - fmax(0.99, priorFeedback));
              if (feedback != priorFeedback) {
                  previousVelocityL *= retained;
                  previousVelocityR *= retained;
                  for (int tap = 0; tap < 20; ++tap) {
                      bL[tap] *= retained;
                      bR[tap] *= retained;
                      if (fabs(bL[tap]) < 1.18e-23) bL[tap] = 0.0;
                      if (fabs(bR[tap]) < 1.18e-23) bR[tap] = 0.0;
                  }
                  priorFeedback = feedback;
              }",
            ),
            (
                "inputSampleR = *in2;",
                "inputSampleR = *in2;
              quietL = fabs(inputSampleL) < 1.18e-23 ? std::min(quietL + 1, 2049u) : 0;
              quietR = fabs(inputSampleR) < 1.18e-23 ? std::min(quietR + 1, 2049u) : 0;",
            ),
            (
                "-velocityL * pow(trim,2)",
                "-velocityL * (quietL > 2048 ? fmin(0.99, feedback) : feedback)",
            ),
            (
                "-velocityR * pow(trim,2)",
                "-velocityR * (quietR > 2048 ? fmin(0.99, feedback) : feedback)",
            ),
        ],
        "Dirt" | "Edge" => &[(
            "if (iirAmount < 0.00000001) iirAmount = 0.00000001;",
            "",
        )],
        "TakeCare" => &[(
            "vibDepth = (vibDepth*0.99)+(targetDepth*0.01);",
            "vibDepth = (vibDepth*0.99)+(targetDepth*0.01);
        if (vibDepth < 2.*std::numeric_limits<double>::min()) vibDepth=0.;",
        )],
        "FathomFive" => &[
            ("if (inputSampleL > 0)", "if ((dividerTrigger[0] == 0. ? inputSampleL : dividerTrigger[0]) > 0)"),
            ("if (inputSampleR > 0)", "if ((dividerTrigger[1] == 0. ? inputSampleR : dividerTrigger[1]) > 0)"),
            (
                "if (iirSampleLA > 0) iirSampleLA -= dcblock;\n\t\telse iirSampleLA += dcblock;",
                "iirSampleLA -= fmax(-dcblock, fmin(dcblock, iirSampleLA * 0.5));",
            ),
            (
                "if (iirSampleRA > 0) iirSampleRA -= dcblock;\n\t\telse iirSampleRA += dcblock;",
                "iirSampleRA -= fmax(-dcblock, fmin(dcblock, iirSampleRA * 0.5));",
            ),
        ],
        "kCosmos" => &[
            ("double feedbackSum = 0.0;", ""),
            (
                "if (derezB > 1.0) derezB = 1.0;",
                "if (derezB > 1.0) derezB = 1.0;
              if (derezA == 0.0) derezA = derezB;",
            ),
            (
                "double derez = (derezA*temp)+(derezB*(1.0-temp));",
                "static ControlRamp timing; double derez = timing.follow(derezB,int(getSampleRate()*0.002));",
            ),
        ],
        "TapeDelay2" => &[
            (
                "if (sweepL > 6.283185307179586) sweepL -= 6.283185307179586;",
                "if (sweepL > 12.566370614359172) sweepL = std::fmod(sweepL, 6.283185307179586);
              else if (sweepL > 6.283185307179586) sweepL -= 6.283185307179586;",
            ),
            (
                "if (sweepR > 6.283185307179586) sweepR -= 6.283185307179586;",
                "if (sweepR > 12.566370614359172) sweepR = std::fmod(sweepR, 6.283185307179586);
              else if (sweepR > 6.283185307179586) sweepR -= 6.283185307179586;",
            ),
        ],
        "PitchDelay" => &[
            ("double feedbackL = B*(3.0-fabs(regenSampleL*2.0));", ""),
            ("double feedbackR = B*(3.0-fabs(regenSampleR*2.0));", ""),
            (
                "double newSample = inputSampleL + (regenSampleL*feedbackL);",
                "double feedbackL = B*(3.0-fabs(regenSampleL*2.0));
              double newSample = inputSampleL + (regenSampleL*feedbackL);",
            ),
            (
                "newSample = inputSampleR + (regenSampleR*feedbackR);",
                "double feedbackR = B*(3.0-fabs(regenSampleR*2.0));
              newSample = inputSampleR + (regenSampleR*feedbackR);",
            ),
        ],
        // Keep the original feedback math and both clamps. Latch its input
        // after 256 stereo frames, independently of processReplacing calls.
        "NonlinearSpace" => &[
            (
                "nonlin *= 0.001;",
                "auto feedbackFrom = [&](double energy) { energy *= 0.001;",
            ),
            (
                "(nonlin * pow(((E*2.0)-1.0),3))",
                "(energy * pow(((E*2.0)-1.0),3))",
            ),
            ("nonlin = 0.0;", ""),
            (
                "if (tankfeedback < 0.4) tankfeedback = 0.4;",
                "if (tankfeedback < 0.4) tankfeedback = 0.4;
              return tankfeedback; };",
            ),
            ("double outcouple = 0.5 - tankfeedback;", ""),
            (
                "while (--sampleFrames >= 0)\n    {",
                "while (--sampleFrames >= 0) {
                double tankfeedback = feedbackFrom(lastEnergy);
                double outcouple = 0.5 - tankfeedback;",
            ),
            (
                "nonlin += fabs(verboutR);",
                "nonlin += fabs(verboutR);
              if (++energyFrames == 256) {
                  lastEnergy = nonlin;
                  nonlin = 0.0;
                  energyFrames = 0;
              }",
            ),
        ],
        _ => &[],
    }
}

// Upstream writes the two-thirds point into the first slot, but
// the host reads the slots forward. Only these 35 processors use
// the shared three-frame linear ramp.
fn reconstruction(name: &str) -> &'static [Edit] {
    match name {
        "Air2" | "BigAmp" | "BrightAmbience3" | "Cabs" | "Chamber" | "Chamber2" | "ClearCoat"
        | "CloudCoat" | "CrickBass" | "Doublelay" | "Energy2" | "FireAmp" | "Galactic"
        | "Galactic2" | "GrindAmp" | "IronOxideClassic2" | "LeadAmp" | "LilAmp" | "MV2"
        | "MidAmp" | "PitchDelay" | "StarChild2" | "StereoChorus" | "StereoDoubler"
        | "StereoEnsemble" | "TapeDelay2" | "Verbity" | "Verbity2" | "kCathedral"
        | "kCathedral2" | "kChamberAR" | "kPlateA" | "kPlateB" | "kPlateC" | "kPlateD" => &[
            (
                "lastRefL[2] = (lastRefL[0]+lastRefL[0]+inputSampleL)/3;",
                "lastRefL[1] = (lastRefL[0]+lastRefL[0]+inputSampleL)/3;",
            ),
            (
                "lastRefL[1] = (lastRefL[0]+inputSampleL+inputSampleL)/3;",
                "lastRefL[2] = (lastRefL[0]+inputSampleL+inputSampleL)/3;",
            ),
            (
                "lastRefR[2] = (lastRefR[0]+lastRefR[0]+inputSampleR)/3;",
                "lastRefR[1] = (lastRefR[0]+lastRefR[0]+inputSampleR)/3;",
            ),
            (
                "lastRefR[1] = (lastRefR[0]+inputSampleR+inputSampleR)/3;",
                "lastRefR[2] = (lastRefR[0]+inputSampleR+inputSampleR)/3;",
            ),
        ],
        _ => &[],
    }
}

fn envelopes(name: &str) -> &'static [Edit] {
    match name {
        "ConsoleX3Mono" => &[(
            "double ctrl = fmin(inputSampleL,sqrThresh*",
            "double ctrl = fmin(fabs(inputSampleL),sqrThresh*",
        )],
        // The double path supplies the stereo detector to both methods.
        // Delay only the mirror write, so the outgoing tap remains available
        // at width 5000 even as the current sample enters the running sum.
        "Compresaturator" => &[
            (
                "dL[dCount + 5000] = dL[dCount] = overspill * satComp;",
                "const double tapLimit = std::numeric_limits<float>::max(); dL[dCount] = std::clamp(overspill * satComp, -tapLimit, tapLimit);",
            ),
            (
                "if (padFactorL < 0) padFactorL = 0;",
                "dL[dCount + 5000] = dL[dCount]; if (padFactorL < 0) padFactorL = 0;",
            ),
            (
                "dR[dCount + 5000] = dR[dCount] = overspill * satComp;",
                "dR[dCount] = std::clamp(overspill * satComp, -tapLimit, tapLimit);",
            ),
            (
                "if (padFactorR < 0) padFactorR = 0;",
                "dR[dCount + 5000] = dR[dCount]; if (padFactorR < 0) padFactorR = 0;",
            ),
        ],
        "LRConvolve3" => &[(
            "modulate = (iirSample*smooth)+(modulate*(1.0-smooth));",
            "modulate = (iirSample*smooth)+(modulate*(1.0-smooth)); iirSample = modulate;",
        )],
        "CStrip" | "CStrip2" => &[
            (
                "targetposL += (inputpos * remainder);",
                "targetposL += (inputpos * remainder); if (targetposL < 0.5) targetposL = 0.5;",
            ),
            (
                "targetnegL += (inputneg * remainder);",
                "targetnegL += (inputneg * remainder); if (targetnegL < 0.5) targetnegL = 0.5;",
            ),
            (
                "targetposR += (inputpos * remainder);",
                "targetposR += (inputpos * remainder); if (targetposR < 0.5) targetposR = 0.5;",
            ),
            (
                "targetnegR += (inputneg * remainder);",
                "targetnegR += (inputneg * remainder); if (targetnegR < 0.5) targetnegR = 0.5;",
            ),
        ],
        "ButterComp" | "ButterComp2" => &[
            (
                "targetposL += (inputposL * remainder);",
                "targetposL += (inputposL * remainder); if (targetposL < 0.5) targetposL = 0.5;",
            ),
            (
                "targetnegL += (inputnegL * remainder);",
                "targetnegL += (inputnegL * remainder); if (targetnegL < 0.5) targetnegL = 0.5;",
            ),
            (
                "targetposR += (inputposR * remainder);",
                "targetposR += (inputposR * remainder); if (targetposR < 0.5) targetposR = 0.5;",
            ),
            (
                "targetnegR += (inputnegR * remainder);",
                "targetnegR += (inputnegR * remainder); if (targetnegR < 0.5) targetnegR = 0.5;",
            ),
        ],
        "Dynamics3Mono" => &[(
            "double ctrl = fmin(inputSampleL,",
            "double ctrl = fmin(fabs(inputSampleL),",
        )],
        "Cabs" => &[(
            "if (gcount < 0 || gcount > 10) gcount = 10;",
            "if (gcount < 0 || gcount >= 10) gcount = 9;",
        )],
        "BussColors4" => &[(
            "if (gcount < 0 || gcount > 44) gcount = 44;",
            "if (gcount < 0 || gcount >= 44) gcount = 43;",
        )],
        "Logical4" => &[
            (
                "if (gcount < 0 || gcount > 499) {gcount = 499;}",
                "if (gcount < 0 || gcount >= 499) {gcount = 498;}",
            ),
            (
                "if (ratioselector > 0) {",
                r"if (ratioselector <= 0) {
    bL[gcount+499] = bL[gcount] = 0.0;
    bR[gcount+499] = bR[gcount] = 0.0;
    controlBL = std::clamp(controlBL - bL[gcount+offsetB]/offsetB - 0.000001, 0.0, 1.0);
    controlBR = std::clamp(controlBR - bR[gcount+offsetB]/offsetB - 0.000001, 0.0, 1.0);
}
if (ratioselector <= 1) {
    cL[gcount+499] = cL[gcount] = 0.0;
    cR[gcount+499] = cR[gcount] = 0.0;
    controlCL = std::clamp(controlCL - cL[gcount+offsetC]/offsetC - 0.000001, 0.0, 1.0);
    controlCR = std::clamp(controlCR - cR[gcount+offsetC]/offsetC - 0.000001, 0.0, 1.0);
}
if (ratioselector > 0) {",
            ),
        ],
        "TransDesk" => &[(
            "if (gcount < 0 || gcount > 9) {gcount = 9;}",
            "if (gcount < 0 || gcount >= 9) {gcount = 8;}",
        )],
        "TubeDesk" => &[(
            "if (gcount < 0 || gcount > 2450) {gcount = 2450;}",
            "if (gcount < 0 || gcount >= 2450) {gcount = 2449;}",
        )],
        "Desk4" => &[(
            "if (gcount < 0 || gcount > 4900) {gcount = 4900;}",
            "if (gcount < 0 || gcount >= 4900) {gcount = 4899;}",
        )],
        "PowerSag" => &[(
            "if (gcount < 0 || gcount > 4000) {gcount = 4000;}",
            "if (gcount < 0 || gcount >= 4000) {gcount = 3999;}",
        )],
        // Sum directly in the test host. This checks the optimized Rust
        // tree independently, even when the active range changes.
        "PowerSag2" => &[
            ("controlL += dL[gcount];", "controlL = 0.0;"),
            ("controlR += dR[gcount];", "controlR = 0.0;"),
            (
                "controlL -= dL[gcount+offset-((gcount+offset > 16384)?16384:0)];",
                "for (int i=0; i<offset; ++i) controlL += dL[(gcount+i)%16385];",
            ),
            (
                "controlR -= dR[gcount+offset-((gcount+offset > 16384)?16384:0)];",
                "for (int i=0; i<offset; ++i) controlR += dR[(gcount+i)%16385];",
            ),
        ],
        "BrassRider" => &[
            (
                "drySampleL * clamp * wet * 16.0",
                "drySampleL * std::clamp(clamp,0.0,wet*8.0) * wet * 16.0",
            ),
            (
                "drySampleR * clamp * wet * 16.0",
                "drySampleR * std::clamp(clamp,0.0,wet*8.0) * wet * 16.0",
            ),
        ],
        _ => &[],
    }
}

/// The two channel passes update the same detector using the same statements.
pub(super) const BRASS_WINDOWS: &[Edit] = &[
    (
        "if (gcount < 0 || gcount > 40000) {gcount = 40000;}",
        "if (gcount < 0 || gcount >= 40000) {gcount = 39999;}",
    ),
    (
        "control += (d[gcount] / (offsetA+1));",
        "control += (d[gcount] / offsetA);",
    ),
    (
        "clamp += (e[gcount] / (offsetB+1));",
        "clamp += (e[gcount] / offsetB);",
    ),
    ("if (clamp > wet*8) clamp = wet*8;", ""),
];

fn delays(name: &str) -> &'static [Edit] {
    match name {
        "PitchNasty" => &[
            (
                "inputSampleL += (feedbackSampleL * feedback);",
                "if (fabs(*in1) < 1.18e-23) inputSampleL = 0.0;
                 if (fabs(*in2) < 1.18e-23) inputSampleR = 0.0;
             inputSampleL += (feedbackSampleL * feedback);",
            ),
            (
                "feedbackSampleL = inputSampleL;",
                "if (fabs(inputSampleL) < 1.18e-23) inputSampleL = 0.0;
             if (fabs(inputSampleR) < 1.18e-23) inputSampleR = 0.0;
             feedbackSampleL = inputSampleL;",
            ),
        ],
        "PhaseNudge" => &[
            (
                "if (fabs(maxdelay - maxdelayTarget) > 1500) maxdelay = maxdelayTarget;",
                r"static BypassFade phaseGate;
                 static double zeroL=0.,zeroR=0.;
                 const int requested=maxdelayTarget;
                 const double moving=phaseGate.follow(requested>0 || (maxdelay>1 && maxdelay!=9001),44100.);
                 if(maxdelay==1 && !moving) { one=0;dL[0]=zeroL;dR[0]=zeroR; }
                 const int maxdelayTarget=std::max(requested,int(moving>0.));
                 if (maxdelay == 9001) maxdelay = maxdelayTarget;
                 const double nextL=inputSampleL-zeroL*outallpass;
                 const double nextR=inputSampleR-zeroR*outallpass;",
            ),
            (
                "inputSampleR += (dR[one]);",
                r"inputSampleR += (dR[one]);
                 if(maxdelay==0) { zeroL=dL[0];zeroR=dR[0]; }
                 else {
                     zeroL=nextL; zeroR=nextR;
                     inputSampleL=inputSampleL*moving+nextL*(1.+outallpass)*(1.-moving);
                     inputSampleR=inputSampleR*moving+nextR*(1.+outallpass)*(1.-moving);
                 }",
            ),
        ],
        "BrightAmbience" => &[(
            "if (gcount < 0 || gcount > 12680) {gcount = 12680;}",
            "if (gcount < 0 || gcount >= 12680) {gcount = 12679;}",
        )],
        "NodeDither" => &[
            (
                "int offsetA = (int)((A*100) * overallscale);",
                "int offsetA = 1;
                 static double origin=0.;
                 double desired=fmax(1.,floor(A*100))*getSampleRate();",
            ),
            (
                "if (gcount < 0 || gcount > 2450) {gcount = 2450;}",
                "origin=fmod(origin+getSampleRate(),44100.);
                 offsetA=int((desired+origin)/44100.);
                 if (gcount < 0 || gcount >= 2450) {gcount = 2449;}",
            ),
        ],
        "ADClip7" => &[
            (
                "if (gcount < 0 || gcount > 11020) {gcount = 11020;}",
                "if (gcount < 0 || gcount >= 11020) {gcount = 11019;}",
            ),
            (
                "bL[count] = overshootL;",
                "bL[count] = std::min(overshootL, 0.5 * std::numeric_limits<float>::max());",
            ),
            (
                "bR[count] = overshootR;",
                "bR[count] = std::min(overshootR, 0.5 * std::numeric_limits<float>::max());",
            ),
        ],
        "StarChild" | "StarChild2" => &[
            (
                "if (dCount < 0 || dCount > 22050) {dCount = 22050;}",
                "if (dCount < 0 || dCount >= 32768) {dCount = 32767;}",
            ),
            ("d[dCount + 22050]", "d[dCount + 32768]"),
        ],
        "TapeDustFix" => &[(
            "if (wet < 1.0) {",
            "inputSampleL -= drySampleL / (1. + 1.4*rRange);
             inputSampleR -= drySampleR / (1. + 1.4*rRange);
             if (wet < 1.0) {",
        )],
        "TapeFat" | "TapeDelay" => &[
            ("int sumtotalL = 0;", "long long sumtotalL = 0;"),
            ("int sumtotalR = 0;", "long long sumtotalR = 0;"),
            (
                "if (gcount < 0 || gcount > 128) {gcount = 128;}",
                "if (gcount < 0 || gcount >= 128) {gcount = 127;}",
            ),
            (
                "switch (fatness)",
                r"static SettingFade depth;
                if (leanfat == 0.) depth = SettingFade{};
                else depth.follow(fatness,getSampleRate());
                auto average = [&](int fatness) {
                    sumtotalL = pL[count];
                    sumtotalR = pR[count];
                    switch (fatness)",
            ),
            (
                "floattotalR = (double)(sumtotalR/fatness+1);",
                r"floattotalR = (double)(sumtotalR/divisor);
                };
                average(depth.a < 0 ? fatness : depth.a);
                if (depth.a != depth.b) {
                    double l = floattotalL, r = floattotalR;
                    average(depth.b);
                    floattotalL = l + (floattotalL-l)*depth.mix;
                    floattotalR = r + (floattotalR-r)*depth.mix;
                }",
            ),
        ],
        "Hull" => &[
            ("bPointer += 2000;", "bPointer += 2001;"),
            ("bL[bPointer+2000]", "bL[bPointer+2001]"),
            ("bR[bPointer+2000]", "bR[bPointer+2001]"),
            (
                "double divisorA = 1.0/limitA;",
                "const double lengthA=hullSetting*2000.0+1.0; double divisorA=1./lengthA;",
            ),
            (
                "longAverageL *= divisorA;",
                "if (lengthA > limitA) {
                longAverageL += bL[bPointer+limitA] * (lengthA-limitA);
                longAverageR += bR[bPointer+limitA] * (lengthA-limitA);
            }
            longAverageL *= divisorA;",
            ),
            (
                "double divisorB = 1.0/limitB;",
                "const double lengthB=hullSetting*1000.0+1.0; double divisorB=1./lengthB;",
            ),
            (
                "shortAverageL *= divisorB;",
                "if (lengthB > limitB) {
                shortAverageL += bL[bPointer+limitB] * (lengthB-limitB);
                shortAverageR += bR[bPointer+limitB] * (lengthB-limitB);
            }
            shortAverageL *= divisorB;",
            ),
            (
                "double divisorC = 1.0/limitC;",
                "const double lengthC=std::min(45.,sqrt(hullSetting*2000.0)+1.0); double divisorC=1./lengthC;",
            ),
            (
                "shortestAverageL *= divisorC;",
                "if (lengthC > limitC) {
                shortestAverageL += cL[cPointer+limitC] * (lengthC-limitC);
                shortestAverageR += cR[cPointer+limitC] * (lengthC-limitC);
            }
            shortestAverageL *= divisorC;",
            ),
        ],
        _ => &[],
    }
}

fn quiet_inputs(name: &str) -> &'static [Edit] {
    match name {
        "BrightAmbience3" | "MV" | "MV2" | "PitchDelay" | "Echojam" => &[(
            "double drySampleR = inputSampleR;",
            "double drySampleR = inputSampleR;
             if (fabs(*in1) < 1.18e-23) inputSampleL = 0.0;
             if (fabs(*in2) < 1.18e-23) inputSampleR = 0.0;",
        )],
        "ADT"
        | "Dark"
        | "Beam"
        | "NotJustAnotherDither"
        | "RawGlitters"
        | "RawTimbers"
        | "LRConvolve"
        | "LRConvolve2"
        | "SquareRoot"
        | "SweetWide"
        | "TapeDelay"
        | "TapeFat"
        | "ADClip9"
        | "Pockey"
        | "Deckwrecka"
        | "ToTape5"
        | "XBandpass"
        | "RingModulator" => &[QUIET_LEFT, QUIET_RIGHT],
        "Dynamics3Mono" | "Dynamics4Mono" | "ConsoleX3Mono" | "ToTape7Mono" | "ToTape8Mono" => &[(
            "inputSampleL = fpd * 1.18e-17;",
            "inputSampleL = fpd * 1.18e-37;",
        )],
        "ToTape9Mono" | "ConsoleRMono" => &[(
            "inputSampleL = fpdL * 1.18e-17;",
            "inputSampleL = fpdL * 1.18e-37;",
        )],
        "Pop3Mono" | "OrbitKickMono" | "Pressure4Mono" | "PyewacketMono" => &[(
            "inputSample = fpd * 1.18e-17;",
            "inputSample = fpd * 1.18e-37;",
        )],
        "RingModulatorMono" => &[("inputSample = fpd * 1.18e-17;", "inputSample = 0.0;")],
        "Highpass2" | "Lowpass2" => &[(
            "if (iirAmount < 0.0000001)",
            "if (iirAmount > 0.0 && iirAmount < 0.0000001)",
        )],
        "DeRez" | "DeRez2" => &[
            ("inputSampleL = fpdL * 1.18e-17;", "inputSampleL = *in1;"),
            ("inputSampleR = fpdR * 1.18e-17;", "inputSampleR = *in2;"),
            (
                "if (incrementB > 0.0005)",
                "const double driveL = crushExcitation(inputSampleL);
                 const double driveR = crushExcitation(inputSampleR);
                 if (incrementB > 0.0005)",
            ),
            (
                "inputSampleL *= (1.0 - incrementB);",
                "inputSampleL *= (1.0 - incrementB)*driveL;",
            ),
            (
                "inputSampleR *= (1.0 - incrementB);",
                "inputSampleR *= (1.0 - incrementB)*driveR;",
            ),
        ],
        "XLowpass" => &[
            QUIET_LEFT,
            QUIET_RIGHT,
            (
                "double drySampleR = inputSampleR;",
                r"double drySampleR = inputSampleR;
        // This test process has one instance and one precision.
        static unsigned silent[2]{};
        static double active[2]{};
        auto feedback = [&](int channel, double input) {
            const double signal = fabs(input)*16777216.;
            const double t = std::clamp(signal-1.,0.,1.);
            unsigned& frames = silent[channel];
            frames = signal < 2. ? std::min(frames+1,2049u) : 0;
            double &live = active[channel];
            if (frames>2048) live -= 1./256.;
            live = fmax(live, t*t*(3.-2.*t));
            return 1. - (1.-live)*(1.-1./clipFactor);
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
        "PointyGuitar"
        | "PunchyGuitar"
        | "ChimeyGuitar"
        | "ChimeyDeluxe"
        | "ChimeyGuitar2"
        | "PointyDeluxe"
        | "PointyDeluxe2"
        | "PunchyDeluxe"
        | "PunchyDeluxe2"
        | "ZLowpass"
        | "ZNotch"
        | "ZHighpass"
        | "ZBandpass"
        | "XRegion"
        | "ZRegion"
        | "ZRegion2"
        | "ZBandpass2"
        | "ZHighpass2"
        | "ZLowpass2"
        | "ZNotch2"
        | "LRConvolve3"
        | "Dubly"
        | "Dubly2"
        | "Dubly3"
        | "IronOxide5"
        | "IronOxideClassic"
        | "IronOxideClassic2"
        | "ToTape6"
        | "ToTape7"
        | "ToTape8"
        | "ToTape9"
        | "ADClip7"
        | "ADClip8"
        | "Fracture2"
        | "Tape"
        | "FromTape"
        | "Dattorro"
        | "Donut"
        | "Suzan"
        | "VerbSixes"
        | "kBeyond"
        | "kCathedral4"
        | "kAlienSpaceship"
        | "kStation"
        | "kCathedral5"
        | "kGuitarHall2"
        | "VerbSevens"
        | "VerbThic"
        | "VerbTiny"
        | "ClearCoat"
        | "CloudCoat"
        | "kCosmos"
        | "kCyberCity"
        | "kRockstar"
        | "kRockstar2"
        | "kWoodRoom"
        | "Ultralight"
        | "Ultralight2"
        | "Ultralight3"
        | "Infinity"
        | "Infinity2"
        | "BigAmp"
        | "FireAmp"
        | "GrindAmp"
        | "LeadAmp"
        | "LilAmp"
        | "MidAmp"
        | "CrickBass"
        | "ZOutputStage"
        | "ZAcidLowpass"
        | "Cabs"
        | "Pop3"
        | "StoneFireComp"
        | "ConsoleXPre"
        | "ConsoleXChannel"
        | "ConsoleXBuss"
        | "Dynamics3"
        | "ConsoleX3"
        | "Density"
        | "Density2"
        | "Edge"
        | "XNotch"
        | "MultiBandDistortion"
        | "ConsoleX2Pre"
        | "ConsoleX2Channel"
        | "Monitoring"
        | "Monitoring2"
        | "Monitoring3"
        | "Air"
        | "Air3"
        | "Air4"
        | "AngleEQ"
        | "Apicolypse"
        | "Balanced"
        | "BassDrive"
        | "Baxandall"
        | "Baxandall2"
        | "Baxandall3"
        | "BezEQ3"
        | "BezEQ4"
        | "Biquad2"
        | "BiquadDouble"
        | "BiquadTriple"
        | "BlockParty"
        | "BussColors4"
        | "CStrip"
        | "CStrip2"
        | "Calibre"
        | "Cider"
        | "ConsoleHBuss"
        | "ConsoleHChannel"
        | "ConsoleHPre"
        | "ConsoleLAChannel"
        | "ConsoleMCChannel"
        | "ConsoleMDChannel"
        | "ConsoleR"
        | "ConsoleX2Buss"
        | "Crystal"
        | "Dirt"
        | "Distortion"
        | "Drive"
        | "DrumSlam"
        | "DubCenter"
        | "DubPlate2"
        | "Dynamics4"
        | "EQ"
        | "Elation"
        | "EveryTrim"
        | "FatEQ"
        | "Fracture"
        | "HardVacuum"
        | "HipCrush"
        | "Hypersoft"
        | "Logical4"
        | "Loud"
        | "Luxor"
        | "MackEQ"
        | "Mackity"
        | "NCSeventeen"
        | "Neverland"
        | "OneCornerClip"
        | "OrbitKick"
        | "Podcast"
        | "PodcastDeluxe"
        | "Point"
        | "Pop"
        | "Pop2"
        | "Precious"
        | "Pressure4"
        | "Pressure5"
        | "PurestDualPan"
        | "PurestFade"
        | "PurestGain"
        | "PurestSaturation"
        | "PurestSquish"
        | "Pyewacket"
        | "Shape"
        | "SmoothEQ"
        | "SmoothEQ2"
        | "Spiral3"
        | "Stonefire"
        | "SubTight"
        | "TapeHack2"
        | "Thunder"
        | "Weave"
        | "X2Buss"
        | "YBandpass"
        | "YHighpass"
        | "YLowpass"
        | "YNotBandpass"
        | "YNotHighpass"
        | "YNotLowpass"
        | "YNotNotch"
        | "YNotch"
        | "DubSub2" => &[
            (
                "inputSampleL = fpdL * 1.18e-17;",
                "inputSampleL = fpdL * 1.18e-37;",
            ),
            (
                "inputSampleR = fpdR * 1.18e-17;",
                "inputSampleR = fpdR * 1.18e-37;",
            ),
        ],
        _ => &[],
    }
}

fn signal_history(name: &str) -> &'static [Edit] {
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
    const SOFT_GATE: Edit = (
        "if (gate < 1.0)",
        r"const auto releaseClosedGate = [](double sample, double coefficient) {
            if (coefficient >= 0.00002) return sample;
            if (fabs(sample) < 1e-30) return 0.0;
            const double depth = 1.0 - coefficient / 0.00002;
            return sample * (1.0 - depth * depth / 128.0);
        };
        if (gate < 1.0)",
    );
    const SOFT_GATE_LEFT: Edit = (
        "storedL[0] = storedL[1] + (diffL * gate);",
        "storedL[0] = releaseClosedGate(storedL[1] + (diffL * gate), gate);",
    );
    match name {
        "SoftGateMono" => &[SOFT_GATE, SOFT_GATE_LEFT],
        "SoftGate" => &[
            SOFT_GATE,
            SOFT_GATE_LEFT,
            (
                "storedR[0] = storedR[1] + (diffR * gate);",
                "storedR[0] = releaseClosedGate(storedR[1] + (diffR * gate), gate);",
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
                "if (inputSampleL < 0) {",
                "static double inputSampleLFloor = 0.;
                 const bool inputSampleLNegative = inputSampleL < -inputSampleLFloor;
                 inputSampleLFloor=fabs(inputSampleL)/32768.;
                 if (inputSampleLNegative) {",
            ),
            (
                "if (inputSampleR < 0) {",
                "static double inputSampleRFloor = 0.;
                 const bool inputSampleRNegative = inputSampleR < -inputSampleRFloor;
                 inputSampleRFloor=fabs(inputSampleR)/32768.;
                 if (inputSampleRNegative) {",
            ),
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
                "if (mid < 0) {",
                "static double midFloor = 0.;
                 const bool midNegative = mid < -midFloor;
                 midFloor=fabs(mid)/32768.;
                 if (midNegative) {",
            ),
            (
                "if (side < 0) {",
                "static double sideFloor = 0.;
                 const bool sideNegative = side < -sideFloor;
                 sideFloor=fabs(side)/32768.;
                 if (sideNegative) {",
            ),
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
            ("int x = xLimit; x >= 0", "int x = 8; x >= 0"),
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
        "Slew4" => &[
            ("slewCount > 619315200", "slewCount >= 619315200"),
            (
                "sustainSlewL *= 0.9;",
                "sustainSlewL = sustainSlewL < std::numeric_limits<double>::min() / 0.9 ? 0.0 : sustainSlewL * 0.9;",
            ),
            (
                "sustainSlewR *= 0.9;",
                "sustainSlewR = sustainSlewR < std::numeric_limits<double>::min() / 0.9 ? 0.0 : sustainSlewR * 0.9;",
            ),
            (
                "double depthTrim = depthAmt - (double)z;",
                "double depthTrim = depthAmt - (double)z; const double leftDepth = depthTrim;",
            ),
            (
                "(inputSampleL*(1.0-depthTrim))+(remainderSampleL*depthTrim)",
                "(inputSampleL*(1.0-leftDepth))+(remainderSampleL*leftDepth)",
            ),
        ],
        _ => &[],
    }
}

fn quantization(name: &str) -> &'static [Edit] {
    // Only NJAD rescales the sample immediately after bounding noise shaping.
    const NJAD_LEFT: (&str, &str) = (
        "noiseShapingL = -fabs(inputSampleL);\n\t\t\t\tinputSampleL /= 8388608.0;",
        "noiseShapingL = -fabs(inputSampleL);\n\t\t\t\tinputSampleL = outputSample / 8388608.0;",
    );
    match name {
        "Righteous4" => &[(
            "if (bitDepth == 3) {",
            "if (bitDepth == 3) { noiseShapingL=noiseShapingR=0.;",
        )],
        "Dark" | "Beam" => &[
            (
                "if (outScale < 8.0) outScale = 8.0;",
                r"if (outScale < 8.0) outScale = 8.0;
             if (scaleFactor != previousScale) {
                 for (float& x : lastSampleL) x = 0.f;
                 for (float& x : lastSampleR) x = 0.f;
                 previousScale = scaleFactor;
             }",
            ),
            (
                "else inputSampleL = quantB;",
                r"else inputSampleL = quantB;
             if (float(fabs(*in1) * double(outScale)) >= 0.5f) idleL = 0;
             else if (idleL < unsigned(2048.*slopeRate/44100.)) ++idleL;
             else {
                 for (float& x : lastSampleL) x = 0.f;
                 inputSampleL = 0.;
             }",
            ),
            (
                "else inputSampleR = quantB;",
                r"else inputSampleR = quantB;
             if (float(fabs(*in2) * double(outScale)) >= 0.5f) idleR = 0;
             else if (idleR < unsigned(2048.*slopeRate/44100.)) ++idleR;
             else {
                 for (float& x : lastSampleR) x = 0.f;
                 inputSampleR = 0.;
             }",
            ),
        ],
        "Channel5" => &[
            (
                "//highpass section",
                r"if (fabs(iirSampleLA)<1.18e-23) iirSampleLA=0.;
             if (fabs(iirSampleLB)<1.18e-23) iirSampleLB=0.;
             if (fabs(iirSampleRA)<1.18e-23) iirSampleRA=0.;
             if (fabs(iirSampleRB)<1.18e-23) iirSampleRB=0.;",
            ),
            (
                "fpTemp = inputSampleL;",
                "fpTemp = (inputSampleL += output == 0. ? 0. : fpNShapeL);",
            ),
            (
                "fpTemp = inputSampleR;",
                "fpTemp = (inputSampleR += output == 0. ? 0. : fpNShapeR);",
            ),
            (
                "fpNShapeL += (inputSampleL-fpTemp);",
                "fpNShapeL = inputSampleL-fpTemp;",
            ),
            (
                "fpNShapeR += (inputSampleR-fpTemp);",
                "fpNShapeR = inputSampleR-fpTemp;",
            ),
            (
                "inputSampleL += fpNShapeL;",
                "if (fabs(fpNShapeL)<1.18e-23) fpNShapeL=0.;",
            ),
            (
                "inputSampleR += fpNShapeR;",
                "if (fabs(fpNShapeR)<1.18e-23) fpNShapeR=0.;",
            ),
            ("fpNShapeL *= 0.999999;", ""),
            ("fpNShapeR *= 0.999999;", ""),
        ],
        "Monitoring3" => &[
            (
                "quantA = floor(shapedSampleL);",
                "quantA = std::clamp<double>(floor(shapedSampleL), INT32_MIN, INT32_MAX);",
            ),
            (
                "quantA = floor(shapedSampleR);",
                "quantA = std::clamp<double>(floor(shapedSampleR), INT32_MIN, INT32_MAX);",
            ),
            (
                "quantB = floor(shapedSampleL+1.0);",
                "quantB = std::clamp<double>(floor(shapedSampleL+1.0), INT32_MIN, INT32_MAX);",
            ),
            (
                "quantB = floor(shapedSampleR+1.0);",
                "quantB = std::clamp<double>(floor(shapedSampleR+1.0), INT32_MIN, INT32_MAX);",
            ),
            (
                "(floor(shapedSampleL) - inputSampleL)",
                "(quantA - inputSampleL)",
            ),
            (
                "(floor(shapedSampleR) - inputSampleR)",
                "(quantA - inputSampleR)",
            ),
        ],
        "DitherFloat" => &[
            (
                "double inputSampleL = *in1 + (gain-1);",
                "static ControlRamp amount;
              static MenuFade fade;
              double mix=amount.follow(blend,int(getSampleRate()*.002));
              auto beforeL=fpdL, beforeR=fpdR;
              auto output=fade.render<true>(floatOffset,getSampleRate(),[&](int bits) {
                  fpdL=beforeL; fpdR=beforeR;
                  const double offset=bits==floatOffset?gain:std::ldexp(1.,bits);
                  const double gain=offset, blend=mix;
                  double inputSampleL = *in1 + (gain-1);",
            ),
            (
                "*out1 = inputSampleL - (gain-1);",
                "return MenuFade::Frame{inputSampleL-(gain-1),inputSampleR-(gain-1)}; });",
            ),
            (
                "*out2 = inputSampleR - (gain-1);",
                "*out1=output[0]; *out2=output[1];",
            ),
            (
                "int expon; frexpf",
                r"auto addNoise = [gain](double& x, double amount) {
                  const double top = std::numeric_limits<float>::max();
                  if (!std::isfinite(float(x))) { x = gain-1.; return; }
                  if (fabs(float(x)) < top) x = std::min(top, x+amount);
             };
             int expon; frexpf",
            ),
            (
                "inputSampleL += (fpdL*3.4e-36l*pow(2,expon+62)* blend);",
                "addNoise(inputSampleL, fpdL*3.4e-36l*pow(2,expon+62)*blend);",
            ),
            (
                "inputSampleR += (fpdR*3.4e-36l*pow(2,expon+62)* blend);",
                "addNoise(inputSampleR, fpdR*3.4e-36l*pow(2,expon+62)*blend);",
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
        _ => &[],
    }
}

fn channels(name: &str) -> &'static [Edit] {
    match name {
        "Shape" | "PurestWarm2" => &[(
            "fixA[fix_sL1] = 0.0;\n\tfixA[fix_sL2] = 0.0;\n\tfixA[fix_sR1] = 0.0;\n\tfixA[fix_sR2] = 0.0;",
            "// The filter starts at zero once per instance.",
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
            "bezThresh = bezier[bezierThresh];
            invDry = bezier[bezierRatio];
            sqrThresh = sqrt(bezThresh);
            if (!compBypass && bezThresh > 0.0) {",
        )],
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
            ("if (monitoring > 0.49999) {", "if (monitoring > 0.) {"),
            (
                "inputSampleL = *in1 - inputSampleL;",
                "inputSampleL = inputSampleL*(1.-monitoring)+(*in1-inputSampleL)*double(monitoring);",
            ),
            (
                "inputSampleR = *in2 - inputSampleR;",
                "inputSampleR = inputSampleR*(1.-monitoring)+(*in2-inputSampleR)*double(monitoring);",
            ),
            // Retain all 40 samples and explicitly terminate the
            // current window. Keep the upstream slope calculations.
            (
                "for (int x = sharpness; x > 0; x--)",
                "for (int x = 40; x > 0; x--)",
            ),
            (
                "mL[1] = (sL[1]-sL[2])",
                "mL[(int)sharpness] = mR[(int)sharpness] = 0.0; mL[1] = (sL[1]-sL[2])",
            ),
            (
                "if (ratioAL > 1.0) inputSampleL = iirSampleBL+",
                "if (ratioBL > 1.0) inputSampleL = iirSampleBL+",
            ),
            (
                "if (ratioAR > 1.0) inputSampleR = iirSampleBR+",
                "if (ratioBR > 1.0) inputSampleR = iirSampleBR+",
            ),
        ],
        _ => &[],
    }
}

fn clock(name: &str) -> &'static [Edit] {
    match name {
        "CrunchCoat" => &[(
            "cycle += (derez+lastVerb);",
            "cycle = std::max(0.,std::min(2.,cycle + (derez+lastVerb)));",
        )],
        // The constructor is outside the two render methods. Only the
        // startup value can ever fall outside the cycle speed range.
        "AutoPan" => &[(
            "double drift = (pow(A,4)*0.01)/overallscale;",
            "if (oldfpd == 429496.7295) oldfpd = 0.4294967295;
             double drift = (pow(A,4)*0.01)/overallscale;",
        )],
        "SoftClock" | "SoftClock2" | "SoftClock3" => &[
            (
                "sinePos += inc;",
                "if (inc < sqrt(std::numeric_limits<double>::min())) inc = 0.0; sinePos += inc;",
            ),
            (
                "int beatMax = beatTable[beatCode];",
                "int beatMax = beatTable[beatCode];
        const double units = bpm * notes;
        const double period = getSampleRate() * 60.0;
        if (units != previousUnits) {
            barPos = (barPos / previousUnits) * units;
            previousUnits = units;
        }",
            ),
            ("barPos += 1.0;", "barPos += units;"),
            ("if (barPos>bpmTarget)", "if (barPos >= period)"),
            (
                "barPos=0.0;",
                "barPos -= period;
                if (barPos >= units) barPos = 0.0;",
            ),
            (
                "barPos < (pulseWidth+beatSwing[beatPos])",
                "barPos < (pulseWidth+beatSwing[beatPos])*units",
            ),
            (
                "barPos > beatSwing[beatPos]",
                "barPos > beatSwing[beatPos]*units",
            ),
            (
                "(beatMax*1.618033988749894)",
                "(std::max(beatMax, 1)*1.618033988749894)",
            ),
            (
                "if (beatCode > 0) beatAccent[1] = ",
                "beatAccent[1] = (beatCode == 0) ? 0.0 : ",
            ),
        ],
        _ => &[],
    }
}

fn timing(name: &str) -> &'static [Edit] {
    match name {
        "LRFlipTimer" | "MSFlipTimer" => &[
            ("uint32_t time = (uint32_t)", "double time = "),
            ("uint32_t transition = (uint32_t)", "double transition = "),
            (
                "tick++;\n\t\tif (tick > time*2) tick = 0;",
                r"if (time != interval) {
                if (interval > 0) this->tick *= time/interval;
                interval = time;
            }
            age++;
            if (++this->tick >= time) {
                this->tick -= time;
                age = this->tick;
                reversed = !reversed;
            }
            const double tick = (reversed ? time : 0.0) + fmin(age, transition);",
            ),
        ],
        "TapeDelay" => &[
            (
                "chase += abs(maxdelay - targetdelay);",
                "storedelayL = fabs(storedelayL)<1.18e-23 ? 0. : std::clamp(storedelayL,-4.,4.);
                 storedelayR = fabs(storedelayR)<1.18e-23 ? 0. : std::clamp(storedelayR,-4.,4.);
                 chase += abs(maxdelay - targetdelay);",
            ),
            (
                "maxdelay += 1; delay += 1;",
                "maxdelay += 1; dL[maxdelay] = dR[maxdelay] = 0.0; delay += 1;",
            ),
        ],
        // Supply a hold for a positive onset without changing the counter
        // that measures the actual negative part of the waveform.
        "DigitalBlack" => &[
            (
                "if (gaterollerL < ZeroCrossL) gaterollerL = ZeroCrossL;",
                "gaterollerL = fmax(gaterollerL, fmax(1.0, ZeroCrossL));",
            ),
            (
                "if (gaterollerR < ZeroCrossR) gaterollerR = ZeroCrossR;",
                "gaterollerR = fmax(gaterollerR, fmax(1.0, ZeroCrossR));",
            ),
        ],
        "SampleUndelay" => &[
            ("count < 16385;", "count < 19646;"),
            (
                "(50.0 + GetParameter( kParam_One )) * (44.1*overallscale)",
                "(50.0 + GetParameter( kParam_One )) * 44100.0 / 1000.0",
            ),
            (
                "if (offset > 16380) offset = 16380;",
                "if (offset > 4510) offset = 4510;",
            ),
            ("int maxtime = 16382;", "int maxtime = 19645;"),
            (
                "double drySample = inputSample;",
                "const double halfWindow = GetSampleRate()/20.0;
                 const int center = int(std::round(halfWindow));
                 const bool exact = fabs(halfWindow-center) <= 4.*std::numeric_limits<double>::epsilon()*halfWindow;
                 const int support = GetSampleRate() < 70000 ? 12 : 3;
                 const int hostDelay = exact ? center : int(std::ceil(halfWindow))+support;",
            ),
            (
                "p[count] = inputSample;",
                "p[count] = inputSample; double drySample = p[(count+hostDelay)%(maxtime+1)];",
            ),
        ],
        // Keep both upstream interpolators. Align the dry, low-mid and
        // bass bands to the longest combined delay before applying gains.
        "BezEQ2" => &[
            ("aL[countA] = inputSampleL;", "aL[countA] = *in1;"),
            ("aR[countA] = inputSampleR;", "aR[countA] = *in2;"),
            (
                "countA++; if (countA < 0 || countA > midDelay) countA = 0;",
                "int dry = (countA + predelay - 4094) % predelay; countA = (countA+1) % predelay;",
            ),
            ("aL[countA-((countA > midDelay)?midDelay+1:0)]", "aL[dry]"),
            ("aR[countA-((countA > midDelay)?midDelay+1:0)]", "aR[dry]"),
            ("double trebleL = inputSampleL - midL;", ""),
            ("double trebleR = inputSampleR - midR;", ""),
            (
                "if (midGain > 0.0001) {\n\t\t\tmidL += (trebleL*(trebleGain/midGain));\n\t\t\tmidR += (trebleR*(trebleGain/midGain));\n\t\t}",
                "",
            ),
            (
                "countB++; if (countB < 0 || countB > bassDelay) countB = 0;",
                "static AlignedBand body, base;
                 static double lowL[predelay] = {}, lowR[predelay] = {};
                 lowL[countB] = bassL; lowR[countB] = bassR;
                 body.advance(4094-midDelay,getSampleRate());
                 base.advance(4094-midDelay-bassDelay,getSampleRate());
                 bassL = base.read(lowL,countB);
                 bassR = base.read(lowR,countB);",
            ),
            (
                "bL[countB-((countB > bassDelay)?bassDelay+1:0)]",
                "body.read(bL,countB)",
            ),
            (
                "bR[countB-((countB > bassDelay)?bassDelay+1:0)]",
                "body.read(bR,countB)",
            ),
            ("midL -= bassL;", "countB = (countB+1) % predelay;"),
            ("midR -= bassR;", ""),
            (
                "inputSampleL = (bassL*bassGain) + (midL*midGain);",
                "inputSampleL = inputSampleL*trebleGain + midL*(midGain-trebleGain) + bassL*(bassGain-midGain);",
            ),
            (
                "inputSampleR = (bassR*bassGain) + (midR*midGain);",
                "inputSampleR = inputSampleR*trebleGain + midR*(midGain-trebleGain) + bassR*(bassGain-midGain);",
            ),
        ],
        "Pop2" => &[
            (
                "double drySampleL = inputSampleL;",
                "double drySampleL = pendingL[dryIndex];pendingL[dryIndex] = inputSampleL;",
            ),
            (
                "double drySampleR = inputSampleR;",
                "double drySampleR = pendingR[dryIndex];pendingR[dryIndex] = inputSampleR;dryIndex=(dryIndex+1)%unsigned(ceil(getSampleRate()/44100.));",
            ),
        ],
        // Keep the original cascaded clippers and independent overshoot
        // monitor. Index the control history by the age of each sample.
        "ADClip8" => &[
            (
                "for (int stage = 0; stage < stageSetting; stage++) {",
                r"for (int age = 6; age > 0; --age) history[age] = history[age-1];
                history[0] = {mode, mode == 3 ? 0 : stageSetting, inputGain, ceiling, 0., 0.};
                for (int stage = 0; stage < 6; stage++) {
                    double priorL = delayL[stage], priorR = delayR[stage];
                    delayL[stage] = inputSampleL; delayR[stage] = inputSampleR;
                    double inputGain = history[stage].gain;",
            ),
            (
                "//same as slew clippage",
                "if (stage >= history[stage].stages) inputSampleL = inputSampleR = 0.;",
            ),
            (
                "lastSampleR[stage] = intermediateR[0][stage];",
                r"lastSampleR[stage] = intermediateR[0][stage];
                if (stage >= history[stage+1].stages) {
                    inputSampleL = priorL; inputSampleR = priorR;
                }",
            ),
            (
                "switch (mode)",
                r"history[0].overL = overshootL; history[0].overR = overshootR;
                overshootL = history[6].overL; overshootR = history[6].overR;
                switch (history[6].mode)",
            ),
            (
                "inputSampleL /= inputGain;",
                "inputSampleL /= history[6].gain;",
            ),
            (
                "inputSampleR /= inputGain;",
                "inputSampleR /= history[6].gain;",
            ),
            (
                "inputSampleL *= ceiling;",
                "inputSampleL *= history[6].ceiling;",
            ),
            (
                "inputSampleR *= ceiling;",
                "inputSampleR *= history[6].ceiling;",
            ),
        ],
        // A gate with no preceding negative half-cycle needs a hold time.
        // The timing ring must also receive samples at zero delay.
        "CStrip" => &[
            // Store the samples that passed the gate, before the
            // high-pass and compressor. This feeds the treble EQ.
            (
                "flip = !flip;",
                "lastSampleL=inputSampleL; lastSampleR=inputSampleR; flip = !flip;",
            ),
            (
                "if (WasNegativeL == true)",
                "if (WasNegativeL || ZeroCrossL == 0)",
            ),
            (
                "if (WasNegativeR == true)",
                "if (WasNegativeR || ZeroCrossR == 0)",
            ),
            (
                "if (offset > 0.0) engageTiming = true;",
                "engageTiming = true;",
            ),
        ],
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
        // Interpolate gain with a floating-point fraction up to each peak.
        "Meltdown" => &[
            (
                "if (highestBufferGainL < 1.0-meltdown) highestBufferGainL = 1.0-meltdown;",
                "const double rawPeakL = highestBufferGainL;",
            ),
            (
                "if (highestBufferGainL > 0.0) highestBufferGainL = 1.0/highestBufferGainL;",
                "",
            ),
            (
                "if (highestBufferGainR < 1.0-meltdown) highestBufferGainR = 1.0-meltdown;",
                "const double rawPeakR = highestBufferGainR;",
            ),
            (
                "if (highestBufferGainR > 0.0) highestBufferGainR = 1.0/highestBufferGainR;",
                "",
            ),
            (
                "double rampGainL = highestBufferGainL;",
                r"meltdown = meltdownMix[inFramesToProcess - sampleFrames - 1];
            highestBufferGainL = fmax(rawPeakL,1.-meltdown);
            highestBufferGainR = fmax(rawPeakR,1.-meltdown);
            if (highestBufferGainL > 0.) highestBufferGainL = 1./highestBufferGainL;
            if (highestBufferGainR > 0.) highestBufferGainR = 1./highestBufferGainR;
            double rampGainL = highestBufferGainL;",
            ),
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
        _ => &[],
    }
}

// Keep amplitude-dependent processing in the intended signal domain.
fn overload(name: &str) -> &'static [Edit] {
    match name {
        // Reset both alternating lanes even when a single sample
        // separates expansion from compression.
        "Point" => &[
            (
                "inputSampleL *= nibnobFactor;",
                r"auto expand = [](double x, double gain) {
                    const double y = x*gain;
                    if (gain <= 2. || fabs(y) <= 0.5) return y;
                    const double relative = 2.*fabs(x);
                    const double overlap = fmax(0.,1.-gain*fabs(relative-0.5));
                    const double knee = fmax(0.5,relative) + overlap*overlap/(4.*gain);
                    return fabs(y) <= knee ? y : copysign(2.*knee-knee*knee/fabs(y), y);
                };
                if (B == 0.5f) {
                    nobAL = nibAL;
                    nobBL = nibBL;
                    nibnobFactor = 1.0;
                }
                inputSampleL = expand(inputSampleL, nibnobFactor);",
            ),
            (
                "inputSampleR *= nibnobFactor;",
                r"if (B == 0.5f) {
                    nobAR = nibAR;
                    nobBR = nibBR;
                    nibnobFactor = 1.0;
                }
                inputSampleR = expand(inputSampleR, nibnobFactor);",
            ),
            (
                "*out1 = inputSampleL;",
                "*out1 = A == 0.5f && B == 0.5f ? *in1 : inputSampleL;",
            ),
            (
                "*out2 = inputSampleR;",
                "*out2 = A == 0.5f && B == 0.5f ? *in2 : inputSampleR;",
            ),
        ],
        "ConsoleX2Pre" => &[
            (
                "inputSampleL = inputSampleL * gain;",
                r"inputSampleL *= gain;
                if (fabs(inputSampleL) > 8.0)
                    inputSampleL = copysign(16.0 - 64.0 / fabs(inputSampleL), inputSampleL);",
            ),
            (
                "inputSampleR = inputSampleR * gain;",
                r"inputSampleR *= gain;
                if (fabs(inputSampleR) > 8.0)
                    inputSampleR = copysign(16.0 - 64.0 / fabs(inputSampleR), inputSampleR);",
            ),
        ],
        _ => &[],
    }
}

fn levels(name: &str) -> &'static [Edit] {
    match name {
        "PurestGain" | "PurestFade" => &[
            ("chasespeed *= 0.9999;",
             "const double lastGain = gainchase, lastFade = gainBchase;
              chasespeed *= 0.9999;"),
            ("outputgain = gainchase * gainBchase;",
             "gainchase = fmin(gainchase,lastGain*pow(10.,.005*(44100./getSampleRate())));
              if (targetgain == 1. && targetBgain == 1.
                  && lastGain == gainchase && lastFade == gainBchase) {
                  gainchase = 1.; gainBchase = 1.;
              }
              if (gainBchase < 2.0 * std::numeric_limits<double>::min() / (1.18e-37 * 0.01)) gainBchase = 0.;
              outputgain = gainchase * gainBchase;"),
        ],
        "ADClip9" => &[
            (
                "//end ClipOnly3 as a little, compressed chunk that can be dropped into code",
                r"// One effect instance and one precision per reference process.
                const double drive = mode == 2 ? match : inputGain;
                static double previousDrive = drive;
                // Match the maximum transition gain of the reference ClipOnly3.
                const double expansion = 0.94 / 0.9085097;
                const double delayedGain = previousDrive;
                previousDrive = drive;
                inputSampleL = std::clamp(inputSampleL, -(expansion*fabs(overshootL)), (expansion*fabs(overshootL)));
                inputSampleR = std::clamp(inputSampleR, -(expansion*fabs(overshootR)), (expansion*fabs(overshootR)));",
            ),
            (
                "inputSampleL /= match; inputSampleR /= match;",
                "inputSampleL /= delayedGain; inputSampleR /= delayedGain;",
            ),
            (
                "(inputSampleL-overshootL)/inputGain",
                "(inputSampleL-overshootL)/delayedGain",
            ),
            (
                "(inputSampleR-overshootR)/inputGain",
                "(inputSampleR-overshootR)/delayedGain",
            ),
        ],
        // Remove the +1 DC offset in both processors. Only the feedback
        // path needs unity DC gain. The shared tap fade uses this divisor.
        "TapeFat" => &[(
            "floattotalL = (double)(sumtotalL/fatness+1);",
            "const int divisor = fatness; floattotalL = (double)(sumtotalL/divisor);",
        )],
        "TapeDelay" => &[(
            "floattotalL = (double)(sumtotalL/fatness+1);",
            "const int divisor = fatness+1; floattotalL = (double)(sumtotalL/divisor);",
        )],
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
        // Each reference process runs one rate and one instance.
        "Distance" => &[(
            "double levelcorrect = 1.0 + (softslew / 6.0);",
            r"double levelcorrect = 1.0 + (softslew / 6.0);
            static double previousSlew = softslew;
            if (softslew != previousSlew) {
                const double keep = fmin(1., (1. + previousSlew/6.) / levelcorrect);
                const double scale = keep * softslew / previousSlew;
                lastL *= scale;
                clampL *= scale;
                lastR *= scale;
                clampR *= scale;
                prevresultL *= keep;
                prevresultR *= keep;
                thirdresultL *= keep;
                thirdresultR *= keep;
                previousSlew = softslew;
            }",
        )],
        // Derive the ratio of the old and new 600 Hz bandwidths
        // from the frequency and Q. Rust uses the first numerator tap.
        "Coils2" => &[(
            "double wet = C;",
            r"double wet = C;
            static double previousQ = biquadA[1], previousScale = distScaling;
            const double halfSine = sin(2 * M_PI * biquadA[0]) / 2;
            const double band = fmin(1., (previousQ + halfSine) / (biquadA[1] + halfSine));
            const double drive = previousScale / distScaling;
            for (int i = 7; i <= 10; ++i) {
                biquadA[i] *= band;
                biquadB[i] *= drive;
            }
            hysteresisL = std::clamp(hysteresisL * drive, -1.571, 1.571);
            hysteresisR = std::clamp(hysteresisR * drive, -1.571, 1.571);
            previousQ = biquadA[1];
            previousScale = distScaling;",
        )],
        // The offline host can sum all surviving bins. The real-time
        // kernel subtracts just the one that leaves the active prefix.
        "DarkNoise" => &[
            (
                "outputNoiseL = ((outputNoiseL-0.5)*(1.0-(1.0/freq)))+0.5;\n\t\t\t\
                outputNoiseR = ((outputNoiseR-0.5)*(1.0-(1.0/freq)))+0.5;\n\t\t\t\
                rL[freq] = 0.5;\n\t\t\trR[freq] = 0.5;\n\t\t\tfreq--;",
                r"--freq;
                rL[freq] = rR[freq] = 0.5;
                outputNoiseL = outputNoiseR = 0.5;
                for (int bin = 0; bin < freq; ++bin) {
                    outputNoiseL += rL[bin] - 0.5;
                    outputNoiseR += rR[bin] - 0.5;
                }
                volumeScale = 1.0 / sqrt(freq);",
            ),
            (
                "int replacementBinL = randyL * freq;",
                "int replacementBinL = std::min(freq - 1, int(randyL * freq));",
            ),
            (
                "int replacementBinR = randyR * freq;",
                "int replacementBinR = std::min(freq - 1, int(randyR * freq));",
            ),
        ],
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
        "SingleEndedTriode" => &[(
            "inputSampleR /= intensity;",
            "inputSampleR /= intensity;
            const double engaged=consoleEngagement(A);
            inputSampleL = drySampleL*(1.-engaged) + inputSampleL*engaged;
            inputSampleR = drySampleR*(1.-engaged) + inputSampleR*engaged;",
        )],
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
                inputSampleL = tapL.push(rawL,getSampleRate());
                inputSampleR = tapR.push(rawR,getSampleRate());
                const double previousL = lastSampleL = tapL.center, previousR = lastSampleR = tapR.center;
                lastSample2L = tapL.older;
                lastSample2R = tapR.older;
                auto scaled = [scaleFactor](double x) {
                    return x * scaleFactor + 0.381966011250105;
                };
                lastSampleL = scaled(lastSampleL);
                lastSampleR = scaled(lastSampleR);
                lastSample2L = scaled(lastSample2L);
                lastSample2R = scaled(lastSample2R);
                inputSampleL *= scaleFactor;",
            ),
            ("lastSample2L = lastSampleL;", "if (previousL==0. || (scaleFactor < 32768. && fabs(previousL)<=std::nextafter(float(UINT32_MAX*1.18e-17),1.f))) outputSampleL=0.; lastSample2L = previousL;"),
            ("lastSample2R = lastSampleR;", "if (previousR==0. || (scaleFactor < 32768. && fabs(previousR)<=std::nextafter(float(UINT32_MAX*1.18e-17),1.f))) outputSampleR=0.; lastSample2R = previousR;"),
            ("lastSampleL = inputSampleL;", "lastSampleL = rawL;"),
            ("lastSampleR = inputSampleR;", "lastSampleR = rawR;"),
        ],
        _ => &[],
    }
}
