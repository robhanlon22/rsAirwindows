# Comparing the Rust processors to Airwindows

Each check compares two versions of the same signal. Choose the
reference that isolates the change you want to test. Comparing a
packaged plug-in with its Rust processor, for instance, can catch a
channel swap in the host adapter. Both run the same audio code, so
you need a second implementation to check the port itself.

| Question | Test | What counts as a match |
| --- | --- | --- |
| Did the host adapter change the sound? | [Verify a package](#verify-a-package) | The loaded plug-in reproduces its Rust kernel. |
| Did a refactor change the sound? | [Compare Rust revisions](#comparing-rust-revisions) | The same VST3 host sees identical latency and output bits. |
| Did a port reproduce the design? | [Compare with C++](#compare-with-c) | The peak error stays within `1e-7` of the corrected reference. |
| Did a correction change an intentional behavior? | [Compare with unmodified upstream](#compare-intentional-behavior-with-unmodified-upstream) | Targeted signals match the original through every callback, including startup. |
| What does an intentional correction change? | [Audit the differences](#auditing-behavior-changes) | Differences from the original agree with the [provenance ledger](PROVENANCE.md) and regression tests. |

Run from the workspace root. The native tests load trusted local builds
from `dist/`. To use another directory, set `RSAIRWINDOWS_BUNDLES` to
its absolute path. The tests leave your installed plug-ins alone.
**Rebuild after editing a processor.** Running the comparator alone
tests the last packaged binary.

## Verify a package

```sh
cargo xtask package all rsPurestGain
cargo xtask verify all rsPurestGain
```

Use the same selection for both commands. `all` includes CLAP and VST3,
plus AUv2 on macOS. Each effect’s test executable compares the plug-in
and kernel at identical block boundaries. The float path checks the
rounded result before the host can replace an invalid value with silence.
A finite double that overflows a float fails the check.

- For VST3, the bypass test fills the dry delay across blocks before
  switching at frame zero. On macOS, `both` selects VST3 and AUv2.
- For [CLAP](../clap/README.md), use `clap`. The verifier tests both
  precisions at six rates, saved state, a control edit at frame 37,
  bypass from frames 79 through 220, and delayed dry audio in a later block.
- The [format test](host/tests/formats.rs) compares CLAP and VST3 float
  automation across five block sizes before and after reset. The
  [recovery tests](host/tests/recovery/main.rs) exercise both VST3
  precisions. On macOS both tests include AUv2 at float precision.

Omitting the effect name builds the entire selection. A complete `all`
verification expects 1,704 plug-ins on macOS or 1,136 on Windows or
Linux. Missing, duplicate, and unexpected results fail the run. The
[LV2](../VALIDATION.md#lv2-on-linux), [AUv3](../VALIDATION.md#auv3-on-macos),
and [VCV Rack 2](../VALIDATION.md#vcv-rack-2) packages have their own hosts.

## Comparing Rust revisions

Before changing the DSP, record one effect in a new directory. Keep
the same machine, toolchain, build profile, and test schedule for both
revisions. The [comparator](src/bin/compare-rust.rs) runs the VST3
binary so that the comparison includes host precision conversions.

```sh
cargo xtask package vst3 rsPurestGain
cargo run --locked --release -p airwindows-validation --bin compare-rust -- record target/before --timings rsPurestGain
```

After the change, rebuild and compare.

```sh
cargo xtask package vst3 rsPurestGain
cargo run --locked --release -p airwindows-validation --bin compare-rust -- check target/before --timings rsPurestGain
```

Keep `catalog.txt` with the recordings. The recorder writes it only after
the renders and reset replays finish. An explicit selection can use a
subset of a full recording. To check the full catalog, omit the names on
both sides. Allow about 3 GB for the recordings and keep them out of Git.

The `vst3-1` header identifies a native recording. It includes the
qualified ID (such as `rsAirwindows.PurestGain`), channel layout,
control count, and block count. A changed header invalidates the
baseline. A full check also verifies catalog order.

### Read a difference

Each pass starts a fresh instance and compares both channels at 44.1,
48, 88.2, 96, 132.3, and 192 kHz in both precisions. The first block
holds one frame at the catalog defaults, except at 88.2 kHz, where it
holds 512 frames with a fixed preset. An asymmetric impulse and silence
precede automation, noise, and silent blocks. A reset replay must match
the fresh instance. Keep the same block boundaries on both sides.
Changing the length of a block can change the sound.

Compare the latency words first. For example, the 0.4.0 design clock
removed a frame of delay relative to 0.3.0. To diagnose that change,
align the first new frame with the second old frame. Continue across
blocks to the last common frame and restart at each reset. The corrected
C++ clock computes the full convolution with one trailing zero and
replaces that zero with the input on the next frame. The last tap has
zero weight. The strict check still reports the delay change.

For long splices and reverb tails, build both effects on each revision.
Use the same `--blocks` on both sides. In this example, blocks 64 through
511 hold the first control at maximum and the others at their defaults.
Automation resumes in the final blocks.

```sh
cargo xtask package vst3 Doublelay kCosmos
cargo run --locked --release -p airwindows-validation --bin compare-rust -- record target/tails --blocks 640 Doublelay kCosmos
# Change the processor, then rebuild the same selection.
cargo xtask package vst3 Doublelay kCosmos
cargo run --locked --release -p airwindows-validation --bin compare-rust -- check target/tails --blocks 640 Doublelay kCosmos
```

`--timings` measures the first render pass, including host control updates,
sample conversion, and one latency check per block. It excludes activation,
file I/O, and reset replay. Alternate runs of the two builds on an idle
machine. Substitute `--profile plugin` for `--release` on both sides to
compile the host with the bundle settings. Host timings cannot establish
a real-time deadline. Run the [allocation](src/checks.rs) and
[channel](host/tests/native/independent.rs) tests with `cargo xtask test`.

When a fix intentionally changes samples, add a regression that fails
before the fix and compare the result with C++. Record a new Rust
baseline before refactoring the corrected path.

## Compare with C++

Use Linux or macOS with Clang and the [pinned toolchain](../rust-toolchain.toml).
The generator compiles and executes code from the checkout you supply.
Use the [reviewed Airwindows revision](https://github.com/airwindows/airwindows/tree/2b01569fde968f0ff7cd6c8caa0cbb5bea7eff89).
From a Git clone with that history, put it in a separate worktree.
Skip this step if `../upstream` already contains that revision.

```sh
git worktree add --detach ../upstream 2b01569fde968f0ff7cd6c8caa0cbb5bea7eff89
```

### Check one port

On macOS use `cargo xtask package both rsPurestGain` for the first
command. Linux needs VST3 alone. The generator scans the whole source
tree you supply. Limit the Rust build and the comparison by name.
The comparator takes the original name, without the `rs` prefix.

```sh
cargo xtask package vst3 rsPurestGain
cargo run --locked -p airwindows-validation --bin make-reference -- ../upstream
cargo run --locked --release -p airwindows-validation -- PurestGain
cargo run --locked -p airwindows-validation --bin make-reference -- --f32 ../upstream
cargo run --locked --release -p airwindows-validation -- --f32 PurestGain
```

Each profile should report `1/1 effects within 1e-7`. Inspect the peak
error and the first differing sample if it fails. If the comparator
reports zero frames, check the bundle path, format, and architecture
before drawing conclusions about the sound.

| C++ reference | Rust paths tested |
| --- | --- |
| 538 VST double-precision effects | VST3 double |
| 27 effects available only as Mac Audio Units | VST3 double rounded to float, plus AUv2 float on macOS |
| 538 VST single-precision effects (`--f32`) | VST3 float, plus AUv2 float on macOS, including dither |

The C++ hosts run in separate processes. They cache renders per profile
under `target/`. Regenerate them after changing the source revision,
input signals, C++ host, or corrections. After a Rust-only change,
rebuild the selected bundles and rerun just the comparisons.

A file starts with a header such as `AWREF1 vst64 corrected LeftoMono`.
The comparator checks the path (`vst32`, `vst64`, or `au`), profile
(`upstream` or `corrected`), and processor before loading the plug-in.
The rest of the file records the input samples, normalized controls,
and output. Each mono channel gets its own AU instance. The reported
error is the largest across all paths for the case.

### Compare intentional behavior with unmodified upstream

The `--character` suite compiles the original processor files directly from
the checkout above. It bypasses the correction recipes, conversion clocks
and control ramps in the reference host. It needs the same native bundles
as the other comparisons. For example, on Linux run

```sh
cargo xtask package vst3 rsMV rsMV2
cargo run --locked --release -p airwindows-validation -- --character ../upstream MV MV2
cargo run --locked --release -p airwindows-validation -- --character ../upstream --f32 MV MV2
```

Omit the names to check all 89 selected effects. The float VST profile
covers 86. BiquadStereo, Gatelinked and ToTape9Mono have only AU sources
and use the comparison without `--f32`. Each run regenerates its own inputs
and C++ audio under `target/character` or `target/character32`. Use
`--upstream` separately for the uncorrected full-catalog fixtures.

Each [stimulus](src/character.rs) specifies the rate, stereo signal,
callback lengths and exact controls. Constructor defaults come from the
original plug-in. Both sides start with fresh instances and reproducible
noise seeds. The comparator checks the returned callback boundaries,
controls and input samples before comparing every output sample on both
channels, including startup, to an absolute tolerance of `1e-7`. For
each effect the stimuli must let each channel distinguish the reference
from both silence and permanent bypass.

These cases isolate a specific behavior on inputs where the original
can be used safely. For example, Meltdown receives peaks on the first
and last samples of different buffers. A loud peak in the tail sets
both ends of the ramp, so we can check its effect on the first sample
independently of the original integer division bug.
The [recovery tests](host/tests/recovery) and corrected comparisons still
cover the intentional protections. A difference can identify a deliberate
change. Use the [provenance ledger](PROVENANCE.md) and the author’s notes
when interpreting it.

### Check the whole catalog

Omit names from the package and comparison commands. CI runs the two
precision profiles on separate Linux workers with the same test libraries.
It caches renders by precision, source revision, compiler, math library,
and generator inputs. The comparator runs on each change.

## Fork variants

The complete default run requires 565 originals. The `--f32` run requires
the 538 with VST sources. Keep the [independent AU list](au-only.txt)
in sync with the upstream source tree. BiquadStereo, Gatelinked, and
SampleUndelay are stereo effects with MacAU references.

Both profiles reject duplicate names and fork variants, even with
`--upstream`. Use `ClipOnly3 Mackity Slew4` to compare the parents.
When a parent changes, run `cargo xtask test` and the
[native checks](#verify-a-package) on the parent and variant. Compare
each variant with its own Rust baseline at matching controls and rates.
Report its results separately from the C++ counts.

| Upstream parent | Fork variant | Check when the parent changes |
| --- | --- | --- |
| ClipOnly3 | rsClipOnly3Mod | Clipping transitions at each lookahead length, with Moving Ceiling off and on. |
| Mackity | rsMadoggy | Both input models, gain and oversampling from 1× to 8×. Verify the reported and bypass delays after setup changes. |
| Slew4 | rsSlew4Mod | Independent channel depths, alias suppression and impulse alignment across the 88.2 kHz oversampling switch. |

## What the test checks

Control settings in the test recipes below are normalized processor inputs from 0 to 1 unless a unit or menu choice is given. The [manual](https://robhanlon22.github.io/rsAirwindows/) shows the values displayed in a host.

Each processor receives asymmetric impulses, two tones per channel and a silent tail over nine blocks of 1 to 2,048 frames. Each rate starts with a fresh instance and a fresh reference process so static noise sources start in the same state.

| Rate | Parameters |
| --- | --- |
| 44.1 kHz | Constructor defaults, also compared against the catalog |
| 48 kHz | Fixed non-default values |
| 88.2 kHz | The same fixed controls with 512 frames on the first call to expose unintended startup fades |
| 96 kHz | Different settings at each block boundary. PitchDelay and TapeDelay2 hold Time at maximum so an echo reaches the moving filter. |
| 132.3 and 192 kHz | Repeat the 48 kHz settings to exercise three- and four-frame interpolation |

The [shared rate list](src/lib.rs) also drives the Rust comparison and the VST3 and AUv2 test hosts. Regenerate old reference files with `make-reference`. The comparator checks the number and order of the rates before accepting a run.

Each fixed-control test exercises AverMatrix with all ten taps and an inverted wet signal. It checks Ultralight3 at zero damping with full wet gain, no predelay and no distance filtering. PitchDelay and TapeDelay2 use maximum Time and Feedback at 0.9 to catch the second repeat. Pitch and Flutter stay centered. The fixed GlitchShifter and TripleSpread settings force the pitch readers to switch within 3,200 frames, while the input tone continues. Most cases last 4,463 frames.

The [amp probes](src/reference.rs) follow the nine ordinary blocks. Both channels use the same amplitude with opposite signs.

| Rate | Processors | Stimulus |
| --- | --- | --- |
| 48 kHz | Six amps with Dry/Wet | Set all controls to zero for 132 frames at 256. Raise Output and Dry/Wet to full for 1,024 zeros. |
| 96 kHz | BigAmp, MidAmp, LilAmp, FireAmp and LeadAmp | Set Output to 0.002, Gain and Tone to 0.75 and Dry/Wet to full. After 8,192 frames at 0.5 and 32,768 zeros, raise Output for 1,024 zeros. |
| 132.3 kHz | Same five | Start at Tone 0.00035 and Gain 0.75 in the first three, or Gain 0.003 and Tone 0.75 in the last two. Use full Output and Dry/Wet. Follow 8,192 frames at 0.5 with 32,768 at 1e−20. Open all controls for 1,024 more frames at that level. |
| 192 kHz | BigAmp, MidAmp and LilAmp | Set Tone to 0.00004 with the other controls full. Send an impulse at 256 and 32,768 zeros. Open Tone for 1,024 more zeros. |
| 192 kHz | FireAmp, LeadAmp, GrindAmp and CrickBass | Send an impulse at 1e12 and 8,192 zeros with the first two controls at 0.5. Where present, set Output to 0.8 and Dry/Wet to full. |

Three 48 kHz cases change controls after an impulse. All indices start at zero and the controls use normalized values.

- Biquad2 gets a 0.125 impulse on the right at frame 2,414, then changes Filter Type from Notch to Bandpass. Frequency stays at zero and Q, Output and Invert/Dry/Wet stay at 1.
- NonlinearSpace gets a unit impulse on the left at frame 2. Internal Rate drops from 96 kHz to 16 kHz for blocks 2 through 11 and returns to 96 kHz. The remaining controls stay at 0, 0.5, 1, 0.5 and 1.
- The six kPlate effects get a unit impulse on the left at minimum predelay followed by 131,072 silent frames. The last 36,864 frames use maximum predelay. The other controls stay at 1, 0, 1 and 1, in order. Each render lasts 167,937 frames.

Eight rooms get a 200,730-frame clock test. At 48 kHz use CreamCoat, kBeyond, kCathedral3, kCathedral4, kCosmos and kGuitarHall. At 96 kHz use kPlate140 and kPlate240. Feed a 0.125 impulse on the left at frame 4,096, with maximum predelay and full resolution. Set the resolution to zero for frames 4,120 through 135,192 inclusive and then restore it. All other input samples are zero.

Five more 48 kHz signals exercise recovery.

- Smooth gets 1,391 samples alternating between ±0.03125 at maximum Smooth and then 3,072 samples at 0.125 with Smooth off.
- Preponderant receives 4,462 silent frames and one stereo impulse at 0.125. Narrow Frequency, Medium Frequency, Wide Frequency, Narrow Band Q and Dry/Wet are 0.75, 0.25, 0.875, 0 and 1.
- SubTight starts at full Trim and Steep 0.5 with 256 samples of an 80 Hz sine at 0.125. The left input then goes quiet and the right holds at 0.125. Steep alternates between 0.49 for 1,024 frames and 0.5 for one frame before the final 1,132 frames at 0.49.
- curve, curvemono and Recurve get a single sample at 4 followed by 0.03125. At index 2,053 the left input rises to 0.6 for one frame. The [native tests](host/tests/recovery/dynamics.rs) also check opposite polarities.
- kCathedral gets a stereo impulse at 128 and 8,192 frames of silence. A 997 Hz sine at 0.0625 starts under the tail and continues to the end of the 32,769-frame case. Use full wet gain.

At 96 kHz, ADT starts at 1, 0.95, 1, 0, 0.5 and 0.5. Delay A moves to its maximum after the first frame. A 0.25 impulse follows 71,680 frames later on the left. The case lasts 83,969 frames.

At 48 kHz, the three Console5 servos get 3,200 frames at opposite levels of +4 and −4 followed by silence. Each case lasts 8,559 frames. Infinity and Infinity2 get opposite peaks of ±8 at frames 0 and 129 with the smallest room, Damping off and full wet gain. BrightAmbience2 gets a small impulse before Length starts switching. ADT changes Headroom on silence. Echojam starts at full Feedback on silence. Channel5 mutes a repeating pattern of positive and negative pairs. Dark and Beam get one coarse step on the left and silence on the right.

At 48 kHz, BrightAmbience3 receives digital silence with Start at 0.006, Length at 0.326 and Feedback at maximum. MV and MV2 get silence at zero Depth and full Feedback. The [feedback tests](host/tests/recovery/feedback.rs) also check nonzero input, a quiet channel and a feedback change during silence.

Two longer checks use the native plug-ins directly. The [room tests](host/tests/recovery/reverb.rs) alternate Damping in three-frame blocks, then check short and long Size changes with regeneration off in Infinity2. The [quantizer tests](host/tests/recovery/quantization.rs) repeat a six-sample waveform for 196,608 frames, switch bit depth, return from bypass and check that the other channel can still pass an impulse. The [raw tests](../dsp/src/quantize.rs) also check the error before any host conversion.

Three cases extend the 96 kHz automation past a 2,048-frame pause. The sample indices start at zero.

- Aura runs for 6,511 frames. An alternating tone at full Voicing and 7.5% wet stops at frame 3,200. Releasing a frame early changes the output at frame 5,248.
- Overheads runs for 8,559 frames. Compr drops to zero during the tone and returns to 0.02. The left channel holds half a 24-bit step through the pause. A probe at frame 5,249 measures one frame of gain recovery.
- PitchNasty also runs for 8,559 frames. It closes Grind to its shortest grain for 3,738 frames, then restores the longest grain in silence. A separate 192 kHz case starts with silence at maximum feedback.

PitchDelay, TapeDelay2, NonlinearSpace, kAlienSpaceship, kCathedral4, kCathedral5, kCosmos, kStation and VerbSixes get 16 more silent blocks for 37,231 frames in total. The three SoftClocks run for 69,999 frames so the default pattern reaches its first downbeat. Their fixed cases use Tempo 240, Count 4 and Tuple 13 to check the remainder over several periods at each rate.

The comparator rejects mismatched defaults, nonfinite samples and absolute errors above `1e-7` on either channel. It reports the first differing frame and largest error for each failed case. Some long delays and timers outlast these tests. The comparison covers processor behavior for the given inputs. It does not exercise plug-in loading, DAW automation or every possible parameter combination.

## Offline overload and recovery

Keep these signals disconnected from audio hardware. Each processor’s [overload test](src/checks/overload.rs) feeds an impulse, sustained overload, alternating signs up to the largest finite float, silence and a quiet probe. The unconverted kernel output must remain finite as the block size, controls and sample rate change. A quiet probe can expose invalid values left in a filter or detector.

`cargo xtask verify both` repeats the sequence at each fixed test rate. It checks the kernel before conversion and compares the bits from the actual AU and VST3 outputs with the expected host samples. An output above full scale is valid. A finite double too large for the float output becomes silence only on that path. The ordinary audio comparison still rejects float overflow. Separate processor tests check for sustained offsets, growth on silence and stale audio where the intended behavior is known.

The [rate-change tests](../VALIDATION.md#changing-the-sample-rate-and-the-reverb-clock) separate direct DSP transitions from native host negotiation. Alternate short blocks on the raw kernels, keeping their histories. The signed VST3 verifier instead tries to change setup on an active component and checks that it rejects the request without disturbing the stream. Each C++ comparison still starts a fresh instance at its target rate.

The [strip regressions](host/tests/recovery/filters.rs) use 1e−5 input on the left and −1e−5 on the right after 1,024 louder frames. Enable one filter every second or third frame, then leave it on. Compare one-frame calls with a 64-frame block. The [compressor test](host/tests/recovery/dynamics.rs) switches Compression on alternate frames. These checks exercise longer control sequences than the six C++ cases.

The [MV and MV2 checks](host/tests/recovery/feedback.rs) count delay updates, including at 192 kHz. Compare 2,047 and 2,048 missed updates, repeated brief activations and an impulse after a silent lead-in. The [other reverb tests](host/tests/recovery/reverb.rs) check the first increase of Distance in kRockstar2, then restore it after the tail has faded. They also switch PocketVerbs to Zarathustra after Tiled, Room or Stretch. The 88.2 kHz PocketVerbs reference now changes Type after a stereo impulse. The [offline measurements](../VALIDATION.md#reverb-controls-and-retained-audio) give the full settings.

The [variable-depth checks](host/tests/recovery/history.rs) briefly re-enable skipped stages while only one side carries audio. Compare that side with a separate VST3 receiving a signal on both inputs. Inspect the entire block after raising Depth in Creature. Its first sample alone can miss a delayed burst. The [raw checks](src/checks.rs) repeat the short returns before host output conversion.

The [ShortBuss checks](host/tests/recovery/feedback.rs) use a 220 Hz sine, a centered control and alternating high peaks separated by silence. The [raw curve tests](../plugins/short_buss/src/lib.rs) cover polarity and large finite samples. In the [detector checks](host/tests/recovery/history.rs) a left-only input exercises stereo linking in ConsoleH and ConsoleX2. A separate stereo probe measures the independent gains in PurestSquish. Run these tests offline.

For DeRez4 and DeRez5, [switch one stage in for a single frame](src/checks.rs) between 1,023-frame gaps. The [native tests](host/tests/recovery/de_rez.rs) check both passes of Brightness and Bass Cut, a sample held by a slow clock, the first capture on resuming DeRez5 and a continuous input on the other channel. Compare the [uninterrupted bypass](host/tests/native/de_rez.rs) separately.

The [tape tests](src/checks/tape.rs) drive the raw kernels with a 110 Hz sine before interrupting Bias and Head Bump. Check the whole response after each control returns. The [native tests](host/tests/recovery/history.rs) keep one input active and repeat the sequence at zero drive. For moving averages change the rate directly on the kernel, since AU and VST3 recreate it during a rate change.

For the [output dither checks](../VALIDATION.md#output-dither-at-zero), compare the raw exponent and the next random draw as well as the rendered audio. A spurious sample near 5.45e−8 passes the normal 1e−7 tolerance and can still trigger a compressor. Except for the existing PurestGain and PurestFade corrections, the reference retains the original dither at zero. The [chain regression](host/tests/recovery/pop.rs) checks for the smaller error directly.

## Auditing behavior changes

The [provenance ledger](PROVENANCE.md) groups related fixes across effects and distinguishes inherited defects, port regressions and deliberate changes. It lists the revisions covered and the evidence for each attribution.

The generator applies reviewed corrections to temporary C++ sources.
It [checks each edit](src/corrections.rs) separately in the float and
double methods. If a marker moves to the wrong method or disappears,
generation stops before publishing a manifest.

Use `--upstream` on both commands to compare with the original instead.
A difference gives the comparator a nonzero exit status. Check the rate,
channel, first differing frame, and peak error against the correction
below. For example, the PurestGain run above differs from the original
during automation at 96 kHz. The Rust port and corrected reference keep
the gain chase and fade timing in physical time.

These commands assume a full package. For a focused run, append the
original name to each comparison command.

```sh
cargo run --locked -p airwindows-validation --bin make-reference -- --upstream ../upstream
cargo run --locked --release -p airwindows-validation -- --upstream
cargo run --locked -p airwindows-validation --bin make-reference -- --upstream --f32 ../upstream
cargo run --locked --release -p airwindows-validation -- --upstream --f32
```

| Processor | Corrected behavior |
| --- | --- |
| [35 effects with three-frame interpolation](../VALIDATION.md#three-frame-reconstruction) | Put the one-third point in slot 1 and the two-thirds point in slot 2 on both channels. |
| StudioTan | Keep the stored audio in signal units across word-length changes, reset shaping on a mode change and round the same delayed center in every mode. Calculate error before shaping. |
| Ditherbox | Separate Paul’s random draws from the input and envelope. Clear the bass and silhouette filters on entry. |
| Monitoring, Monitoring2 and Monitoring3 | Use adjacent input samples for Slew. Reset inactive listening paths on entry and preserve the headphone history across Cans levels. |
| DeCrackle | Keep the original forward-writing arrays and a fixed center tap. Read the detector window around that tap, limit the minimum fade step, compare magnitudes for Surface and continue the normal path when monitoring removed clicks. |
| BezEQ2 | Keep both interpolators. Store unscaled audio for each band and compensate for the reconstruction delays before applying the gains. At exactly zero Mid, send zero to the Treble ramp too. This preserves the documented bass-only setting without dividing by Mid or scaling queued samples. |
| ADClip9 | Use the preceding frame’s drive for Match and ClipOnly. Limit the lift of the pending sample to ClipOnly3’s ceiling divided by its threshold. Keep silence exact before clipping. |
| PurestGain and PurestFade | Finish both ramps when they stop moving on the way to unity. Stop a fade to zero before double underflow. Preserve float silence after rounding without skipping the random draw. |
| LRConvolve, LRConvolve2, SquareRoot and SweetWide | Keep zero input at zero so a square root cannot amplify the denormal guard. |
| RingModulator and RingModulatorMono | Keep a silent input at zero before applying the square root. Use the exact carrier increment at a fixed carrier frequency. |
| Pockey | Remove the tiny positive input on silence before µ-law encoding. Keep the original quantization loop and held samples. |
| ADClip8 | Retain the six C++ clipping stages and overshoot calculation. Delay the output of shorter paths and apply controls according to the age of each frame. |
| Pop2 | Keep the previous dry sample at every mix setting, including full wet. |
| ADClip7 | Preserve the first clipped transient across startup and each write wrap. Allow headroom for the second difference in the Float32 enhancement history. Release both bass filters near zero Enhance. |
| AngleFilter, ChimeyGuitar, Dattorro, DeBez, DeRez3, Donut, Fracture2, Galactic2, Pear2, Pockey, PurestDualPan, RingModulator, RingModulatorMono, Stonefire, Suzan, TakeCare and ZAcidLowpass | Apply the original control calculations immediately on the first nonempty buffer. Preserve interpolation on subsequent edits. See the dedicated entries for changes in ramp duration. |
| AverMatrix | All ten taps contribute at maximum width. A short average still records the nine preceding samples. Dry gain stays at unity when the wet signal is inverted. |
| ToTape9Mono | Retain the original mono AU gain before emphasis and after hysteresis. Compare the [mono and stereo input curves](host/tests/native/precision.rs) with Flutter and Head Bump off. Stereo uses the first gain only. |
| Deckwrecka and ToTape5 | Keep digital silence at zero before the resonators so the original positive denormal guard cannot drive the low end. Long releases and reopening controls are covered by the [subsonic tests](../validation/host/tests/native/subsonic.rs). |
| BassAmp | The left filter adds its own correction term in both phases. Double precision uses the single-precision resonator weights, which sum to unity. |
| BrightAmbience | Wrap after 12,680 samples. Accumulate all 657 taps in 64 bits. Keep truncation between banks and soften the wet return above magnitude two. |
| Chamber, Galactic and Galactic3 | Discharge the input and output filters as their coefficients approach zero. Apply the same release to Chamber's bass filter. |
| BrightAmbience2 | Write the original input into the float delay, clear unrepresentable values and subnormals, and use the previous divisor until its share of the crossfeed has decayed. Take the sine before dividing. |
| BrightAmbience3 | At zero Feedback, discard the filter residual after 2,048 quiet reflection updates per channel. Flush returns below 1.18 × 10⁻²³ after applying Feedback. |
| Infinity and Infinity2 | Deduct the fraction already heard when Damping falls or a Size move changes the next tap. Use continuous recordings for all-pass and feedback reads. Stop the six feedback gains at zero under overload. |
| ADT | Exclude the noise guard from the headroom division and clear vanishing delay offsets. Stop smoothing when either tap reaches its target or rounds to the preceding position. In the latter case use the exact target. |
| Smooth | Ease each stage back to unity at zero Smooth. Taper this correction to zero at a chase coefficient of 0.00002. Drop gains below 1e-100. |
| curve, curvemono, Recurve, kPlateA, kPlateB, kPlateC, kPlateD, kCathedral and kChamberAR | After gain falls to 1/32 or below, allow 2,048 detector updates before closing 1/128 of the gap to maximum gain per update. New compression above 0.25 after gain staging or reaching maximum gain ends recovery. For each reverb output count only consecutive returns at or below 1/32768 before trim. While waiting, increase gain by 1/65536 of its current value per update if either dry input exceeds that level. |
| Echojam | Keep the input guard on the dry branch. Remove it from the resonator and clear tiny reflections before regeneration. |
| Console5Channel, Console5DarkCh and Console5Buss | Reject a correction step larger than the centering stage can use. Release the stored output and correction independently per channel after 2,048 quiet frames. |
| Channel5 | Accumulate the current uncorrected float error after rate conversion. Multiply by 0.999999 once per host buffer. Bound the total at ±1e−5 and stop a run of 32 nonzero errors in one direction. Clear on mute or after 2,048/44,100 seconds below −120 dBFS on that channel. Flush tiny high-pass and error memories. |
| Dark and Beam | Clear the stored integer choices when Bit Depth or Resolution Loss changes the input scale. Below eight steps the output divisor stays fixed while the input scale continues to change. |
| Dark, Beam, Monitoring2 and the three Mastering editions | After 2,048/44,100 seconds below half an output step, retire the rounding history and output zero on that channel. In Beam, count only samples also at or below 1e−6 magnitude so real fades can sustain coarse codes. Test the half step in float and preserve the tie. In Mastering this applies only to Dark. |
| Dark, Beam, Monitoring2, Monitoring3 and the three Mastering editions | Advance all stored codes across rate changes. Include the fractional oldest difference in the active sum. The C++ reference shifts the full history and evaluates the ordered sum. |
| Monitoring, Monitoring2 and Monitoring3 | Reset rounding on entering or leaving 16-bit Output. Clear the unused speaker’s error on entry to Small Speaker Right or Small Speaker Left. Use the lower input guard for the filters and remove it before rounding. |
| Monitoring3 | Saturate both integer candidates before measuring the error relative to the lower candidate. |
| Monitoring3, Mastering, Mastering2 and MasteringMono | Limit the alternating correction to one code per slope interval. The reference still computes both accumulators independently. |
| Mastering, Mastering2 and MasteringMono | Discard the alternating error when leaving Ten Nines, the rounding error when leaving Not Just Another Dither and the shared slope on leaving both Dark and Ten Nines. Lower the input guard for Dark and Not Just Another Dither. |
| Righteous4 | Drop the previous fixed-point clipping correction on entry to No Quantization. |
| NotJustAnotherDither, RawGlitters and RawTimbers | Return zero for a silent sample, including input guard noise below CD resolution. For the Raw pair, test the delayed sample and initialize both taps at the rounding offset. |
| DitherMeDiskers, DitherMeTimbers, RawGlitters, RawTimbers, StudioTan, Dark, Beam, Monitoring2, Monitoring3 and the three Mastering editions | Add one to the floored lower candidate. Adding before rounding could skip the zero step for small negative values. |
| Monitoring, NotJustAnotherDither, StudioTan and the three Mastering editions | Emit the same ceiling code that the digit histogram scored. On an exact integer the two candidates agree. |
| DitherFloat | Keep the last finite float when the unsigned draw would otherwise overflow. |
| BrightAmbience2 and Verbity | Discharge the cross-channel echo or the input and output filters as their coefficients approach zero. |
| ButterComp, ButterComp2, CStrip and CStrip2 | Give each polarity a minimum target of 0.5 before computing its reciprocal square. |
| Dynamics and DynamicsMono | Bound each stored gain at four and keep detector targets at or above `1e-30`. Count quiet samples before adding input noise. After 2,048 consecutive quiet samples, release the inactive gain as well. Give the first positive input a hold of at least one frame. |
| Dynamics, DynamicsMono, CStrip, PointyGuitar and PunchyGuitar | Let the gate hold count down to one between the opening and retrigger thresholds. Resume the full hold if the signal crosses the opening threshold during the fade. |
| Dynamics2 and Dynamics2Mono | Compare the input to a fixed gate threshold. Use a target of 3 at all rates and scale the attack coefficient. Keep the closing step at or above 0.00001 divided by the sample rate relative to 44.1 kHz. |
| DeNoise | Restore each disabled band to at least unity before the gain is applied. Clear enabled gains below 1.18e−23. Keep the shared envelope updates across all nine passes. |
| SoftGate and SoftGateMono | Let the output filter discharge as its coefficient approaches zero. Keep the original mix law and align the filter with the calibrated brightness detector. |
| Pressure4, Pressure4Mono, Pressure5, VariMu, Pop, Thunder, BlockParty and PurestSquish | Keep the speed state in 44.1 kHz ticks. Bound its growth to 10,000 ticks per design update. Cap fixed detectors at the equilibrium for 40 times the release factor plus the shortest duration, even at the fastest settings. |
| Dynamics3, Dynamics4 and their mono versions | Start the detector at unity so the first sample reaches the mix. |
| Dynamics3, ConsoleX3 and their mono versions | Run the release with zero detector input while the compressor is bypassed, until the envelope and interpolation history have drained. Lower the input noise floor before inverse compression. |
| Dynamics3Mono | Use the magnitude of the driven sample for the detector, preserving the signed sample in the signal path. |
| BrassRider | Remove each detector reading with the same weight it had on entry. Clamp the gain only at the output and wrap the shared clock after 40,000 updates. |
| Cabs and BussColors4 | Before a change in detector width, adjust the accumulated level by the difference between the new and old means of the same history. |
| BussColors4 | Wrap the envelope after 44 steps to match the mirrored writes. |
| Cabs | Wrap the detector after ten steps. Advance both speaker histories through tap 87. The old shift stopped at tap 82, so the four longest responses lost their final taps. Limit the DC correction in each bass path to half the remaining magnitude and lower the input noise guard. |
| Cabs2, ConsoleHChannel, ConsoleHPre, ConsoleX2Channel, ConsoleX2Pre, ConsoleX3 and ConsoleX3Mono | Fade both position and angle below a coefficient of 0.00002. The ConsoleX3 kernels clear each pole after 2,048 inactive frames. On a channel silent for more than 2,048 frames, multiply skipped poles by 127/128 per frame. |
| AngleFilter | Release the position and angle when both the base and modulated cutoff approach zero. Apply the same idle timeout and quiet-channel decay as ConsoleX3. |
| Capacitor, Capacitor2, Tremolo and VoiceTrick | Start from the loaded values and keep the smoothing speed until a control changes. |
| CStrip | Give the gate a hold time on a positive starting sample and write the timing ring at zero delay. Feed the treble history from the gate output before the high-pass and compressor. |
| TapeDelay and TapeFat | Sum the current sample and N delayed taps in 64 bits. Divide by N in TapeFat and N + 1 in the TapeDelay feedback path. Omit the constant offset, wrap after 128 slots and clear a newly exposed TapeDelay slot before the loop grows into it. |
| DeBez, DeRez3, Pockey, TakeCare and ZAcidLowpass | Use an unchanged clock increment directly, even when another control is moving. Apply the same rule to the resolution controls in DeBez, DeRez3 and Pockey, the mix in DeBez and DeRez3, and the output and mix in TakeCare. |
| ChimeyGuitar | Hold the compressor step exactly when the two Speed endpoints match. Check the timing of intermittently bypassed EQ stages in the native host. |
| ChimeyGuitar, ChimeyGuitar2, PointyGuitar and PunchyGuitar | Discharge the position and angle in each channel's bass and treble loops as the cutoff coefficient approaches zero. |
| DigitalBlack, PointyGuitar and PunchyGuitar | Let a positive attack open the gate before the first negative half-cycle. Preserve each channel’s measured release time. |
| BigAmp, FireAmp, GrindAmp, LeadAmp, LilAmp, MidAmp, CrickBass, ZAcidLowpass and ZOutputStage | Use the lower input noise floor before high gain, with the original seeds and output dither. |
| ChimeyGuitar, ChimeyGuitar2, ChimeyDeluxe, PointyGuitar, PunchyGuitar, PointyDeluxe, PointyDeluxe2, PunchyDeluxe and PunchyDeluxe2 | Reduce the input noise floor before high gain. Preserve output dither and random draw order. |
| Compresaturator | The 32-bit path updates each compression envelope separately before advancing the buffer index. It retains its dither and uses the square law shown by Expand. At both precisions, bound each float tap and delay its mirror write until the oldest taps have been removed. Discard residual gain reduction and exclude the old taps once a full window contains only silence, disabled Clamp or zero contributions during quiet release. A full window of driven levels below 0.01 cannot contribute more than 1e−6 per tap on average. Clear any larger residual and preserve valid quiet contributions. Keep the signed values during active processing. |
| Pop3, StoneFireComp, ConsoleXBuss, ConsoleXChannel and ConsoleXPre | Limit the higher gain’s linking step to the other gain. Keep the independent attack and release calculations on each channel. |
| Pop3, Pop3Mono, StoneFireComp, ConsoleXBuss, ConsoleXChannel and ConsoleXPre | Lower the input guard and exclude levels below 1.18e−23 from compression and from gates with a nonzero threshold. Use the exact requested threshold to calculate gain. Clear subnormal compressor and gate values. StoneFireComp has no gates. |
| Console6Channel, Console8 outputs and Lite variants, Console9 including mono, ConsoleLA, ConsoleMC, ConsoleMD, ConsoleH, ConsoleX, ConsoleX2 and X2Buss | Initialize gain, pan and filter ramps at the loaded settings. A muted preset stays quiet from the first sample. |
| ConsoleR, ConsoleRMono and RetroBass | Taper the release of the stored low-frequency signal to zero at a coefficient of 0.00002. |
| Density, Density2, Edge, MultiBandDistortion, XNotch, DubSub2, ConsoleX2Channel and ConsoleX2Pre | Lower the input guard multiplier from 1.18e−17 to 1.18e−37. Keep its threshold, random draws and output dither. |
| DubSub2, ToTape7, ToTape8, ToTape9 and the three mono tape processors | Recover the band and low integrators at the old frequency before tuning the head filters. Encode both integrators at the new frequency, keeping the second band at 93.75% of the first. |
| HipCrush, ConsoleHChannel and ConsoleHPre | Decode both integrators on each frequency or resonance change, then reproject them into both band-pass sections. After real input opens a band, let the first resonator sustain its quantizer. Taper that sustain from 2e−6 to 1e−6 magnitude. Retain the 256-frame hold and 512-frame fade on each quiet band and channel. |
| ConsoleX2Channel, ConsoleX2Pre, ConsoleX2Buss and X2Buss | Preserve both low-pass integrators across frequency and resonance changes. Release near-closed one-pole tails below a coefficient of 0.00002. |
| ConsoleX2Pre | Keep the final gain linear through magnitude 8. Above it, keep the sign and use 16 minus 64 divided by the magnitude. |
| ConsoleR, ConsoleX3, their mono versions, the four PurestConsole4 variants, Spiral3, TapeHack3 and Weave | Seed all three history points and the current control value at startup. Start the compressors at unity gain. |
| ConsoleX3Mono | Measure the absolute input level in the compressor, as in each side of the stereo detector. |
| ConsoleX3 and ConsoleX3Mono | Use the exact target when all three smoothing points agree so the low-pass stays off at 1.0. |
| ConsoleX3 and ConsoleX3Mono | Follow the smoothed threshold and dry mix at each sample, including the threshold used to limit the detector. |
| ConsoleR and ConsoleRMono | Clamp the difference between the dry and shaped signals to ±1 before updating the console correction history, in both modes. |
| Creature, XBandpass and XLowpass | Preserve digital silence on input so the feedback stages cannot start oscillating from denormal noise. All three clear tiny values in the cascade. Creature fades the wet excitation from zero at 2⁻⁵³ to unity at 2⁻⁵², before tracking silence. The dry gain and ringing stages stay independent. On sustained silence XLowpass gradually reduces excess loop gain. |
| DeBess | Check each phase's gain ratio, shift all 40 input samples and zero the difference outside the active window. Rust keeps the adjacent slope products in a ring. |
| LRConvolve3 | Feed the smoothed trigger level back to the next sample. Reduce the denormal guard before the square root. |
| DeBess and DeEss | Release both phases at near-zero cutoff. DeEss takes the cutoff before the signed input modulation. |
| DeRez and DeRez2 | Feed the original input to the sample clock. Even a tiny positive offset could round up to a full step while resolution was smoothing. |
| Dirt, Edge, Highpass2 and Lowpass2 | Allow exactly zero cutoff and decay stored values. The two cascades also release when the input-dependent coefficient reaches its minimum. In Lowpass2 remove the extra absolute tightness from the double cutoff. |
| BassKit | Apply the same bound and release as DubSub to the six phases and 30 filter memories. Keep the detector's two low-pass filters active. |
| FathomFive | Reduce the DC correction to half the remaining amplitude as each channel approaches zero. |
| DubSub and DubCenter | Apply signed outputs to both paths in DubSub. Limit each bass and sub phase above magnitude 2, decay toward zero without crossing it and fade all 26 filter memories and six phases together as the gate closes. |
| DustBunny | The double path reads both masks from float words and uses the original float correction divisor. |
| SubTight | When initializing a steeper path, halve its retained bass history for each added stage. Its new input has a separate trim. Limit the bass feedback weight to 1 and retire inactive stages after a long bypass or sustained silence on that channel. |
| Golem and Wider | Write both microphones in Golem and the side in Wider on every frame, including zero offset. |
| Ultralight, Ultralight2 and Ultralight3 | Retain recent predelay writes, including those in the three all-passes, for the current and previous spans of the longest line. Fixed room delays use their original signal path. |
| MatrixVerb and Reverb | Keep continuous recordings for predelay, all-pass reads and both taps of each moving delay. Left and right keep separate modulation phases. |
| kCathedral4 and kGuitarHall2 | Release each quiet channel’s Pear filter history during bypass. After 2,048 consecutive skipped reverb ticks, start all stages at the current input with zero slope. |
| kAlienSpaceship, kCathedral5, kGuitarHall2, kStation and kWoodRoom | Keep a continuous recording long enough for the furthest position of each early reflection. Preserve each channel’s original tap order and the final diffusion in kWoodRoom. |
| Chamber, Verbity and Verbity2 | Overwrite each delay continuously through room size changes. Blend the reads before computing feedback so a tap cannot uncover an abandoned piece of audio. |
| CreamCoat, kBeyond, kCathedral3, kCathedral4, kCosmos and kGuitarHall | At wrap, tag written slots with their 32,768-frame window on the 44.1 kHz room input clock. Keep the active part of the lap, including a full lap ending exactly on a clock change. Read abandoned slots only in the current or preceding window. Apply this to predelay and the halls’ bass delays. |
| CreamCoat and CrunchCoat | Record silence in the wet path and clear tiny feedback returns. In CrunchCoat keep the interpolation phase between 0 and 1 after advancing the tank. |
| kCathedral3 and kGuitarHall | Take the first damping value directly. Limit subsequent changes to 0.005 per internal reverb step so the previous slope cannot excite the room. |
| kPlateA, kPlateB, kPlateC and kPlateD | Record the last half-second continuously. At the design rate the longest predelay spans 22,050 writes, plus the wrap slot. The original clock needed room for 44,100 writes at intermediate host rates. |
| kPlate140 and kPlate240 | Use the same two room input windows and active lap for predelay and bass as in the halls. Bound the bias rebound at 63.96875 and clear tiny bias values. This allows at least 1/2,048 of the retained bias to decay per step. |
| GalacticVibe, Galactic, Galactic3, MatrixVerb and Reverb | Round the modulation offset down before adding the write cursor. The interpolation weights still use the original fraction. |
| ChorusEnsemble | Limit the four read heads to the most recent write when Range is short. |
| BigAmp, MidAmp, FireAmp, LeadAmp and CrickBass | Retain the alternating speaker lines with a 129-step cursor and a 128-frame mirror. At 96 kHz the moving reflection adds sidebands spaced about 744 Hz from a steady tone. Keep the combo path in CrickBass unchanged. |
| BigAmp, FireAmp, GrindAmp, LeadAmp, LilAmp, MidAmp, Doublelay and StereoDoubler | Keep the final dry mix at host rate. For the amplifiers blend the input before the cabinet and apply Output to both branches. Add the dry contribution before final dither. |
| BigAmp, FireAmp, GrindAmp, LeadAmp, LilAmp and MidAmp | On the dry branch entering the cabinet, ease magnitudes above 2 toward 2.5 before applying the Dry/Wet weights. Preserve the final dry contribution. |
| BigAmp, MidAmp, LilAmp, CrickBass, GrindAmp and LeadAmp | Before the first ultrasonic filter, ease magnitudes above 8 toward 16. Where present, the dry branch bypasses this curve. |
| BigAmp, MidAmp, LilAmp, CrickBass, GrindAmp, LeadAmp and FireAmp | Match the Rust ultrasonic bank. When a delay pair exceeds 64 in magnitude, rescale both values together on that channel, leaving the current output intact. |
| BigAmp, MidAmp, LilAmp, FireAmp and LeadAmp | Match the existing release in the preamp, tone and speaker filters. Extra damping tapers to zero at a coefficient of 0.00002. If feedback rounds to unity, decay by 1/128 per sample. After 2,048 consecutive inputs below 1/1,024 in magnitude on one channel, apply additional damping to its filters with base coefficients below 1/512. The damping falls to zero quadratically at either threshold. |
| SampleUndelay | Center the signed range on a 50 ms advance, including whole-frame alignment and centered interpolation support when that duration is fractional. Retain 101 additional 44.1 kHz intervals and the entire backward-writing AU buffer. |
| GlitchShifter and TripleSpread | Scan the recording directly for valid crossings. Rust keeps timestamps. At high Tightness favor the three samples at the crossing. At wide settings favor phase alignment. Blend the new tap with one bounded prediction on the splice tick. Widen the tap sums and soften overload above full scale. GlitchShifter tunes Note in equal semitones and multiplies by the Trim ratio. |
| Chorus, ChorusEnsemble, Doublelay, Ensemble, GlitchShifter, StereoChorus, StereoDoubler, TripleSpread and Vibrato | Keep equal decay in the two alternating accumulators. Their symmetry reduces storage to one value per channel. Keep the treble peak at the design frequency when the host rate rises. |
| StereoDoubler and Doublelay | Keep the forward buffers and save the two overwritten slots. Fade between complete reads at the writer. Score eligible heads for 1,100 internal frames and fade to one for the next 1,100. Doublelay removes DC and softens the feedback return before adding it to the input. |
| StereoEnsemble | Keep a continuous stereo history through all twelve tap changes. The reference reads from two full recordings, and the processor uses one stereo ring. |
| TakeCare | Start each newly exposed slot at zero. Interpolate across the end of the ring using both neighboring samples. Finish a release to zero before the depth becomes subnormal. |
| Dirt, Edge, Infinity, Infinity2, MatrixVerb and Isolator | Transfer the previous response through the pole angle in each low-pass stage. For Isolator reconstruct the two residuals from the last two inputs and outputs. |
| ConsoleXPre and ConsoleXChannel | Transfer the high-pass and low-pass history at each cutoff change. Clear it on bypass as before. |
| BiquadStack, Parametric, ConsoleXBuss, ConsoleXChannel, ConsoleXPre and Exciter | Carry both residuals through the new pole angle. Use each interpolated pair in BiquadStack and the block coefficients in the other effects. Keep the original input-dependent numerator and drive timing. |
| ConsoleR and ConsoleRMono | Smooth the level numerator separately, then divide by the square root of the current frequency times Q. Account for the treble integrator's two half steps at lower rates. |
| MidBump, ConsoleR and ConsoleRMono | Solve for each resonator's old pole angle and convert its delays to the new angle. Reduce the stored values, including the smoothing taps, when the tuning increases makeup gain. Use the actual smoothed controls in both ConsoleR versions. |
| Overheads | Return the linked gain to unity when Compr reaches zero or after 2,048 detector updates with both inputs below one 24-bit step. Keep recording the input and align gain with the detected hit. |
| PitchNasty | Run the original integer writer, fractional reader and stereo switch masks on the 44.1 kHz wet clock. Seed a new Grind window from recent audio only. Keep the dry noise guard out of feedback. |
| Aura | When the feedback factor changes, reduce the stored velocity and correction taps by the absolute change. When raising feedback above 0.99, reduce motion further in proportion to the remaining damping. After 2,048 silent samples on one channel, cap its feedback at 0.99. |
| SmoothEQ and SmoothEQ2 | Project both residuals of each crossover into the new pole coordinates before the first sample at the new cutoff. Apply the existing paired history bound after each channel update. |
| SmoothEQ2 | Let the final low-pass release a captured sample as its input weight approaches zero. |
| Channel9 and SlewSonic | Reconstruct the two residuals of each direct-form section from its four stored samples and project them at the new pole angle. Channel9 skips both sections when the selected model bypasses them. SlewSonic retains the last active cutoff of each paused section. |
| XRegion and ZRegion | Reconstruct the direct-form histories at a block boundary. Account for the overlap of old and new bands, their level changes and the gain of later stages. Keep each bypassed band at its last active tuning. A band without any history contributes no previous gain. Lower the noise floor before the input gain. |
| Eight Y filters, four Z2 filters, BigAmp, CrickBass, FireAmp, GrindAmp, LeadAmp, LilAmp and MidAmp | Reconstruct the pole angles in the original biquads, including all six ultrasonic stages per amp. Retune Z2 stages only while active. Use a quieter noise floor before Z2 input gain. Limit the opening speed of the power-stage filter in FireAmp and LeadAmp to one full turn in 8 ms. |
| PitchDelay and TapeDelay2 | After each record or playback update, scale a filter’s two residuals together if either magnitude exceeds 16. In TapeDelay2, wrap the flutter phase after a multi-turn advance. |
| BiquadHiLo, BiquadNonLin, BiquadPlus, PitchDelay, TapeDelay2 and ZRegion2 | Derive each pole angle from the C++ feedback coefficients. Carry both residuals through the angle change, allowing for the new decay time. Interpolate both outside taps in BiquadNonLin. In ZRegion2, ramp drive and compensation with the filter coefficients. Only active bands can change the stored response. A new band has no previous gain to pass upstream. Use the quieter silence guard. |
| Dattorro, Donut and Suzan | Reconstruct the filter energy from consecutive low values and carry the band into the new tuning. Keep Suzan’s third integrator one step ahead of the second. Release both states near a closed cutoff. |
| Holt and Holt2 | Release bypassed samples and trends separately per channel after 2,048 silent input frames. Reset poles after 2,048 consecutive inactive frames. |
| Holt, Holt2 and Weight | Convert each stored trend to the new forecast interval. Use the complex response of a single stage to account for resonance and partial mixes downstream. |
| XBandpass, XHighpass, XLowpass, XNotch, ZBandpass, ZHighpass, ZLowpass and ZNotch | Convert the last inputs and outputs to two delays, adjust for the downstream gain at the new cutoff and check both delays against the measured integrator response. Keep the same rounding order before high-pass clipping. In XHighpass respect the moving clip ceiling. In Z filters lower the noise floor before input gain. The [native tests](host/tests/native/driven_filters.rs) cover intermittent bypass over longer silences than the C++ fixtures. |
| Biquad, BiquadDouble, BiquadOneHalf, BiquadStereo and BiquadTriple | Measure the first two zero-input samples of two independent integrator states, recover the old state and project it onto the new filter. Account for downstream resonance in cascades. Retune only the banks that process at least one frame in the block. |
| Biquad2 | Recompute normalization when the cutoff or Q moves. After the first cutoff edit, scale the difference between the previous outputs on a falling sweep. On a Type change, carry the two pending residuals into the new response at the same poles. Use at least one averaging tap. Let Output and the wet gain reach zero. |
| Preponderant | Solve three band-pass filters per channel. Normalize both integrators by frequency and the square root of each band’s Q so that retuning preserves the stored level. Keep tracking peaks. On silent input, stop swapping gain between bands once all three peaks fit within one release step. Retain the pull toward a common gain. |
| Isolator2, Isolator3, ConsoleHBuss and ConsoleXBuss | Solve both trapezoidal filters independently on each sample. Interpolate their outputs and normalized integrator values. Rust instead interpolates the precomputed coefficients that update the integrators. |
| Baxandall, Baxandall2, Baxandall3 and DubPlate2 | Keep the original biquads and convert the sum and difference of their two state values when the shelf changes. Reduce stored levels on a gain increase relative to the last gain that bank processed. Skip the other bank during a one-frame edit. Rust uses normalized integrators throughout. |
| Discontinuity, Distance3, ConsoleXChannel, ConsoleXPre, ConsoleXBuss, kCathedral3, kGuitarHall, Discontapeity, ConsoleHChannel, ConsoleHPre, ConsoleX2Channel and ConsoleX2Pre | Store samples in unscaled units so a new drive cannot amplify an old delay. The two room references convert the entire line on a gain change at their fixed clock. |
| Disintegrate | Retain the full read window at short Buffer Size, retire idle layers and release a closed output filter. Preserve levels when Operating Level changes. The reference converts the full buffer, while Rust converts only the taps it reads. |
| Acceleration2 | Translate the two smoothing delays when Limit changes. The reference derives the pole angle and the remaining tail energy from the original denominator. The output filter has a fixed cutoff for each reference run. |
| Coils2 | Derive the change in band-pass gain from the center frequency and Q. Convert the low-pass delays and hysteresis when Saturation changes. |
| DarkNoise | Recompute the sum of the surviving noise samples as the reservoir shrinks. Use the number of remaining samples to set the gain. The Rust loop removes just one contribution per frame. |
| Distance | Convert the last sample and slope into the new slew units. Account for an increase in makeup gain in both the detector and the two postfilters. |
| Distance2 | Remove the zero-input response of the asymmetric drive after matching its slew limits, gain and smoothing. |
| EveryConsole | Scale the normalized selector before the integer conversion so all twelve consoles are audible. |
| Fracture2 | Skip interpolation for each unchanged control. A tiny rounding error in Drive can reverse the final wave at high Fracture settings. |
| Highpass and Lowpass | In the single-precision path, measure the exponent of the filtered output and add dither to that same sample. |
| Huge, Pafnuty and Pafnuty2 | Limit the Chebyshev polynomial inputs to [−1, 1] to prevent extreme harmonic gain on overload. Preserve the unclipped direct signal. Huge applies its trim before splitting the two paths. |
| Hull | At maximum depth the long average uses 2,001 distinct frames. The temporary C++ host mirrors the full window. |
| kAlienSpaceship, kCathedral5 and kStation | The right reverb accumulator combines the current and previous right samples. |
| kAlienSpaceship, kBeyond, kCathedral4, kCathedral5, kCyberCity, kGuitarHall2, kRockstar, kRockstar2, kStation, kWoodRoom, VerbSixes and VerbSevens | Each right-channel delay advances once per reverb sample. The fifth stage advances ZA instead of advancing ZB twice. |
| kCosmos | Start the clock at the loaded Rate Reduction setting and hold an unchanged step exactly. Retain the feedback sum between calls so the return gain follows the previous sample. |
| Isolator2, Isolator3, YBandpass, YHighpass, YLowpass, YNotch, ZBandpass2, ZHighpass2, ZLowpass2, ZNotch2 and ZRegion2 | Start the first block at its target. Interpolate later settings, using normalized control ramps for the four Z2 filters. Use the rate corrections below when calculating the Z filters and ZRegion2. |
| Logical4 | Match the detector clock to the 499-step history. A bypassed stage records zero demand and retires the old sample at its normal time. The separate Rust test rebalances the supply history when a sample-rate change alters the window width. Update the positive right detector in the third stage before reading it. Leave the left detector alone. Bound each updated gain before stereo linking, with room for the faster attack in stage three. After 2,048 quiet frames let the opposite sign recover. A skipped stage counts quiet time between brief visits and resets after 2,048 consecutive skipped frames. The 48 kHz sequence ends a negative signal with silence, followed by a quiet probe on both lanes. |
| Mastering, Mastering2 and MasteringMono | Not Just Another Dither returns each channel's selected 24-bit sample. Mastering and Mastering2 also map the six Dither menu entries to processing modes 1 through 6, from Dark to Bypass. MasteringMono advances the generator after each Paul Dither draw. The original AU reused the same value, making the difference between successive draws zero after the first sample. |
| Melt | Match the 16,000-sample cursor period to the mirrored writes. Keep feedback damping between zero and one and retire an overflowing accumulator on the affected channel. |
| Meltdown | Divide the current frame number by the peak position in floating point on each channel. Exclude samples below the denormal threshold from both the peak scan and the wet gain path. |
| NodeDither | Keep every random draw until the selected time, including the first after wrap. Alternate whole draw ages to keep the mean delay without interpolating the noise. |
| NonlinearSpace | Update feedback from sums over 256 network frames. Keep the three comb reads adjacent in a continuous recording after a size change and bound writes at ±8. Start the wet path from the actual input, clear tiny writes and release the filter histories as Treble closes. |
| NotJustAnotherDither | The 32-bit path returns each channel's selected quantized value. |
| OneCornerClip | Keep each corner target until its threshold changes or the signal leaves that corner. Recognize unity gain and default Voicing at the control’s single precision. |
| BrightAmbience3, MV, MV2 and PitchDelay | Save the original dry mix, then record exact zeros on a silent input. Keep real input, internal regeneration and output dither intact. |
| PitchDelay | Calculate each channel's feedback gain at its record head using the last crossfade. |
| PocketVerbs | Set all delays before the first sample. Subsequent Size changes retune one stage per frame without restarting the sweep. Clear the part of each delay already read only if its length changes. Room's internal taps use the ungated wet level. Each channel applies its own gate only at the final mix. Advance the oldest feedback tap of stage Z in all six modes so Zarathustra receives the last three samples in order. |
| Point | At center match both detector pairs and return the trimmed sample. Keep the original gain up to 2× or an expanded magnitude of 1. Above both, use the greater of unity and the trimmed magnitude times the gain softened toward 4×. |
| Desk, Desk4, TransDesk and TubeDesk | Keep the signed sum of sine-shaped changes within the drive range. Preserve the direct contribution on a polarity reversal. When the input falls, reduce the retained level by the shaped step or a release with a 2.9 ms time constant. Keep at most one extra sine knee above the current level. |
| Desk4 | Above a change of two in either direction, ease the slope saved for the delayed subtraction toward a magnitude of four. Apply the input weighting afterward. |
| Desk4, TransDesk and TubeDesk | Advance the supply detector by one slot per sample, including the wrap. |
| PowerSag, Desk4, TransDesk and TubeDesk | When the averaging window changes, subtract the old mean and add the retained samples at the new weight. Skip the usual retirement on this frame because the retained sum already excludes it. |
| PowerSag | Wrap the supply detector after exactly 4,000 steps. |
| PowerSag2 | Sum the selected number of recent magnitudes directly and apply the detector ceiling only to the result. |
| PurestEcho | Retain every frame across wraps. A continuous history replaces the mirrored write cursor, which overwrote the first sample and one sample per revolution. |
| PhaseNudge | Use the initial delay sentinel for the startup jump. A later sweep across all 1,501 steps still initializes each returning tap. |
| RawGlitters and RawTimbers | Use the current quantizer scale for all three samples, preventing spikes when Bit Depth or Resolution Loss changes. |
| PurestWarm2 and Shape | Initialize the low-pass filter history to zero on construction and carry it across block boundaries. |
| ResEQ | Compute the next two response coefficients per audio frame. The reference repeats the calculation even after the response settles. |
| Slew4 | Each channel interpolates using its own filter depth. Wrap after a whole number of every window and let a constant input release the detector before it reaches subnormal values. |
| AutoPan | Start at the lower end of the normal speed range, keeping the initial phase and the random speed changes on later cycles. |
| SoftClock3 | Recompute swing from Flavor each block, including blocks where the tempo is unchanged. |
| SoftClock, SoftClock2 and SoftClock3 | Give Pattern 0 (Unaccented) a finite initial beat and clear the downbeat accent from the previous pattern. |
| SoftClock, SoftClock2 and SoftClock3 | Stop the internal pitch increment before a silent pulse produces subnormal values. Leave the phase and dither sequence alone. |
| SoftClock, SoftClock2 and SoftClock3 | Carry fractional sample time between beats and wrap at the exact period. Tempo or Subdivision changes preserve elapsed samples. A shorter period that has already elapsed advances one beat. |
| StarChild and StarChild2 | Retune the taps only when the spacing or count changes. Preserve the original clock and the reset at the bottom of the pitch sweep. Use a 32,768-frame history for its full travel. |
| Surge and SurgeMono | Use the persistent detector maximum through block boundaries. |
| Texturize and TexturizeMS | Release both retained filter values after two consecutive silent samples on a channel, mid or side. Test for silence before injecting noise. |
| Tape | Attenuate before the filter split in the single path. Positive Slam still drives only the filtered signal. |
| FastDistance, Ultralight and Ultralight2 | Keep recently deselected stages tracking the input. After 2,048 inactive host frames, seed them from the input on return. Include skipped frames in the age. |
| FastDistance2 and Ultralight3 | Release the four positions and velocities as the distance filter closes. |
| Ultralight, Ultralight2 and Ultralight3 | Per channel, pass the four decayed feedback lanes unchanged up to a combined Euclidean norm of 1. Above it, scale them together toward a norm of 2. At zero Damping, normalize the first version’s high-pass gain at Nyquist. In versions 2 and 3, feed silence to the room at the longest finite decay while keeping the predelay live. |
| Ultralight3 | Fade between the reverb matrix and the zero-damping monitor before mixing wet and dry. |
| VerbTiny | Use the same half-scale reconstruction gain as the original AU and single path. |
| X2Buss | Omit the decoder found only in the original double-precision path. Both precisions now follow the standalone Mac AU and single-precision VST. ConsoleX2Buss still decodes the channel sum. |
| ZHighpass | The 64-bit path applies input trim once. |
| FastDistance, Ultralight, Ultralight2, Ultralight3 | Record the dry sample at host rate and mix it after wet reconstruction. Check both paths for float overflow before the split. |
| kCyberCity, kRockstar, kRockstar2, Ultralight, Ultralight2, Ultralight3 | On the design clock, soften only the room send above 8 toward 16 before accumulating input. This keeps an extreme finite impulse out of the predelay and feedback histories while leaving the direct level intact. |
| BezEQ2 | Anchor the flat path to 4094 frames at 44.1 kHz. Align both low passes, blend moving heads and apply adjacent gain differences so equal settings cancel. Reconstruct both residuals on the same whole host frame as the direct treble. |
| Silken | Keep the center aligned to the longest available window for the rate. Preserve the relative timing of the wet taps and dry reference. |
| CrunchCoat | Fade below one update per second and invalidate the tank and interpolation history after 2,048 inactive frames. A brief restart counts only the frames it actually advances. |
| kCyberCity, kRockstar, kRockstar2 | Keep the independent room signal running through silence. Bound the color drift at ±8 and the feedback drift at twice the venue limit in either direction. The separate input noise guard stays low. |
| Elation | Give both channels of all four gain stages a release floor proportional to their remaining attenuation and inversely proportional to the sample rate. |
| Podcast | Keep the positive gain guard and ordinary gain hold. For each channel arm the emergency release below 1/4 stage gain and 1/8 combined gain through that stage. Reach full strength at 1/8 and 1/16 respectively. Hold that strength during a pause below 1e−6 input magnitude. Only armed stages recover toward unity. |
| Console8BussHype, Console8BussIn, Console8ChannelHype, Console8ChannelIn, Console8SubHype, Console8SubIn | Limit each input to ±32 before it reaches the slow offset estimator. Exercise the opposite channel and the first quiet return separately. |
| Swell | Clear each closed envelope once its magnitude falls below 1.18 × 10⁻²³. |
| SubTight | Process the two complete compensated slopes with independent histories and blend their signed outputs. Keep the earlier protection against excess gain. |
| BiquadHiLo, ConsoleXChannel, ConsoleXPre, ConsoleXBuss, ConsoleHBuss, Cabs2, ConsoleX2Pre, ConsoleX2Channel, ConsoleHChannel, ConsoleHPre, CStrip, CStrip2, EQ, Density3 | Fade each bypass against its local input. Keep the last valid cutoff during the fade, preserve the decaying memories and ramp moving sections before engaging the next setting. |
| Zoom, Hypersoft, Tube, Tube2 | Evaluate the old and new nonlinear orders separately. Where the transfer has memory, fork it before blending the two results. |
| AngleEQ, AngleFilter, Creature, ChimeyGuitar, ChimeyGuitar2, PointyGuitar, PunchyGuitar, PointyDeluxe, PunchyDeluxe | Blend complete stage contributions including AngleEQ’s mid and residual paths, signed taps, ChimeyGuitar compression, speaker stages and all ten bands in each Deluxe chain. |
| PrimeFIR, Silken | Blend coefficients in sample coordinates, carrying forward the previous response and gain when a further edit interrupts a transition. |
| FastDistance, Ultralight, Ultralight2 | Advance the bypassed poles while interpolating the selected depth and retain the active decay through short reversals. |
| BussColors4, EveryTrim, HermeTrim, IronOxideClassic, IronOxideClassic2, IronOxide5 | Ease gains in two short stages and retarget from the current output on reversal. Retain the exact steady gain. |
| SampleDelay, SampleUndelay | Keep the write timeline moving and overlap the old and new reads. Preserve the compensated dry reference of SampleUndelay. |
| Balanced, Console0Channel, Console0Buss, ConsoleLAChannel, ConsoleMCChannel, ConsoleMDChannel, Inflamer | Blend the downstream gains and pan contributions. Restore the exact powers of two at rest, including mute and the maximum setting. |
| DeCrackle, DeNoise, Ultralight2 | Fade the monitor separately from the main blend. Continue the detector or predelay while the return is changing. |
| Apicolypse, Calibre, Cider, Crystal, Elation, Luxor, Neverland, Precious | Fade input to the convolution and let contributions already recorded finish in order. Use independent trim and blend ramps. |
| BussColors4 | Interpolate calibration on a live change. After a quiet interval initialize the next attack directly from the selected model. |
| ToTape7, ToTape7Mono, ToTape8, ToTape8Mono | Fade the head-bump contribution on each channel and let its state release when disengaged. |
| DeRez4, DeRez5 | Run both Brightness passes through bypass and overlap the two filter periods when the selected interval changes. |
| DeRez4, DeRez5 | Blend the bass correction independently on each pass, including a one-frame visit to zero. |
| ConsoleX3, ConsoleX3Mono | Let the raw request start a reversible transition. Apply the smoothly varying tape correction in proportion to that transition. |
| Dynamics3, Dynamics3Mono, ConsoleX3, ConsoleX3Mono | Fade compression participation while the detector finishes the pending attack and releases into bypass. Use the same schedule in mono and stereo. |
| ConsoleX3, ConsoleX3Mono | Release only the inactive tape correction. Keep the other strip sections, their histories and control timing live. |
| Gatelope, Gatelinked | Pass fresh attacks immediately. Measure the outgoing difference between the two filters. When lowering Threshold opens the gate, include the stored level in both filters to avoid a sudden step. Ease in the outgoing release from 1e−6 to 2e−6, above which the full 0.5 ms overlap applies. |
| DeRez, DeRez2 | Use the original residual cycle fraction as the weight of the preceding sample. Soften only the crossing tick and ramp the softening amount during edits. DeRez2 can substitute the previous dry sample on changes to either channel. |
| DeRez4, DeRez5 | Keep the original whole-tick Bass Cut periods at the design rate. Crossfade two live capture clocks during DeRez4 subdivision edits and retain the per-channel adaptive clock in DeRez5. Fade a stopped clock independently of the tone passes. |
| PitchNasty | Let the integer writer lap independently of playback. Blend two readers when Grind changes. Reverse the extra head travel of an isolated speed edit on the next tick. |
| AngleFilter, AngleEQ, ChimeyGuitar, ChimeyGuitar2, PointyGuitar, PunchyGuitar, Cabs2, ConsoleX2Pre, ConsoleX2Channel, ConsoleHChannel, ConsoleHPre, ConsoleX3, ConsoleX3Mono | Keep the standalone AngleEQ response using bilinear pole mapping. Preserve the coupled 44.1 kHz AngleFilter, guitar and Cabs2 cascades and the original 96 kHz console angles. Damp the nearly closed state and preserve stage counts and channel order. |
| CStrip, CStrip2, EQ, Density3, VoiceTrick, Gatelope, Gatelinked | Map each stage on its own update grid. Preserve alternating lanes and the original 44.1 kHz response, including during a new gate attack. |
| Capacitor, Capacitor2, Tremolo, VoiceTrick | Scale the retained control chase by elapsed time without restarting it at a block split. |
| IronOxideClassic, IronOxideClassic2, IronOxide5 | Record both interleaved phases and rescale each integrator including its input weight. Preserve the 44.1 kHz coefficient law. |
| MV2, BrightAmbience3 | Use matched bandlimited input and return around the 44.1 kHz feedback paths. Preserve native foreground audio and align its delay with the return. |
| MV, MV2 | Fade entering and leaving stages on both write and return. Count a partly audible stage as active until its fade ends. Feedback switches on the next processing step in both versions. |
| BrightAmbience2, BrightAmbience3, Ensemble, StarChild, StarChild2 | Read both selected groups at the same write time. Blend normalized sums and retain independent motion and wear state through the switch. |
| Chorus, ChorusEnsemble, Ensemble, StarChild, StarChild2 | Preserve the coupled emphasis, taps and movement in the chorus family and the grain table and wear in StarChild at 44.1 kHz. Mix the filtered return with aligned, full-band direct audio. |
| Chamber, Chamber2, Verbity, Verbity2, Galactic, Galactic3 | Keep the tank, damping and modulation together at 44.1 kHz. Band-limit both directions, compensate the delay and apply the original mix curve at the host rate. |
| Chamber, Chamber2, Verbity, Verbity2, Galactic, Galactic3 | Overlap read positions for moving delays. For Chamber2 identify cuts by sample age and taper the splice while retaining the intended recall. |
| VerbThic, VerbTiny | Divide a boundary frame between consecutive intervals and carry elapsed time. Retain the design interval and the sum gain for each independent clock. |
| MatrixVerb, Reverb | Run the modulated and comb networks, including predelay, on the 44.1 kHz clock. Band-limit capture and return. Keep the input send separate from return gain. |
| MatrixVerb, Reverb, NonlinearSpace, Infinity, Infinity2 | Record continuously. Blend moving taps and internal tone settings. Keep all three neighboring comb reads together and share the remaining Infinity read weight across both heads and damping previews. |
| GlitchShifter, TripleSpread | Keep the 65536-frame source, search and splice windows on the 44.1 kHz grid. Align the native dry signal and preserve the emphasis and interpolation delay through unison. |
| Echojam | Raise Speed to the ratio of the host rate to 44.1 kHz before rounding the reciprocal. Keep the integer subdivisions, fractional carry, pattern fade and squared dry gain. |
| WoodenChest, WoodenBox | Preserve the resonators and fractional subdivisions at 44.1 kHz. Band-limit the input and the return and keep the squared dry balance at host rate. |
| Cans, CansAW, kCathedral5, kStation, kAlienSpaceship, kGuitarHall2, kWoodRoom, kBeyond, kCathedral4, VerbSixes, TakeCare, kPlate140, kPlate240, kGuitarHall, kCathedral3, kCosmos, ClearCoat, CloudCoat, CreamCoat, CrunchCoat | Advance the modulation generator, predelay and bass history on the original tank clock. Preserve each subdivision and the aligned host-rate foreground. Keep CrunchCoat on its existing independent path. |
| Cans, CansAW, Echojam, WoodenBox, WoodenChest, CloudCoat, ClearCoat, CreamCoat, CrunchCoat | Close the affected return before clearing and retuning a pattern. Reopen the original pattern on an early reversal. Ease the seat mix separately and keep the direct signal live. |
| kAlienSpaceship, kCathedral5, kGuitarHall2, kStation, kWoodRoom | Read two positions from a continuous recording in each of the eighteen lines. Overlap the listener positions for two milliseconds and preserve each stereo tap order. |
| kPlateA, kPlateB, kPlateC, kPlateD, kChamberAR, kCathedral, kCathedral2 | Band-limit both directions around the 44.1 kHz plate and cathedral paths, including detector and decoding. Keep wet and dry gains at the host rate. |
| kPlateA, kPlateB, kPlateC, kPlateD | Blend two read positions in a continuous half-second history. On reset invalidate old positions using the write count. |
| Doublelay, StereoDoubler | Scale the eight-head ring, search and fade lengths in seconds. Keep the unison and emphasis phase at native rate and place the feedback return one design tick back. |
| Doublelay | Keep a one-second stereo recording and overlap each channel’s old and new taps independently. Invalidate stored audio on reset without clearing the full recording. |
| Doublelay, StereoDoubler | Keep the dry and wet signals running independently during a two-millisecond blend. Apply each gain to the corresponding host frame. |
| TapeDelay2, PitchDelay | Use a 44.1 kHz tape clock with bandlimited capture and return. Keep the independent mix gains at host rate. |
| PitchDelay | Crossfade both previous and requested spans at the same oscillator phase before returning the result to the feedback path. |
| TapeDelay2, PitchDelay | Ramp the shared frequency and Q over two milliseconds of tape time. Commit both sets of coefficients only on tape ticks and preserve the running filter responses. |
| TapeDelay2, PitchDelay | Slew speed, feedback and modulation on the tape clock. Smooth the mix over two milliseconds at host rate. Preserve the pitch bend as the tape accelerates. |
| kCyberCity, kRockstar, kRockstar2, VerbSevens | Run kCyberCity at 44.1 kHz with 22.05 kHz reflections. Restore the other three to their 48 kHz normalization. Keep the detector, subdivisions and post-filter together and mix with the aligned direct signal. |
| kCyberCity, kRockstar, kRockstar2 | Keep recording all eighteen early lines continuously. Blend the old and new read positions on the actual reflection clock. Advance the mix ramp separately at the host rate. |
| kRockstar2 | Run all 26 stages of each cascade. Ramp distance in pole units and blend adjacent outputs at the corresponding update rate. Check the first distance excursion against a four-block C++ replay. |
| Galactic2 | Apply drive at the wet input. Run damping, feedback, decoding and final averages at 44.1 kHz. Band-limit the capture and return before mixing with the aligned native foreground. |
| Galactic2 | Crossfade each of the twenty stereo averages in two milliseconds, with zero slope at the endpoints. Keep every previous input current even while bypassed. |
| Galactic2 | Ramp the dry and wet balance and input gain in host time and regeneration in tank time. Initialize all three at the loaded settings. |
| Air2, Energy2 | Band-limit both conversions around the 44.1 kHz resonators. Select controls at the input window center. Delay the original audio by twice the conversion half-window before summing and report that integer delay to the host. |
| Air2, Energy2 | Advance all eleven bands even at zero gain. Ramp their levels over 88 design ticks and smooth the blend on the host clock. This replaces the old 2,048-tick hold for these two effects. |
| Air2 | Run the single and alternating Air pairs together. Crossfade their contributions over 2 ms before the Silk curve, reversing smoothly on a quick return. |
| Hype, Console8BussHype, Console8SubHype, Console8ChannelHype, Console8BussIn, Console8ChannelIn, Console8SubIn, Console8LiteBuss, Console8LiteChannel | Interpolate the native history in Hype. For Console8, take the previous two consecutive samples up to 49 kHz. Above it use the calibrated 96 kHz history. |
| ConsoleHBuss, ConsoleHChannel, ConsoleHPre, ConsoleX2Buss, ConsoleX2Channel, ConsoleX2Pre | Keep the four-then-two averages and original slew interval on the 96 kHz console paths. TapeHack2 and ToTape9 use the original host-rate averages, adding stages at 88.2 and 176.4 kHz. |
| ResEQ, ResEQ2, ConsoleMCChannel, ConsoleMDChannel, ConsoleLAChannel, Hull2 | Preserve the spacing and weights of the design taps. Use a 96 kHz minimum for ResEQ2 and both MCI strips. Keep the original ResEQ, LA strip and Hull2 bass corrections separate. |
| Pear, Pear2, PearEQ, PearLiteEQ, FatEQ, DeNoise, ConsoleMCChannel, ConsoleMDChannel, ConsoleLAChannel | Keep native delay substitutions for single Pear stages. Preserve the linked detectors and repeated nonlinear networks on the design grid. For the MCI strips retain the 96 kHz low split and project the four fast sections together above 96 kHz. |
| SubTight, ConsoleMCChannel, ConsoleMCBuss, ConsoleLAChannel, ConsoleLABuss | Keep the design input level and retime the stored bass value. Iterate the implicit sine feedback in the reference and use a bounded Newton solve in the processor. |
| ConsoleHChannel, ConsoleHPre, ConsoleX2Channel, ConsoleX2Pre, Discontinuity, Discontapeity, ConsoleXChannel, ConsoleXPre, ConsoleXBuss, Distance3 | Keep the drive and pole update at the reference of each head. Use 96 kHz gain for the console paths and the original unity-ratio gain elsewhere. Stop at the final tap, filtering ultrasound before the full-band delay. |
| ConsoleHChannel, ConsoleHPre, ConsoleX2Channel, ConsoleX2Pre | Ramp the actual trim, tape drive and bypass mix over 2 ms. Keep both heads and the averages running on bypass. Smooth Operating Level on the related moving-head stages and the output drive in Discontapeity. |
| BigAmp, MidAmp, LilAmp, FireAmp, LeadAmp, GrindAmp, CrickBass | Use the high-rate 96 kHz valve path and 48 kHz cabinet cycles. Preserve the CrickBass channel asymmetry. Bound overload before interpolation. Delay the final direct path and its mix gain together, then add the reconstructed amplifier return once per host frame. |
| Apicolypse, Calibre, Cider, Crystal, Elation, Luxor, Neverland, Precious, BussColors4 | Keep the original tap ages, sag windows and alternating detection on the common 44.1 kHz clock. Separate the direct full-band transfer where the network permits. |
| Cabs, StereoChorus | Convert audio in both directions around 44.1 kHz and align controls with the input window. Report the full filter delay. Roll off Cabs at 21.3 kHz on the internal clock before reconstruction. |
| StereoEnsemble | Keep the full-rate stereo recording and evaluate all twelve design taps at fractional sample positions. Mix the direct path at the host rate. |
| StereoEnsemble, StereoChorus, Cabs | Crossfade the two sets of taps, advancing each recording and modulation phase just once. Smooth Effect Level, Speed and the continuous cabinet levels over 2 ms. |
| Fracture, BassDrive, ZOutputStage, HardVacuum, NCSeventeen, Drive, DrumSlam, Dyno, Loud, Spiral2, SquareRoot, Facet, Mojo, PurestSaturation, OneCornerClip, Coils, Longhand, TapeHack, TapeHack2, uLawEncode, uLawDecode, MultiBandDistortion, Pafnuty, Distortion | Interpolate the continuous normalized controls through two one-millisecond ramps before evaluating the transfer curve. Load the first preset immediately and leave the Distortion selector discrete. |
| PearEQ, PearLiteEQ, FatEQ, SmoothEQ, SmoothEQ2, SmoothEQ3, BezEQ, BezEQ3, BezEQ4, PunchyDeluxe2, PointyDeluxe2, ChimeyDeluxe, Srsly2, Srsly3, MackEQ, Parametric, EQ, CStrip | Use the same two ramps on the continuous bands and trims selected in continuous.rs. Include the three tone controls as well as output gain in EQ and CStrip. Keep discrete modes separate. |
| Pressure4, Pressure4Mono, Pressure5, Pressure6, Pressure6Mono, Pyewacket, PyewacketMono, Dynamics2, Dynamics2Mono, Logical4, BeziComp, BeziCompMono, StoneFireComp, VariMu, PurestSquish, Point, Thunder, Pop, Pop2, Surge, SurgeTide, SurgeTideMono | Ramp selected continuous controls before calculating gain reduction. Release both Point detectors as the control returns to center. Keep the timing of unselected controls. |
| Dirt, Edge, XHighpass, XLowpass, XBandpass, Biquad, BiquadOneHalf, BiquadDouble, BiquadTriple, BiquadStereo | Ramp only the selected normalized controls. Biquad variants use this path for the wet balance. The driven filter corrections below also smooth cutoff. Keep filter type selectors discrete. |
| BigAmp, MidAmp, LilAmp, FireAmp, LeadAmp, GrindAmp, CrickBass | Smooth the input gain and tone before the first driven stage. In the guitar amps smooth output and mix too. Keep the cabinet and speaker history intact. |
| Dubly, Dubly3, Texturize, TexturizeMS, MidSide, TapeBias, Tape, AutoPan, BitGlitter, BassKit, DubCenter, DubSub, FathomFive, OrbitKick, OrbitKickMono, Preponderant, ADT | Ramp the selected continuous controls before the original calculations. Keep address changes, trigger settings and controls with their own timing separate. |
| ZBandpass2, ZHighpass2, ZLowpass2, ZNotch2 | Move all four controls together in normalized space over two milliseconds. Run the reference one frame at a time so the older block ramp does not interpolate a second time. |
| Surge, SurgeMono, SurgeTide, SurgeTideMono, BrassRider, OrbitKick, OrbitKickMono | Capture the controls at the analysis center. Keep gain application at the native rate in the riders and align the dry and synthesized attacks in both OrbitKick versions. |
| Dattorro, Suzan, Donut | Anchor the entire serial filter and its modulation at the 44.1 kHz setting. This keeps the upper shelf and resonance together. Report the conversion delay. |
| SlewSonic, Ditherbox, Monitoring, Monitoring2, Monitoring3 | Use a physical difference interval in the embedded monitors. Standalone SlewOnly subtracts the previous host sample. In SlewSonic keep the slope and 25 kHz bandwidth together at 96 kHz. |
| XLowpass, XHighpass, XBandpass | Run the three wet filters on the design grid, band-limit both conversions and select the controls at the input window center. Cache unchanged tuning. Align the unfiltered dry signal and report the delay above 44.1 kHz. |
| XNotch, XRegion, ZRegion, ZRegion2, ZLowpass, ZLowpass2, ZHighpass, ZHighpass2, ZBandpass, ZBandpass2, ZNotch, ZNotch2 | Preserve the offset, feedback, drive, cutoff and compensation together on the 44.1 kHz design grid. Restore the direct component at host bandwidth after aligning its delay. Measure the late return after equal elapsed time. |
| XLowpass, XHighpass, XBandpass, XNotch, XRegion | Move the normalized controls before tuning. When a direct cutoff falls by more than 1/16 of its travel, bound both ramps to that distance from the new setting. Activate or park the additional Region bands with the requested ending frequency. |
| BassAmp, BassKit, DubCenter, DubSub, FathomFive | Start the 44.1 kHz analysis grid at frame zero. Convert the generated bass separately from the direct signal, align their returns and report the delay. In FathomFive, use the original silent interval to keep ringing from toggling the octave divider. Compare the release at equal elapsed times. |
| Texturize, TexturizeMS, DarkNoise | Clock noise generation at 44.1 kHz. Retain unfiltered full-band dry, mid and side audio. Delay the Texturize direct paths to match conversion and report the delay. DarkNoise only needs output conversion, so its input and blend stay undelayed. |
| ToneSlant | Retain the original triangular response. Read each delayed term on the fractional 44.1 kHz grid. |
| ResEQ2, ConsoleMCChannel, ConsoleMDChannel, ToneSlant | Record the entire history and interpolate the direct and delayed weights together over two milliseconds. Retarget from the last rendered response. |
| Balanced | Track the exponent through five short ramps totalling at most two milliseconds. Return the exact power of two when settled. BitShiftGain, BitShiftPan and BitDualPan switch gains immediately. |
| CStrip, PurestEcho, ADT | Index the original weighted taps in 44.1 kHz samples on a continuous stereo recording. Scale the ADT glide by elapsed time. Exercise both voices and all four echoes at eleven rates. |
| Vibrato | Read the original curved tap at fractional ages on the same 44.1 kHz grid. Correct emphasis and the advances of both oscillators, including the fractional integral of the FM sweep. |
| CStrip, ADT, Vibrato | Overlap both read positions on a shared history. Keep small ADT moves gliding, and ramp Vibrato FM and mix independently. |
| PurestEcho | Ramp the four tap levels. Jump to all four new read positions immediately on a Tap 4 Delay edit so the short-delay pitches can change on the beat. |
| Pressure4, Pressure4Mono, Pressure5, VariMu, Pop, Pop2, Thunder, PurestSquish, BlockParty | Keep each speed in design units. Advance attack, release and speed in physical time. Preserve the interleaved detector spacing of PurestSquish and the coupled BlockParty curve. |
| VariMu, Pop | Keep both minimum detectors on their original grid. VariMu applies detector gain to native audio. In Pop the comb, detector and feedback share the 44.1 kHz grid. |
| Overheads | Count active input across the entire detector period and release at zero compression. Apply gain reduction on the corresponding design sample, with the dry signal and trim at host rate. |
| Overheads | Compare both samples at the current trim. Ramp the actual gain and blend, and overlap both detector positions during Sharpness changes. |
| ToTape5, ToTape6 | Run the coupled tape model at its 44.1 kHz design rate. Above that rate, resample the wet contribution and align the full-band dry signal with the reported delay. |
| ToTape5 | Advance the one- and two-sample feedback recurrences continuously and crossfade the three output choices. Taper the third tap to zero at both ends, preserving the midpoint. |
| ToTape5, ToTape6, ToTape7, ToTape7Mono, ToTape8, ToTape8Mono, ToTape9, ToTape9Mono, Flutter, Flutter2 | Ramp the selected gains, transport and tone controls independently over a millisecond. Use the original targets immediately on reset. |
| PrimeFIR, Silken | Preserve the original 44.1 kHz window and the full overlap during automation. Silken projects its taps into host time. PrimeFIR retains the exact sparse grid and compensates for conversion. |
| SampleUndelay, Golem | Scale each neighboring read separately from the 44.1 kHz grid. SampleUndelay has a 50 ms center plus whole-frame alignment and interpolation support at fractional durations. Show physical fine and fractional times at the saved positions. |
| ResEQ2, ConsoleMCChannel, ConsoleMDChannel, ConsoleMCBuss | Keep both samples of the 96 kHz MCI resonator, Pear crossovers, three MC averages and MC sub trims. Use at least 96 kHz for the channel strips and retain the fixed 96 kHz master limiter feedback. |
| Biquad, BiquadDouble, BiquadTriple, BiquadStereo, BiquadOneHalf, BiquadNonLin | Run the filters on project samples. OneHalf reflects its lower peak around a quarter of the project rate. Open each new cascaded response over one millisecond. |
| BiquadNonLin | Ramp frequency, resonance, nonlinearity and mix on the input clock and carry the controls with the corresponding samples. Preserve the discrete choice of response. |
| NodeDither, PaulWide, BuildATPDF, DoublePaul, Ditherbox | Move the tap positions together using the remainder of the design interval. Read distinct whole draws. Keep rejection retries within their original frame and each Ditherbox generator independent. Quantize each host sample directly. |
| ConsoleR, ConsoleRMono, MidBump | Keep the 48 kHz integrator intervals and measure the current input peak before decoding. In MidBump apply only the correction at this rate and add the delayed full-band original. |
| ConsoleHBuss, ConsoleHChannel, ConsoleHPre, ConsoleX2Buss, ConsoleX2Channel, ConsoleX2Pre, ConsoleXBuss, ConsoleXChannel, ConsoleXPre | Run the coupled stages with the original 96 kHz drive, slew and filter settings. Use the tick under the input window for control changes. Keep the stereo compressor correction, which explains the difference from the original X channel at high compression. |
| ConsoleX3, ConsoleX3Mono | Use the 96 kHz strip for both channel layouts, retaining the peak and startup corrections. Dampen the almost closed low-pass stage below a normalized cutoff of 0.001. |
| BigAmp, MidAmp, FireAmp, GrindAmp, LeadAmp, LilAmp, CrickBass | Preserve the 96 kHz amplifier and original slower speaker path across rates. Keep the final wet level with the dry frame and separate it from the pre-cabinet mix. |
| ConsoleHBuss, ConsoleHChannel, ConsoleHPre, ConsoleX2Buss, ConsoleX2Channel, ConsoleX2Pre, ConsoleXBuss, ConsoleXChannel, ConsoleXPre | Interpolate the continuous strip controls, including detector thresholds, in normalized space. Select the stepped trim first and then ramp its gain. Do not re-arm a ramp between identical endpoints. |
| Console0Buss, Console0Channel | Keep the two adjacent-sample averages at the host rate. The response darkens at 44.1 kHz and opens up at 192 kHz. Smooth changes to the stepped gains. |
| Console7Buss, Console7Cascade, Console7Channel, Console7Crunch | Run the coupled stages at 96 kHz. Use the original 64-step chase scale independently of callback length and align fader changes to their samples. |
| Console8BussHype, Console8BussIn, Console8ChannelHype, Console8ChannelIn, Console8SubHype, Console8SubIn, Console8ChannelOut, Console8LiteChannel, Console8SubOut, Console8BussOut, Console8LiteBuss, PurestConsole2Buss, PurestConsole2Channel | Use the unfiltered host path through 49 kHz for Console8 and while 30000 / rate ≥ 0.49999 for PurestConsole2. Keep the active filters at 96 kHz and retire stale histories. Report the last clipper’s additional sample in Console8BussOut and LiteBuss. |
| UltrasonX, Ultrasonic, UltrasonicLite, UltrasonicMed, HypersonX, Hypersonic | Use the high-rate 20 or 25 kHz sections at 96 kHz with the selected pole order. Reject frequencies outside the host passband on return. |
| Nikola | Restart the 468-sample discharge at each rising crossing. Keep the host-rate envelope, original waveform offsets and smoothed voltage and mix. |
| Shape, PurestWarm2, Tube, Tube2, SlewSonic | Keep these coupled stages on their 96 kHz timeline. Apply final mix gains after conversion and preserve the hard mute and ceiling on the output side. |
| Hull | Preserve the three original 96 kHz widths, including the longest 2,001-frame history. Retain the full-band direct contribution. Sum complete groups and recompute only the edges. |
| Cabs2 | Preserve the 44.1 kHz cabinet cascade. Split its direct gain from the resonant response so the immediate component keeps its native bandwidth. Ramp both controls. |
| Hype | Interpolate the two history positions in native audio using the two- and four-step spacing of the 96 kHz console design. |
| AutoPan, RingModulator, RingModulatorMono, SoftClock, SoftClock2, SoftClock3, TremoSquare | Initialize phase and random intervals with the original first step at time zero. Preserve fractional wraps and advance in 44.1 kHz time from then on. Apply the result to native audio. |
| FastDistance, Ultralight, Ultralight2 | Match the original delay near DC and attenuation at a quarter of the design rate with a native pole and zero. Use 44.1 kHz for FastDistance and 48 kHz for both room responses. Delay the depth control with the direct signal. |
| FastDistance2, Ultralight3 | Keep monitor and motion together at 44.1 kHz in FastDistance2 and at the 48 kHz room calibration in Ultralight3. Preserve the direct input at zero depth and zero wet level. |
| kCyberCity, kRockstar, kRockstar2, VerbSevens | Keep each original update subdivision relative to its own base rate. Reconstruct the complete return through a bandlimited path with matched direct delay. |
| Chamber, Chamber2, Verbity, Verbity2, kChamberAR, CrunchCoat | Band-limit both directions around the complete 44.1 kHz wet path and its subdivisions. Mix at the host rate with unity on both sides at center. |
| BrightAmbience3, StarChild, StarChild2 | Use one write and read at 44.1 kHz for return and feedback. Convert only the wet audio and mix it with the full-band delayed original. |
| TapeDelay, PhaseNudge, Melt | Choose the legacy 44.1 kHz duration for each step. Keep the coupled stages and their read phases together and align the direct contribution with the reconstructed return. |
| TapeDelay2 | Keep the original transport, head switches and feedback on one bandlimited 44.1 kHz path and apply the mix at the delayed host frame. |
| Chorus, ChorusEnsemble, Ensemble | Preserve the 44.1 kHz emphasis and interpolation together. Keep the wet-dependent depth in Chorus and use the independent host-rate mix for the aligned dry and wet outputs. |
| PocketVerbs | Choose 44.1 kHz for the complete wet network. Follow each input peak independently at full bandwidth and decay the gate by 0.00008 times the cubed control per design interval. Align the gate and direct sample. |
| Flutter, Flutter2, Hombre | Run the motion at the original 44.1 kHz cadence. Read the native tape at the resulting time, using centered interpolation and reporting seven frames when required for flutter. Use fractional taps for all six Hombre positions. |
| GalacticVibe, Galactic, Galactic3 | Initialize the speed to 0.4294967295 and advance it at 44.1 kHz. Preserve native playback in the standalone effect and align the complete modulated return in both rooms. |
| DeRez, DeRez2, DeRez3, Pockey, BitGlitter | Keep capture, filtering and quantization together at the original 44.1 kHz unity ratio. Ramp continuous controls in elapsed time and preserve discrete positions. |
| DeBez | Choose 44.1 kHz for the hold intervals and discrete ratios. Align the original signed mix with the converted return. |
| GrooveWear, CrunchyGrooveWear | Use 44.1 kHz tap ages. Fit the average to the native samples with a denser frequency grid near Nyquist, including the velocity windows. |
| ChimeyDeluxe, ChimeyGuitar, ChimeyGuitar2, PointyDeluxe, PointyDeluxe2, PointyGuitar, PunchyDeluxe, PunchyDeluxe2, PunchyGuitar | Keep the coupled chain at its 44.1 kHz unity ratio. Drive the two guitar gates from the aligned input before filtering. Compensate the final fractional phase of the extra design interval in PointyDeluxe and PunchyDeluxe2. |
| XLowpass, XNotch, XRegion, YBandpass, YHighpass, YLowpass, YNotBandpass, YNotHighpass, YNotLowpass, YNotNotch, YNotch | Choose the legacy 44.1 kHz feedback, saturation and compensation. Keep the direct path wide. The four Y filters smooth edits over two milliseconds. Their YNot counterparts step all six controls and apply Dry/Wet on each host frame. Both families protect the resonator during retuning. |
| ZAcidLowpass, ZBandpass, ZBandpass2, ZHighpass, ZHighpass2, ZLowpass, ZLowpass2, ZNotch, ZNotch2, ZOutputStage, ZRegion, ZRegion2 | Keep the driven signal at the unity-ratio 44.1 kHz operating point. ZBandpass, ZHighpass, ZLowpass, ZNotch and ZRegion take edits immediately. Mix the first stage of Filter Depth and ZRegion’s Dry/Wet at the host rate. Their second versions ramp the controls. Preserve the direct gain and feedback protection in both. |
| AngleFilter | Keep all selected poles and the final response together at 44.1 kHz. Align the bypass fade on both sides of the conversion. |
| Baxandall, Baxandall2 | Keep the two interleaved shelves at 44.1 kHz. Ramp the 48 dB controls independently at each bank update. On large cuts bound the preceding boost before the new crossover rings. Preserve full-band feedthrough. |
| Baxandall3 | Fix their interaction at the legacy 44.1 kHz operating point. Keep the original alternate-channel order and filter-state transfer. |
| BezEQ, BezEQ2, BezEQ3, BezEQ4 | Run the residual crossovers at the original 44.1 kHz ratio. Keep the high branch native and match its gain and delay. Include both BezEQ2 intervals and the conversion when reporting latency. |
| Isolator2, Isolator3 | Choose the legacy 44.1 kHz frequency scale. Represent the flat endpoint before ramping the controls and compensate the two Isolator3 sections on a cut. Report the lookahead once. The first Isolator retains its native Nyquist sweep and instantaneous band gains. |
| Biquad2, Preponderant | Retain the 44.1 kHz windows and detector behavior. Keep the direct signal at native bandwidth and give the Biquad2 signed mix the equivalent host-rate chase. |
| BiquadPlus | Choose 4.41 Hz as the low endpoint. Calibrate the full filter shape on the 44.1 kHz grid, including the passband and stopband. |
| SmoothEQ | Keep the unity-ratio floor of 11.025 Hz and calculate the native coefficients at the actual rate. |
| BiquadStack, BiquadHiLo, Parametric, HipCrush | Preserve the 96 kHz behavior of the parent console bands. Keep the direct terms at host bandwidth and match the fade of the bypassed cut. |
| Exciter | Choose the 96 kHz response to include the third harmonic of a 15 kHz source. Protect the output ceiling after reconstruction. |
| Lowpass, Highpass, Weight, Wolfbot | Use the original 44.1 kHz reaction, slope and decay. Keep full-band direct contributions where present. |
| Holt, Holt2, Kalman | Choose the duration of the original 44.1 kHz steps. Preserve the trend and error feedback and align each native dry term. Highpass2 and Lowpass2 use alternating host samples so their sweep extends to the host Nyquist limit. |
| Dirt, Edge, Coils2, MackEQ, Mackity | Keep the 44.1 kHz unity-ratio nonlinear path intact. Align the unprocessed contribution at the host rate. |
| Mastering, Mastering2, MasteringMono | Process the linked stages at 44.1 kHz. Align the extra design tick to the reported frame and clamp peaks before quantizing once per host sample. |
| Righteous4 | Choose the legacy wear and clip intervals. Match charge and DC gain, use fractional taps for slope and clip memory and leave quantization on the output clock. |
| BiquadOneHalf, BiquadPlus | Ramp BiquadPlus frequency, resonance and signed mix over 2 ms. Ramp BiquadOneHalf over 8 ms and blend the independent responses during a type change. BiquadPlus ramps a type change from the currently audible coefficients. |
| ClipOnly2, ClipOnly3, ClipSoftly, FinalClip, ADClip9 | Keep each decision, input and gain in the same phase. Align fractional periods and report the ceiling of one design tick in host frames. Preserve untouched samples exactly. |
| ADClip7 | Read every overshoot magnitude at its original physical offset. Match both filters and use separate limiter histories for adjacent phases with no added delay. |
| ADClip8 | Use a rational approximation to the design spacing with denominator at most 17. Interpolate between input frames only where needed, align decisions and round the total delay once. Keep the extra eight frames for the interpolation window only when active. |
| OneCornerClip | Retain the two polarity targets independently per phase. Combine the adjacent spacings at the current frame without delaying the input. |
| PeaksOnly | Use a third-order Thiran fractional delay in each native allpass. Keep the integer path exact. |
| AQuickVoiceClip | Run the coupled six-tap and cancellation stages on the 44.1 kHz grid. Limit reconstructed peaks to ±0.98 and report the delay. |
| VoiceOfTheStarship, Noise | Choose 44.1 kHz for random and filter updates. Reconstruct the generator alone where possible. Retain the native foreground and final Distance filter in Noise. |
| ElectroHat | Rectify the input before exciting the shared pattern. Above 64 kHz, alternate the excitation with a held pulse. Sum the two latest samples and blend at the host rate. |
| Cojones, TapeFat, Silhouette | Choose the original 44.1 kHz durations. Align the native foreground, including signed mixes and the balanced Cojones setting, with the converted contribution. |
| BrightAmbience | Count each of the 657 offsets in project samples, through frame 12,679. Fade between independently limited Sustain banks. |
| BrightAmbience2 | Advance the stereo reflection table and feedback on every project sample. Keep the timed cluster fade and the previous feedback divisor during release. |
| Creature | Run the sine cascade on consecutive samples. Scale the extra stages by the square root of the project rate divided by 44.1 kHz, reaching 67 total stages at 192 kHz. Keep the signed output, trim ramps and silent-channel release. |
| Disintegrate | Keep the unity-ratio stages and timing. Blend complete layers or tap ages, retain the immediate read at length one and bound the level of newly engaged layers. Align the final signed mix. |
| DeCrackle | Keep an aligned 99-tick playback delay. Center both detector edges around it, match feedback states and release in seconds, and detect single-frame clicks at host rate. |
| Noise | Join the fast endpoint continuously to the original release curve across the first one percent of Decay with a smoothstep. Preserve the exact endpoint and the rest of the range. |
| TapeFat, TapeDelay | Record once and fade complete averages for two milliseconds. Reverse from the current gain and keep history warm through neutral. |
| Dynamics, DynamicsMono, DigitalBlack | Measure the negative half-cycle and hold in 44.1 kHz periods. Map the gain pole to the same elapsed time and keep the native signal. |
| Dynamics2, Dynamics2Mono | Apply the floor and square at the unity ratio before mapping attack and recovery. Retain 0.75 of the gate error per design interval. |
| Dynamics3, Dynamics3Mono | Quantize at the unity ratio, round the duration to host frames once and advance the linear release in seconds. |
| Dynamics4, Dynamics4Mono | Use the same physical attack and release as Dynamics3. Read the current pre-drive peak and space the four fractional error taps one design tick apart. The detector is causal even at the design rate. |
| ContentHideD | Draw the durations on 44.1 kHz ticks and interpolate the fade in physical time. Keep the native input. |
| SoftGate, SoftGateMono | Take brightness differences on the 44.1 kHz clock and retune the native filter. Align the program path with the detector. |
| Swell | Band-limit only the detector. Capture controls at the center of the analysis window, run hysteresis and the envelope on the original grid and interpolate gain onto the correspondingly delayed native audio. |
| Gatelope, Gatelinked | Use fractional feedback at two design periods. Map both decay factors while keeping the old and retriggered histories separate through the half-millisecond fade. |
| Ditherbox, Monitoring, Monitoring2, Monitoring3 | Read a fractional native tap one 44.1 kHz period back, including history just before a mode change. Keep the quantizer on the native audio. |
| Bite | Use nine consecutive samples centered four frames back. Multiply the bipolar amount by 1.3 times the ratio to 44.1 kHz. |
| Huge, Smooth | Keep the coupled derivative and recovery decisions at 44.1 kHz. Preserve native dry gain and makeup independently. |
| Acceleration, Acceleration2, ToVinyl4, UnBox | Read the three-point differences and peak history in design intervals. Keep the nonlinear decision and averaging stages together at 44.1 kHz in the first three. Use native timed windows in UnBox. |
| Slew4 | Scale detector depth by the sample-rate ratio. Use two host frames of lookahead and even windows of consecutive samples. Keep inactive stages warm. |
| Aura | Use consecutive host samples for the causal velocity average. Retain the damped retuning and tail release. |
| DeEss, DeBess, DeHiss | Keep the correction at 44.1 kHz, including the chosen six-error window in DeHiss. Delay the native signal to match and return only the removed component in the monitor. |
| EverySlew | Generate the correction on the 44.1 kHz clock. Align the native audio for subtraction and partial mixes, including the reported conversion delay. |
| Slew3, PlatinumSlew | Keep the serial network at its original 44.1 kHz timing. Report the conversion delay. The coupled path attenuates content above 22.05 kHz. |
| Point | Keep each alternating detector on its own two-tick history at the calibrated speed. |
| Pressure6, Pressure6Mono | Keep detector speed in design units. Advance attack, release and the speed increment according to the elapsed time. |
| Pyewacket, PyewacketMono | Refer to the native waveform one design interval back with a fractional tap. |
| Thunder | Derive bass trim at unity scale. Keep the filter at host rate. |
| Podcast | Scale the port’s emergency release with the host rate. Preserve gain on ordinary pauses and keep the immediate sign guard. |
| PodcastDeluxe | Use fractional allpasses in the feedback paths to retain the original 23, 19, 17, 13 and 11 design periods. |
| curve, curvemono, Recurve | Fix the hold at 2048/44100 seconds. Map the release pole and gain increments to elapsed time and preserve the immediate gain floor. |
| ButterComp, ButterComp2 | Use a fixed physical hold and release. Read the adaptive history one design interval back. |
| Pop3, Pop3Mono | Derive each attack and release pole from the original unity-rate law. Preserve the corrected detector and linking order. |
| Desk, Desk4, TransDesk, TubeDesk | Evaluate adjacent feedback states one design interval apart. Integrate supply demand at 44.1 kHz where present. Preserve the 2.9 ms bleed. Keep the Desk4 choke and subtraction on one timeline. |
| PowerSag, PowerSag2 | Use periods of 1/44100 s for each step of rectified demand. Preserve the native transfer, signed residual and output limits. |
| PurestSquish | Use the original two- and three-phase spacing in the sidechain. Align controls with the center of the analysis window. Interpolate gain only, leaving audio and makeup native. |
| BlockParty | Keep the coupled wet path at the unity ratio. Align the native clipped dry portion, guard reconstructed peaks at ±0.999 and report the delay. |
| Logical4 | Keep the coupled correction on a 44.1 kHz grid. Delay the native dry and uncompressed ratio terms to match. Apply makeup outside conversion. |
| Compresaturator | Choose 44.1 kHz integration and random updates independently of native dither. Display Expand in milliseconds from the original truncated count. Keep the sine transfer and output native. |
| BeziComp, BeziCompMono | Limit the detector to design ticks. Use phase-local clipping and include the rounded-up duration of one design tick in the total compensated delay. |
| Distance, Distance2, Distance3 | Keep each mutually dependent branch on the 44.1 kHz grid. Align the native dry signal and capture the ramped settings with the corresponding input. |
| AtmosphereBuss, AtmosphereChannel | Chase gain before the split. Evaluate the thirteen slew comparisons at 44.1 kHz. Add the correction to the aligned native signal with the same trim and overload curve. |
| Air | Clock only the contribution from the resonator banks at the documented 44.1 kHz. Retain the full-band native gain or dry signal and align both paths. |
| Air3, Air4 | Keep all four 44.1 kHz prediction ages and the feedback on the same grid. Preserve the original ceiling, direct air gain and Air4 residual balance at session bandwidth. |
| Stonefire | Keep the coupled Air and Kalman estimates at 44.1 kHz. Add the low and middle corrections to the aligned native treble path and bound the sum. |
| StoneFireComp | Keep prediction, band splitting and gain detection on the 44.1 kHz grid. Interpolate the gain on the delayed native input and reconstruct the band corrections. Keep the linked-gain correction. |
| Channel4, Channel5, Channel6, Channel7, Channel8, Channel9, ChannelX | Keep the alternating bass memories and nonlinear slew decisions at 44.1 kHz. Channel5 shapes the float rounding error after conversion at the host rate. Preserve native direct gain except for the filtered Channel9 modes. |
| X2Buss | Preserve all four bands and the independent compressor windows at 96 kHz. Align the one-tick lookahead to the next whole host frame. Keep the standalone decoder fix and smooth all ten controls. |
| SideDull, Sidepass, StereoFX | Use a bilinear delay substitution to retain the physical pole and its endpoints. Evaluate the input-dependent offset in StereoFX at native rate. |
| GuitarConditioner | Retain two high-pass phases at base rate and native slopes of 0.0081 and 0.0256 per design interval. Resolve crossings inside each interval with band-limited midpoint input below 88.2 kHz. |
| DubPlate | Keep the alternating two-period bass cut, both slope comparisons and side subtraction at the unity ratio. Leave the independent linear term at native bandwidth. |
| DubPlate2 | Run the encoded signal, separate shelf reactions and cutter at 44.1 kHz. Smooth the drive before rate conversion and give each shelf bank an independent gain trajectory. |
| FromTape | Keep the randomly blended correction at 44.1 kHz. Align the full-band gain including both trims and mix. Smooth Louder, Softer, Output and mix on the input timeline. |
| MV, MV2 | Count host samples in MV. Keep MV2 on its 44.1 kHz clock with band-limited capture and return. Preserve the first live control settings, dry alignment and retirement of skipped stages in both versions. |
| VerbThic, VerbTiny | Keep the fractional contributions and phase of the inner clocks. Convert the outer connection with matched filters. Retain the original single-precision and AU gain in VerbTiny. |
| kPlateA, kPlateB, kPlateC, kPlateD, kCathedral, kCathedral2 | Use the unity-ratio 44.1 kHz tank, calibrated predelay and matched bandlimited returns. Preserve full-level dry and wet at the midpoint. |
| kAlienSpaceship, kStation, kGuitarHall2, kCathedral4, kCathedral5, kBeyond, kWoodRoom, kCathedral3, kGuitarHall, kPlate140, kPlate240, CreamCoat, CloudCoat, ClearCoat, VerbSixes, kCosmos, TakeCare | Retain the individual 44.1 kHz tank subdivisions and phase laws inside the bandlimited path. Keep each original squared or linear mix curve and its native dry contribution. Ramp internal clock targets in physical time. |
| MatrixVerb, Reverb | Use the 44.1 kHz network with matched analysis and synthesis. Preserve the send to the room. |
| Infinity, Infinity2, NonlinearSpace | Count delay lengths in host samples. Tune both Infinity filters at the session rate. The original Infinity applies Wet to the send and return separately. Keep the interaction of Internal Rate and session rate in NonlinearSpace. Smooth gains without delaying the dry path. |
| Cans, CansAW, WoodenBox, WoodenChest, Galactic2 | Run the coupled paths at 44.1 kHz. Keep seat selection and the original mix exponents at host rate. Apply the output limits to the final sum and initialize Galactic2 at the loaded gain. |
| PitchDelay, TapeDelay2 | Use the same bandlimited connection to both 44.1 kHz transports. Apply return gain to the matching delayed host frame and preserve the pitch bend. |
| Compresaturator, Distance, DubPlate2, FromTape, X2Buss | Ramp the exposed controls in physical time. Apply the alternating shelf changes separately and test the full interval through the reported delay. |
| PurestGain, PurestFade | Evolve the chase divisor in elapsed design frames. Map both fade poles by elapsed time, including the 4000-frame slow fade, and preserve exact mute and unity. |
| Console4Buss, Console4Channel | Advance the same chase by elapsed time. Compare the buss signal with its value one design interval ago at the native rate. |
| PurestDualPan, Console6Channel, Console9Channel, Console9Buss, Console9ChannelMono, Console9BussMono, RingModulator, RingModulatorMono, Fracture2 | Give continuous edits two consecutive millisecond ramps, start at the loaded control and leave the Fracture2 stage selector separate. Preserve exact endpoints and native processing. |
| DCVoltage | Ramp the control over two milliseconds and settle at the exact requested DC value. |
| SmoothEQ2, SmoothEQ3 | Use 96 kHz for the second edition’s coupled return and keep its direct treble factor at host rate. In the third, fit the exponential delay to the crossover phase at native rate. |
| Srsly, Srsly2, Srsly3 | Scale Q by the relative sine-to-angle factor at each center. Keep full native bandwidth and smooth the five original Srsly controls. |
| Focus | Keep the nonlinear band on the 44.1 kHz grid with a native residual. Crossfade shapes and ramp the other settings. |
| CStrip, CStrip2, EQ | Preserve the alternating network at 44.1 kHz. Gate CStrip before conversion, keep its user shift separate from latency and blend the full-band bypass. Smooth all continuous tone edits. |
| Capacitor, Capacitor2 | Rotate the six filter pairs at the host rate with zero added latency. The high-pass notch follows one third of the sample rate. Retain the release near zero cutoff and limit Capacitor2’s modulated coefficients to 1.5. |
| VoiceTrick | Keep the six-phase network at 44.1 kHz and match the direct coefficient on both clocks. Retain opposite mono polarities. |
| Elliptical, Hermepass | Match the original one-pole delay at native rate. Keep the low-frequency subtraction and phase together. |
| Density3 | Match slope and magnitude at 11.025 kHz using the reciprocal squared response. Preserve drive, dry gain and the engage switch. |
| ResEQ | Keep the window, history and two coefficient updates per tick together at 44.1 kHz. Read before writing and align the native dry component. |
| SubTight | Run the bass subtraction at the unity-ratio rate and preserve the native unity contribution. |
| AngleEQ | Keep the predictor at its unity rate ratio. Compute the direct high-frequency gain from alternating input and smooth it with the mix. |
| Pear, Pear2 | Keep the native fitted first edition. Clock the coupled second edition at 44.1 kHz with native treble and dry paths. Blend stage sums and preserve exact stepped endpoints. |
| PearEQ, PearLiteEQ, DeNoise | Keep the entire network at its design rate. Raise the native direct treble gain to the actual pass count, preserving signed monitoring and dry balance. |
| FatEQ | Clock the stages and one-tick limiter together. Align the native treble and wet return at the next whole host frame after lookahead, report the combined delay and bound the result. |
| Hull2, ConsoleLAChannel | Fit a second-order allpass to the desired delay at DC and 14.7 kHz. Use an exact tap at integer spacing and smooth the band gains. |
| ConsoleLABuss, Interstage | Keep the coupled feedback on its original grid. Preserve full-band small-signal gain and limit the Interstage residual. |
| NCSeventeen | Solve for the alternating delay at native rate. Keep distortion recovery in physical time. |
| Deckwrecka | Keep both on the same grid. Preserve 1 − Wreck² at host bandwidth, align the paths and smooth Wreck. |
| DubSub2 | Run the whole bass return at its unity ratio, preserve the retuning guard and smooth all three controls. Align the full-band dry branch. |
| DarkNoise | Keep the fixed draw rate and moving bin count. Smooth output level and wet mix without delaying direct audio. |
| Pop | Keep the 1450-tick comb, detector and single-step feedback on one grid and compensate the native dry path. |
| Pressure5 | Run detection, mixing and clipping on the 44.1 kHz grid. The two ultrasonic guards bypass there. Compensate one lookahead tick, restore the delayed native dry contribution and clamp the result at the original ceiling. |
| Overheads | Reduce gain on the tick that detected the hit. Keep the dry and trim paths aligned at host rate and wake on transients between detector centers. |
| RetroBass | Keep the unity-ratio response of the bass pole. Read the compensation differences at fixed physical ages. |
| Floor | Keep the native signal path. Model each feedback delay by a first-order allpass, retaining direct feedthrough and near-DC release. |
| SubsOnly | Map the 2250/44100 reference pole by elapsed time for each of the 26 passes. |
| Ditherbox, Monitoring, Monitoring2, Monitoring3 | Use the physical decay from SubsOnly in the subwoofer position. Keep output quantization on actual samples. |
| ADT, PurestEcho, StereoEnsemble, Vibrato | Fit each design tap on the native recording. Correct the first moment for moving curved taps, extend the frequency fit near Nyquist and match Vibrato emphasis phase with an allpass. |
| Doublelay, StereoDoubler | Keep the 2300-tick head travel, 1100-tick search and 32-tick splice through zero speed. Smooth Doublelay feedback and return it one design tick later. |
| GlitchShifter, TripleSpread | Preserve the original 65536-frame crossing grid at the chosen rate. Smooth pitch, feedback and gain. Align the native dry component. |
| DeRez4, DeRez5 | Clock all coupled stages together. Preserve the native direct contribution of DeRez5 when interval and trim are open, Bright is neutral and Bass is zero. |
| Dattorro, Donut, Suzan | Fix the entire integrator network at the chosen rate, including all three linked stages of Suzan, and smooth parameter moves. This intentionally gives up host-relative tuning. |
| PurestConsole4, PurestConsole4Mono, Spiral3, TapeHack3, Weave | Quantize the period at its original unity ratio. Carry fractional ticks instead of restarting the phase at every host boundary. |
| PurestConsole4, PurestConsole4Mono, Spiral3, TapeHack3, Weave, PurestWarm3 | Sample the removed signal once at each of four fixed physical ages and derive every order from those taps. Use separate mono histories, push zero loss at neutral bias and smooth the direct mode or asymmetry edits. |
| Apicolypse, Calibre, Cider, Crystal, Luxor, Neverland, Precious | Keep the recorded impulse and one-step smear together at 44.1 kHz. Separate the native instantaneous gain and saturation from the delayed coloration. |
| BussColors4 | Restore each model’s three-to-eight-tick supply window, detector and coloration at 44.1 kHz. Apply direct trim and saturation at native bandwidth. |
| Elation | Keep peak history, the two attack banks and the VIBE impulse together on the design clock. Align the direct contribution. |
| Coils | Pin the coupled rejection band and nonlinear return at 44.1 kHz. Keep the immediate small-signal gain at native rate. |
| EveryConsole, LRConvolve2, SweetWide | Crossfade EveryConsole modes and interpolate the continuous gains or widths before evaluating the memoryless transfer. |
| LRConvolve3 | Clock the linked trigger and envelope together with the earlier decay repair. Crossfade the carrier assignment and align the native geometric mean. |
| Wider | Blend the original two tap positions and read each at its physical age from a native history. Keep the even-power width law. |
| BassDrive | Run the coupled BassDrive stages at the documented 44.1 kHz tuning and report conversion delay. |
| Density, Drive | Retain two design periods per bass lane. Implement fractional feedback delays with stable allpass sections fitted to the original phase at DC and two treble frequencies. |
| Density2 | Keep the coupled loop at its unity ratio. Preserve the native linear trim and mix and compensate their delay. |
| MultiBandDistortion | Run the coupled bands at the unity ratio, retain native Stable gain and output trim, and take four milliseconds through a full edit. |
| DrumSlam | Match the phase of two design periods between same-lane updates and one between skew measurements with unity-magnitude delays. Preserve the original coefficients. |
| HardVacuum | Read dry history one 44.1 kHz period back with a phase-matched allpass. Keep recording at zero drive. |
| Loud | Keep the wet loop on its original grid with an aligned native dry path. Use a four-millisecond control ramp. |
| C5RawChannel, C5RawBuss | Keep the recirculating slope and centering together at 44.1 kHz. Subtract the inverted direct component before conversion and reinstate it at host bandwidth. |
| Console5Channel, Console5Buss, Console5DarkCh | Clock the slope and DC servo together at 44.1 kHz. Apply the chased input gain once before splitting off the calibrated correction. Keep the inverted direct component at host bandwidth. |
| PDBuss, PDChannel | Measure drive one fixed interval back, smooth intensity separately and use the elapsed-time console gain chase. |
| ShortBuss | Advance both excitation and damping in elapsed design periods. |
| DustBunny | Keep only the correction on the chosen grid. Preserve the native direct audio and ease threshold changes. |
| Gringer | Retain native processing and match both bilinear bandwidths at the source Q of 0.001. |
| HighImpact | Preserve the wet limiter clock and the native dry branch. Smooth controls across the full-stage boundary. |
| Hypersoft | Use a fixed physical lag and independent histories on both sides of an order fade. |
| PurestAir | Keep those three operations on a shared design clock and convert only the correction. |
| PurestDrive | Match the previous sample age used in PDChannel and smooth the intensity control. |
| Sweeten | Stack one to four adjacent averages on each side of the squarer according to the project rate. Smooth the stepped harmonic amount and bound very large squares before the output filters. |
| Texturize, TexturizeMS | Treat the falling value as zero within one 16-bit step relative to the preceding magnitude. Keep the original random sequence and native stereo and mid-side contributions. |
| Density, Density2 | Express the original transfer as a full and partial stage count. Interpolate that effective count and keep the original shape at rest. |
| Tape, ChromeOxide, TapeBias | Keep Tape’s head excitation, suppression and clip history on the unity grid with the 0.99 ceiling. Clock ChromeOxide’s five-slot tap with the crossover and TapeBias’s nine stages with their 0.975 retention. |
| TapeDust, TapeDustFix | Clock the grain and alternating sign at 44.1 kHz. Leave the original silent history stationary and the audio native. In the corrected edition keep the moving lookback and grain together with a native dry branch. |
| Dubly, Dubly2, Dubly3 | Keep both static emphasis paths and the sine on one grid with host-rate mix controls. Preserve the third edition’s zero-latency dynamic path with native allpass poles and one design interval between high-band weights. |
| IronOxideClassic, IronOxideClassic2, IronOxide5 | Keep the interleaved banks on one antialiased grid. Preserve slow slots, flutter and IronOxide5’s signed return. Apply the movement before the fourth-power speed law and keep the centered dry audio native. |
| ToTape5, ToTape6 | Apply both gains at the same host instant after reconstruction. Keep the existing calibrated transport without extra delay. |
| ToTape7, ToTape7Mono, ToTape8, ToTape8Mono, ToTape9, ToTape9Mono | Smooth Head Bump and preserve separate mono drive and head curves. ToTape7 and 8 align the limiter after conversion and enforce the ceiling again. ToTape9 uses the host grid for the deck and its one-frame lookahead. |
| Discontinuity, Discontapeity | Run each coupled delay and pressure circuit at its unity ratio, retaining one continuous history and limiting the remembered drive. |
| LRFlipTimer, MSFlipTimer | Retain fractional elapsed time at each crossing. Scale elapsed time with the interval during edits and keep a separate 100 ms fade age. |
| Meltdown | Scan each channel twice per host callback. Compute the peak before splitting for automation and apply gain and mix ramps in the second pass. Keep the block size audible and report no extra delay. |
| Golem | Record the two microphones without balance or polarity. Crossfade their live read positions and gains during a two-millisecond mode, balance or offset transition. |
| SampleUndelay, Golem, Flutter, Flutter2, Hombre, GalacticVibe, ADT, PurestEcho, StereoEnsemble, Vibrato, Doublelay, StereoDoubler | Match the phase at DC and extend the fit to 19.5 kHz at lower rates. Limit support near the write position. Above 70 kHz use seven points through 19.2 kHz. Cache adjacent read heads and keep exact integer positions. |
| Channel4, Channel5, Channel6, Channel7, Channel8, Channel9, ChannelX, AtmosphereBuss, AtmosphereChannel, Desk4, Huge | Apply the coupled slew, chase, supply or harmonic decisions at 44.1 kHz. Return a correction to the compensated direct path. Filter the complete signal for the two filtered Channel9 modes. Smooth the drive and trim controls. |
| Dynamics4, Dynamics4Mono | Store pre-curve history on the host timeline and interpolate once before forming successive differences. Smooth Drive and output controls and retain the causal detector. |
| Density, Drive, DrumSlam, HardVacuum | Use phase-matched allpass delays in the alternating and skew stages with stable coefficients near integer delays. Use a separate direct-form reference. |
| Acceleration, Acceleration2, ToVinyl4, Air3, Air4, Smooth, DubPlate | Run the coupled predictor, derivative hold or cutter at 44.1 kHz and keep the independent direct contribution at native bandwidth. Retain the Air ceiling and smooth continuous edits. |
| ConsoleMCChannel, ConsoleMDChannel, ResEQ2, ConsoleMCBuss, ConsoleMDBuss | Process the strips and resonator at a minimum of 96 kHz. Preserve native bandwidth above that rate. Run the coupled MC and MD master limiters at 96 kHz at every rate. Report conversion latency when applicable. |
| PrimeFIR, GrooveWear, CrunchyGrooveWear, Noise | Preserve the PrimeFIR table and its crossfade on the 44.1 kHz grid. Keep the moving and velocity windows at native bandwidth. Add an intermediate 13-tap fit for sessions around 50 kHz, including the dry Noise window. |
| RawGlitters, RawTimbers | Round the middle of three consecutive host samples with one frame of latency. Keep stored samples in signal units so all three use the current scale. |
| DitherMeDiskers, DitherMeTimbers | Use the same one-frame lookahead at every rate. Add the rounded middle to the error and subtract the following input. Halve the error on overload and reserve eight codes at each end. |
| StudioTan | Interpolate both neighbors one 44.1 kHz interval from the center. Round that interval up for latency, retain audio in signal units and weight the feedback by elapsed time. |
| Beam, Dark, Monitoring2, Monitoring3, Mastering, Mastering2, MasteringMono | Preserve 17 intervals including a fractional edge, or 18 including the candidate in Beam. Keep the silence hold at 2048/44100 seconds in the modes that retire their last code. |
| Monitoring, Monitoring3, Mastering, Mastering2, MasteringMono, NotJustAnotherCD, NotJustAnotherDither, Righteous4, StudioTan | Read a completed error at a mean age of one design interval with whole-frame taps. Preserve the actual histogram of emitted digits and clear invalid errors on mode changes. Use the same tap timing for Paul retries, overwriting the current draw on retry. |
| HighGlossDither, Ditherbox, SpatializeDither, VinylDither | Advance the deterministic counter and sign on base ticks. Use whole draw histories with a fractional time remainder for spatial and vinyl feedback, including the outer Ditherbox state. |
| AutoPan, RingModulator, RingModulatorMono, SoftClock, SoftClock2, SoftClock3, TremoSquare | Use one design increment at time zero and rate-scaled advances thereafter. Fade AutoPan phase gains instead of rotating through a whole turn. Ramp TremoSquare wet gain independently of the gate. |
| DeRez, DeRez2 | Check the host interval around each analyzed tick. If that channel was exactly silent, discard only residue below the current smoothed step. Keep adjacent impulses and full resolution unchanged. |
| BiquadPlus | Retarget a two-millisecond coefficient ramp from the current response on every type change. Preserve stable denominator interpolation and transfer the delay state at each update. |
| Stonefire, StoneFireComp | Run the coupled estimators and compressor decisions together. Align the delayed native high band with the low and middle corrections and interpolate the detector gain at that same instant. |
| C5RawBuss, C5RawChannel, Console5Buss, Console5Channel, Console5DarkCh | Solve the coupled feedback on one grid. Keep the inverted through term at native bandwidth, and in Console5 apply the chased gain before both paths. |
| AtmosphereBuss, AtmosphereChannel | Apply the chased input gain once before the native and thirteen-tap paths split. Subtract and restore the same gain-adjusted through term. |
| VariMu | Run the minimum, threshold decision and alternating gain banks together. Interpolate the gain change and apply it to the aligned full-bandwidth input. |
| Pressure5 | Keep envelope, sum and clip feedback together. Delay the dry component to the reported whole-frame lookahead and restore the original 0.9549925859 ceiling after reconstruction. |
| Slew, Sinew, GuitarConditioner | Intersect the input segment with the moving slope bound. Resolve an additional band-limited midpoint below 88.2 kHz, delay by 24 host frames there and emit the native endpoint. This deliberately changes some peaks at the design rate. |
| GrooveWear, CrunchyGrooveWear, Noise | Insert a 13-tap fit between the 17- and 9-tap fits. Interpolate coefficients during setup and keep one native FIR per active stage. |
| Ditherbox, Monitoring, Monitoring2, Monitoring3 | Fit the power of the 44.1 kHz difference at DC, 12.2 and 19.25 kHz when fewer than two host frames are available. Otherwise match complex delay at 18 kHz. Keep the actual first moment for ramps. |
| Monitoring, Monitoring2, Monitoring3 | Fit two stable sections to each reference speaker response. Read all four Peaks intervals and the two headphone delays at their fractional positions. Map the bass feedback poles to elapsed time. |
| Monitoring, Monitoring2, Monitoring3, Ditherbox | Crossfade the listening paths for two milliseconds before rounding. Retrace the mix on reversal, keep a single headphone delay path during headphone changes, and silence disconnected speakers after the fade. |
| Ditherbox | Keep noise draws at host rate. Select the preceding envelope and shaped noise together one 44.1 kHz period back on average. |
| Flipity, MoNoam | Evaluate both routing matrices from one input and reverse their two-millisecond fade in place. Preserve the exact bypass and advance dither only once. |
| VoiceOfTheStarship | Keep the direction and clock, fade between the two walks on the 44.1 kHz timeline and share the random draw and final filter. |
| ADClip7, ADClip8, ADClip9 | Crossfade the two clamped or gain-matched results. Carry the blend, drive and ceiling with the delayed frame and retire an outgoing bank only after the last pending frame. |
| ADClip7, ADClip8, ADClip9 | Use short rational schedules for the original clip interval. Interpolate only between real host samples, limit synthetic peaks and keep each mode on the reported delay. |
| BeziComp, BeziCompMono | Advance the shared or mono detector on signed 44.1 kHz captures. Apply its gain to that signal and the aligned native remainder. Keep the final clipper native. |
| Point | Read the detector histories two 44.1 kHz ticks apart, interpolating adjacent nonnegative envelopes without delaying the program. |
| Point | On the way to center, interpolate the retained expansion gain toward unity. This keeps a one-frame edit from releasing a large ratio all at once. Keep the existing denominator interpolation for attenuation and clear both paths on a sign crossing. |
| XRegion, ZRegion2 | Keep the last equivalent first-band direction at zero. Let the other four stages fade all the way down instead of jumping past the last frame. |
| BiquadPlus | Preserve the complete 44.1 kHz filter response. Keep dry and open upper bands native with separate aligned gain ramps. Report both conversion legs outside the reference rate. |
| GoldenSlew | Keep the 44.1 kHz slope calibration and choose 192 kHz for the ten interacting limits. Preserve sub-threshold native audio and enforce the slope again after reconstruction. |
| Slew4Mod | Match the window response with trigonometric interpolation, exact DC and first moments. Keep inactive stages warm and align the curvature detector with its lookahead. |
| SlewSonic | Leave the clean path and first clipped attack intact. Reserve headroom from the preceding peak on repeated overload, releasing in 0.25 ms at the 96 kHz processing rate. |
| HardVacuum | Evaluate the previous complete cascade at the same skew. Blend it into the original partial transfer over the first quarter of each new stage. Preserve every integer endpoint. |
| DitherFloat | Crossfade the two rounded results over two milliseconds with one shared random draw per channel. Ramp Dither independently. Preserve the held exponent and full demonstration range. |
| ConsoleHPre, ConsoleHChannel, ConsoleHBuss, ConsoleXPre, ConsoleXChannel, ConsoleXBuss, ConsoleX2Pre, ConsoleX2Channel | Track the cutoff through the last outgoing frame. Taper participation inside the first 1/127 of travel with a cubic curve and keep the tape history moving in bypass. |
| AngleEQ, ConsoleX3, ConsoleX3Mono, ChimeyGuitar, ChimeyGuitar2, PointyGuitar, PunchyGuitar | Blend neighboring stage outputs over 1/32 of a pole at each boundary. Keep the original integer endpoint and limit motion to the existing two-millisecond fade. |
| GlitchShifter, TripleSpread | Keep the cursor moving. Approach the current recording continuously within one tick of travel per full window (0.0265 cents). Overlap two cursors during width edits with shared recording, crossing and feedback histories. |
| GlitchShifter, TripleSpread, StereoChorus, Chorus, ChorusEnsemble, Ensemble, ADT, Vibrato, Doublelay, StereoDoubler | Interpolate adjacent second differences with the same fraction as the signal. Read the next neighbor across wrap and preserve the integer endpoint. |
| Monitoring, Monitoring2, Monitoring3 | On a silent input retire each speaker separately once the output and all active section states have decayed below half a code. Keep the full decay above that floor and admit low-level audio. |
| DeCrackle, DeNoise | Select the removed signal only at exactly zero. Every positive setting targets the regular mix. Fade between feeds over 2 ms while the blend and detector continue running. |
| DeCrackle | Interpolate the two detector magnitudes and the trigger lead between integer spans. Keep the same aligned center, release and maximum window. |
| BiquadHiLo, Cabs2 | Taper the high and low sections to their dry response inside the outside 1/127 of travel. Track the corner on both sides of the fade, including the parallel treble path. |
| ChimeyGuitar, ChimeyGuitar2, PointyGuitar, PunchyGuitar, PointyDeluxe, PunchyDeluxe | Join adjacent orders within 1/32 stage. Weight each partial detector update as well as its output. Preserve the original integer orders. |
| Zoom | Join the two complete waveforms over 1/32 stage above each exact order and keep the timed fade for large moves. |
| ZAcidLowpass | Share the crossing and the remaining sum over 1/32 design sample. Preserve the strict comparison, original cubic and exact whole periods. |
| XHighpass, XLowpass, XBandpass, XNotch | Limit urgent projection to isolated transients on a quiet background. Use recent input across callback boundaries and let ordinary material follow the existing control ramp. |
| Dubly3, ToTape8, ToTape8Mono, ToTape9, ToTape9Mono | Separate audio decay from gain tracking. Let zero bandwidth hold the logarithmic gain while releasing the old signal. |
| SoftGate, SoftGateMono | Include the audio leak in the feedback coefficient before changing rates. Let the closed gate release on the design clock too. |
| ToTape7, ToTape7Mono, ToTape8, ToTape8Mono | Let the recorded sub estimate release at both limits and remove the redundant endpoint-only fade. |
| ToTape9 | Give the stereo clipper its own resettable sequence advanced once per frame. Leave the Flutter and dither draws in their original order. |
| MidAmp, BigAmp, LilAmp | Taper only the preamp skew in the first 1/127 of gain. Keep zero drive and all nonzero seven-bit settings unchanged. |
| SingleEndedTriode | Join that transfer to the dry sample before crossover inside the first 1/127 of travel and ramp all four controls. |
| Density3, Edge, Dirt | Continue the high-pass coefficient and its release to zero. Keep the cubic cutoff law through the endpoint without the old minimum. |
| Huge | Soften the slew comparison and weight the shared reset inside one seven-bit control increment. Keep full resets outside the transition. |
| Donut | Split the remaining sample contribution between the neighboring detector integrals at fractional intervals. Retain whole intervals and the first peak. |
| Creature, Hypersoft, SubTight, Overheads | Join orders in the last 1/32 of each stage. Retain separate parity and trim paths for SubTight and include linked gain in the Overheads blend. |
| kGuitarHall2, kCathedral4, kCathedral5, kAlienSpaceship, kBeyond, kStation, kWoodRoom, kCosmos | Ramp early gain on the 44.1 kHz network clock before subdivision, keeping the foreground and wet mix native. |
| DeBez, kWoodRoom, kCathedral5, kAlienSpaceship, kStation | Crossfade complete capture histories when switching divisions or clock type. Preserve continuous phase control within the upper range and measure the fade in actual ticks. |
| StarChild, StarChild2 | Seed only the incoming wear calculation with the current sum when spacing or grain count changes. Let the old voice finish its fade. |
| Ultralight, Ultralight2, Ultralight3 | Keep recording at bypass and interpolate between complete allpass positions over 96 design ticks, using the same delayed value across the write. Ramp the sends and feedback. |
| Ultralight, Ultralight2, Ultralight3 | Continue processing the wall signal through bypass and smooth the gain, damping and high-pass changes. |
| DeRez4, DeRez5 | Preserve the original adaptive decisions. Ramp control changes and complete an interrupted interpolation over its skipped span up to two milliseconds. |
| Aura, Bite, Coils2, Console6Buss, EdIsDim, Floor, HipCrush, Mackity, Pafnuty2, Remap, StereoFX, Trianglizer, UnBox | Load initial values immediately. Ramp selected controls over 2 ms before evaluating the nonlinear curves, without resetting their audio history. |
| BassAmp, Exciter | Smooth before the band drives. On the first reversal, return at no more than the outgoing slew. Keep alternating edits unbiased. |
| DarkNoise, RetroBass, Righteous4, Silken, BezEQ2 | Smooth the affected continuous settings, including the three BezEQ2 band levels. Keep the existing delay alignment and discrete output choices. |
| ConsoleR, ConsoleRMono, ConsoleX3, ConsoleX3Mono | Ramp the exposed trim and mode controls, plus the four X3 frequency controls and both depth requests ahead of their existing pole selectors. Retain the original detector and EQ laws. |
| ConsoleHChannel, ConsoleHBuss, ConsoleHPre, ConsoleXChannel, ConsoleXBuss, ConsoleXPre, ConsoleX2Channel, ConsoleX2Buss, ConsoleX2Pre | Include detector thresholds in the 2 ms strip ramps. Limit the first reversal, including the gain calculated from each stepped input trim. Keep trim choices discrete. |
| Beam, Dark, NotJustAnotherDither, PaulDither, PaulWide, RawGlitters, RawTimbers, SpatializeDither, TPDFDither, TPDFWide, TapeDither, VinylDither | Smooth resolution loss in normalized units. During loss, move between word lengths over 2 ms. Beam, Dark and NotJustAnotherDither crossfade two live error histories. The other nine glide in bits. At zero loss select the exact grid immediately. |
| Baxandall, Baxandall2, Baxandall3 | Follow both alternating banks independently, use original samples to distinguish a quiet tail from a simultaneous zero crossing and retrace short gain excursions. Keep the direct path aligned with the processed bands. |
| Air, Energy, Highpass, Highpass2, Lowpass, Lowpass2, Kalman, MidBump, Preponderant, SideDull, Sidepass, Weight | Apply the 2 ms control ramp before calculating the new filter or blend. Continue running the original histories. |
| Holt, Holt2 | Smooth driven edits and bound the remaining cutoff distance to 1/16 after an isolated impulse or on the quiet tail. Taper this exception out at 1/32768 full scale. |
| SmoothEQ, SmoothEQ2, Stonefire, DubPlate2 | Smooth the selected settings and retrace the initial reversal of sensitive gains. Retain the existing independent shelf clocks. |
| Biquad, Biquad2, BiquadDouble, BiquadTriple, BiquadOneHalf, BiquadStereo, BiquadNonLin, HypersonX, UltrasonX, Channel9 | Fork the small filter state on a menu change, run two complete responses for 2 ms and reverse from their live blend. Match direct and processed paths. Ease excitation of the incoming double and triple cascades over 44 design ticks. |
| Biquad, BiquadDouble, BiquadTriple, BiquadStereo, BiquadOneHalf, BiquadNonLin, Biquad2 | Smooth cutoff and active Q edits before prewarping. Use 8 ms for BiquadOneHalf and BiquadNonLin and 2 ms elsewhere. Keep the fast handoff during silence. |
| ADClip7 | Ease only the bass feed below one MIDI step. Keep the ongoing filter tail in Clips. |
| AQuickVoiceClip, BeziComp, BeziCompMono, BlockParty, ButterComp, ButterComp2, DeEss, Dynamics, DynamicsMono, Dynamics3, Dynamics3Mono, EverySlew, Hypersoft, Logical4, PlatinumSlew, Podcast, PodcastDeluxe, Pop3, Pop3Mono, Slew2, Slew3, Slew4, SoftGate, SoftGateMono, StoneFireComp, Swell | Smooth only the exposed controls before evaluating the original transfer. Retrace the first return on sensitive level and timing paths, preserving the new attack on real transients. |
| BrassRider, Compresaturator, Desk4, PowerSag | Ramp while active. Use the prior two stereo peaks to apply the new setting on an attack after silence, with a smooth transition out of this behavior by about −90 dBFS. |
| PowerSag2 | Read both requested detector windows from the same recent-history sums and crossfade the two transfer results over 2 ms. |
| DeBess | Round the requested mode first and blend the complete outputs over 2 ms. Follow the same blend on the direct path and ramp the continuous settings. |
| Fracture2 | Crossfade complete waves for Drive, retaining the exact endpoint phases. A change to the integer Fracture selection affects both waves immediately. |
| Point | Follow the active controls and approach the exact dry transfer over the last MIDI step around center. At center, release both alternating detectors. |
| Gatelope, Gatelinked | Open immediately on real triggers. If an upward Threshold edit cancels a pending attack, return toward the release that continued underneath. |
| Distance2, Distance3, FromTape, Cans, Verbity2 | Smooth the exposed continuous settings over 2 ms before deriving the coefficients. Retrace short Distance3 excursions and preserve its separate operating-level law. |
| CrunchCoat, CloudCoat | Retrace the initial movement of the normalized control before calculating the capture and feedback coefficients. Do not clamp the evolving feedback at maximum Sustain. |
| Melt | Ramp Range, Depth and Output and retrace the initial timing reversal. Preserve all thirty counter patterns. |
| PhaseNudge | Keep the zero setting’s own one-sample history running while fading to or from a separate nonzero tap. |
| Tremolo | Apply the short edge after the existing chase. Use the duration of 11 ticks at 44.1 kHz and retain the original phase and chase speed. |
| PocketVerbs | Evaluate both routings against the same live slots. Blend sends and returns and commit one write per slot. Retrace short Size changes and release the gate before resetting it. |
| Flutter, Flutter2, ToTape6, TapeDelay | Reverse the selected timing and drive ramps from the current value. Preserve settled timing, the initial phase offset and the tape’s existing length chase. |
| SampleDelay | Scale Coarse Delay to 100 ms at the project rate. Add up to ten host samples before rounding down and blend the two adjacent positions. Report the maximum including the fractional neighbor. |
| SampleDelay, SampleUndelay | Use two successive gain ramps for the fractional tap and the signed blend. Keep the fine range and coarse endpoint. Include fractional-duration interpolation support in SampleUndelay compensation. |
| MV, MV2, Disintegrate | Ease the allpass returns and writes together. For Disintegrate, difference eased cumulative levels to preserve unity and retrace short drive and filter edits. |
| DeRez4, DeRez5 | Fork the capture, phase and filter state at departure. Run the outgoing state only while audible. Retain the paused history if bypass completes and retire it after the existing quiet interval. |
| NonlinearSpace | Ease the comb and diffuser read weights over the transition at the host rate. |
| Apicolypse, Calibre, Elation, Cider, Crystal, Luxor, Neverland, Precious | Retrace the first reversal of each physical preamp gain separately on the input and the aligned output. Keep the original personality and steady drive curves. |
| BussColors4 | Keep common input, level and tap history. Copy the short detector history once, run both three-to-eight-frame windows and ease the model blend at both ends. Retrace physical trim changes. |
| PurestGain, PurestFade | Limit steep rises to 0.1 dB per 44.1 kHz interval in physical time. Keep the original pole, independent fade, exact unity and immediate initial setting. |
| BitGlitter | Fork both capture clocks, held levels and output memory at an interval change. Blend the two live returns while sharing the original input midpoint. Retrace gain changes. |
| ElectroHat | Crossfade running clocks and both filter histories by the complete integer pattern, including preset brightness. Keep live brightness separate and preserve the signed wrapping period. |
| Distortion | Keep the original two-sample averages and Dry/Wet at the host rate. The input adds a stage every 25 kHz. Output stages start at 100 and 150 kHz. Crossfade Mode before those shared output stages and retrace gain edits. |
| OneCornerClip | Ease a wrong-side target toward its own threshold within the last MIDI step. Discharge a nearly frozen zero corner, taper rearming within a 14-bit step and retrace isolated gain reversals. |
| MultiBandDistortion | Retrace both stages independently while retaining the four-millisecond response. Drain the four inactive crossover histories in the comparator. Full gain can still exceed full scale by design. |
| AngleEQ, PointyGuitar, PunchyGuitar, PointyDeluxe, PointyDeluxe2, PunchyDeluxe, Zoom | Retrace gains independently, drive the stage count from audible drive and preserve the requested stage retirement. Use 4 ms for Zoom and PunchyDeluxe, 8 ms with a fourth-root pad trajectory on PointyDeluxe. Keep the stationary pad exact. |
| ChimeyGuitar, ChimeyGuitar2 | Apply each model’s original sine or clamped sine to each selected tap before blending. Retrace Speed and the individual physical gains. |
| CStrip, CStrip2, EQ | Taper engagement by normalized distance to the boundary, including the direct tape-offset path. Keep the last cutoff on the way to bypass. Retrace detector and output edits, permitting fresh attacks over a quiet floor. |
| Cabs | Join adjacent means over the final 1/32 of each step with the original leaky charge. Retrace Size and physical gains. After all 87 cabinet taps have cleared, load the requested window for the next attack. |
| YBandpass, YHighpass, YLowpass, YNotch | Retrace normalized frequency, resonance and wet level before calculating each stable filter. Follow the physical exponent and gain separately. |
| Capacitor, Energy2, ToneSlant | Retrace Capacitor before its own chase and Energy2 after mapping each gain. Ease ToneSlant from rest, retaining linear progress for repeated movements. Leave the other FIR users unchanged. |
| RingModulator, RingModulatorMono | Retrace the isolated reversal on the normalized controls before the carrier update. Preserve the physical frequency and onset. |
| Dattorro, Suzan | Retrace the first reversal. Keep 1 ms per stage in Dattorro and use 625 µs in Suzan to avoid increasing overshoot under alternating Nyquist input. |
| Vibrato | Run two phase trajectories on the same recording during the two-millisecond fade. Share the FM advance, preserve the original phase on reversal and retrace FM and mix controls. |
| GlitchShifter, TripleSpread, PitchNasty | Retrace the physical playback ratios after semitone selection. Keep the stepped notes, fine adjustment and bounded feedback. Reserve long overlaps for window edits. |
| DeRez5 | Retrace the mapped increment and turn offset. Clear their control history on full bypass and retire the clock phase with the inactive channel after 2,048 quiet ticks. |
| ConsoleHChannel, ConsoleHBuss, ConsoleHPre, ConsoleX2Channel, ConsoleX2Buss, ConsoleX2Pre | At the top of the threshold range project toward bypass using the first incoming level as well as preceding silence. Keep the ordinary ramp on live audio. |
| Aura | Load both controls directly after a quiet gap. Taper continuously into the live glide using both preceding frames. |
| Beam, Dark | Apply the requested loss after two frames at or below eight 16-bit codes, joining the ordinary ramp by seventeen codes. Preserve the live opposite channel. |
| BezEQ, BezEQ2, BezEQ3, BezEQ4 | Keep both capture clocks running through a reversible 2 ms fade. Give each its own sum, phase and last three control points. Preserve the initial phase of each design and move the gains separately. |
| DitherFloat | Ease the first and last part of the grid fade twice with the same cubic curve. Keep the two millisecond length, shared random draw and extreme steady levels. |
| Beam, Dark, NotJustAnotherDither | During an edit with loss, run one history per word length and fade their outputs. Retire the unused history after settlement. At zero loss always write the requested code grid immediately. |
| DeRez4, DeRez5 | Ease capture and bass participation within one 7-bit control step of bypass. Run the outgoing clock until its mix is zero. Use the identical weight on the aligned full-band direct path. |
| PointyDeluxe2, PunchyDeluxe2 | Preserve 2048 quiet design ticks. Ease in damping on position and slope for 64 ticks, then release each silent lane and clear the history at tick 3584. |
| Biquad, BiquadDouble, BiquadOneHalf, BiquadStereo, BiquadTriple | Limit the exact quiet transfer to a change of response type. Glide frequency and Q at note-off, with 4 ms per stage in cascades. Bound the early Q advance by the outgoing center gain. |
| Channel4, Channel5, Channel6, Channel7, Channel8, ChannelX | Use two reversible model histories like Channel9. Run the fade for 2 ms on the 44.1 kHz clock and keep the direct path native. Age parked filters on re-entry. |
| Channel8, Channel9, ChannelX | When the last four inputs are too small to trigger a new limit, ease the forced steps back to a first-order bound. Preserve the three-change detector on active transients. |
| C5RawChannel, C5RawBuss | After 2048 design samples below −90 dBFS drain only the excess over the inverted live path by 1/128 per update. Keep quiet signals and the opposite channel independent. |
| Donut | Retrace the initial change on reversal. Glide the tuning through two 4 ms stages while keeping the same held response. |
| ADClip7, ADClip8, Fracture2, Dattorro, Suzan, Donut, Dubly, Dubly2, Dubly3, IronOxide5, IronOxideClassic, IronOxideClassic2, Tape, FromTape, ToTape6, ToTape7, ToTape7Mono, ToTape8, ToTape8Mono, ToTape9, ToTape9Mono | Use the existing high-gain input rule below 1.18 × 10⁻²³. Scale the seed by 1.18 × 10⁻³⁷, preserving its sequence, the live input and the output dither. |
| VerbSixes, VerbSevens, VerbThic, VerbTiny, ClearCoat, CloudCoat, kAlienSpaceship, kBeyond, kCathedral4, kCathedral5, kGuitarHall2, kStation, kCosmos, kCyberCity, kRockstar, kRockstar2, kWoodRoom, Ultralight, Ultralight2, Ultralight3, Infinity, Infinity2 | Reduce only the input seed using the same high-gain rule. Keep signal decay, intentional infinite sustain and the timing of the first reflection intact. |
| SampleUndelay | Snap roundoff at integral 50 ms delays. At a fractional duration use the ceiling plus 12 frames below 70 kHz or three above. Center the read, bypass and declared tail together. Keep 2205 design ticks at zero. |
| BeziComp, BeziCompMono | Capture the signed program at 44.1 kHz. Apply compression there, then apply the aligned gain to the native high-band remainder. At 96 kHz the two windows and clip lookahead total 109 frames. |
| SoftGate, SoftGateMono | Sample signed brightness, threshold and recovery together on the design grid. Align the program with the detector and preserve the opening transient and native low-pass path. |
| Swell | Delay dry and wet program paths through the analysis window and one additional tick. Apply each channel envelope to its own delayed signal. At 96 kHz the total is 56 frames. |
| TapeDustFix | Preserve the guaranteed foreground share of 1 / (1 + 7 × Dust²) on the host. Align it with the residual and the dry blend. Keep the eight-sample history and draw sequence. |
| Hull | Weight the fractional oldest frame and include that fraction in the divisor for all three means. Keep the 96 kHz calibration, maximum ages and native through path. |
| Isolator, Isolator2 | Ease the equivalent high gain inside the outer 1/127 of travel near bypass. Isolator applies it immediately. Isolator2 applies it before the control ramp and the split between native audio and the design clock. |
| ResEQ2, ConsoleMCChannel, ConsoleMDChannel | Join the two coefficients over the last 1/127 of the phase interval. Weight the fractional last tap. On the 96 kHz pair clock the first join spans 47.24 Hz and the eighth spans 5.91 Hz. |
| Silken, PrimeFIR | Blend adjacent sparse windows and centers over the last 1/32 step, with center joins capped at 21.53 Hz. Keep one convolution and the separate PrimeFIR structure selector. |
| Air, Air3, Air4, AngleEQ, Apicolypse, Balanced, BassDrive, Baxandall, Baxandall2, Baxandall3, BezEQ3, BezEQ4, Biquad2, BiquadDouble, BiquadTriple, BlockParty, BussColors4, CStrip, CStrip2, Calibre, Cider, ConsoleHBuss, ConsoleHChannel, ConsoleHPre, ConsoleLAChannel, ConsoleMCChannel, ConsoleMDChannel, ConsoleX2Buss, Crystal, Dirt, Distortion, Drive, DrumSlam, DubCenter, DubPlate2, Dynamics4, Dynamics4Mono, EQ, Elation, EveryTrim, FatEQ, Fracture, HardVacuum, Hypersoft, Logical4, Loud, Luxor, MackEQ, Mackity, NCSeventeen, Neverland, OneCornerClip, Podcast, PodcastDeluxe, Point, Pop, Pop2, Precious, Pressure4, Pressure4Mono, Pressure5, PurestDualPan, PurestFade, PurestGain, PurestSaturation, PurestSquish, Pyewacket, PyewacketMono, Shape, SmoothEQ, SmoothEQ2, Spiral3, Stonefire, SubTight, TapeHack2, Thunder, Weave, X2Buss, YBandpass, YHighpass, YLowpass, YNotBandpass, YNotHighpass, YNotLowpass, YNotNotch, YNotch | Scale only the high-gain input guard by 1.18 × 10⁻³⁷ instead of 1.18 × 10⁻¹⁷. Preserve the admission threshold, the random sequence and output dither. Include the smallest seed in the minimum safe fade. |
| ConsoleR, ConsoleRMono | Keep the causal peak detector but use the reduced input guard before it in both editions. The original prescan behavior remains available only in the upstream comparison. |
| OrbitKick, OrbitKickMono | Use the smaller input guard and exclude it from triggering. Preserve the smallest real input at the admission threshold. Clear a decaying speed once it can no longer be a normal double. |
| XLowpass | Remove only regenerative excess below half a signed 24-bit step and ease it back up to one step. Keep full attack, 2048 design ticks of hold and the 256-tick release. Dry audio is independent. |
| ADT | Use the clamped limit from above at zero headroom when recording a live signal, and zero for silence. Keep the output muted until reopened. |
| ToTape5 | Clock the oscillator even at zero depth. Keep the unmodulated read exact, with the same random draws and latency. |
| StereoDoubler, Doublelay | Use bounded accumulated motion to resolve the seam over one sample per 2300 design ticks. Scale the first tick like later ones. Preserve the original 32-tick transition. |
| TapeDelay | Retire stored feedback below the input guard threshold before a later gain increase. Keep regeneration available for a new signal. |
| EQ, CStrip, CStrip2 | Apply the same quiet hold and release to the tone bands and treble phase memories as to the bypassed cut filters. Include the reference sample only in CStrip2. |
| ADClip7, ADClip9 | Distribute the DC residual equally over the sixteen coefficients during design. This minimizes the squared perturbation and reduces the spread to 0.170 dB without changing gain at the reference or adding latency. |
| Srsly, Srsly2, Srsly3 | Match the remaining slope at 16,537.5 Hz with a damped correction to the rejected signal. Preserve the centers, retain the Srsly3 nonlinear gain limit at its reference and transfer both filter states at a rate change. The measured spread falls to 0.100 dB. |
| BassAmp, BassKit, DubCenter, DubSub, FathomFive | Use the original samples between design instants to distinguish silence and the polarity of the first excitation from ringing. Keep isolated zero crossings, a single intervening impulse and the original FathomFive signal path. Check the phase of a full 17 periods at 85 Hz. |
| HipCrush, ConsoleHChannel, ConsoleHPre | Taper the trigger and quantized contribution between half and one spacing above unity in double precision. Preserve the hold, release and prominent noise on live input. |
| DeRez, DeRez2 | Taper the quantizer excitation between half and one spacing above unity in double precision. Use the same floor when checking for an empty design interval. Keep between-tick transients and deliberate away-from-zero quantization. |
| Edge | Use a 28-period window on each converter leg, a fitted stopband and cubic interpolation between phases. The image fell from −30.63 to −61.83 dB. Allow 61 frames at 48 kHz and 121 at 96 kHz. The 44.1 kHz design still runs directly. |
| Creature | Compare the 270, 0 and 30 Hz image bins with a direct signed cascade at 48, 53.97 and 54 kHz. Match input precision because even rounding noise can drive the last stages. |
| BassAmp, BassKit, DubCenter, DubSub, FathomFive | Partition the input at the right endpoints of consecutive design brackets, counting the first crossing exactly once in both implementations. The pulse now matches within 0.003 dB across six rates. |
| Pockey2 | Count the hold in host samples using the original cubic control and rate ratio. Copy the active countdown and held samples at a ratio change, then blend the two capture paths over 2 ms. A brief reversal returns to the running clock. |

The [comparison results](../VALIDATION.md#c-audio-comparison) include both profiles. The separate Rust stress tests cover extreme levels and very quiet tails outside these reference signals.

All profiles use zeroed history buffers and fixed noise seeds. The host supplies the active sample rate before construction and uses independent instances for mono channels. The [reference host](reference.hpp) starts the Mac Park–Miller sequence at 1 before construction and again before processing. MatrixVerb and Reverb draw initial modulation phases during construction. TapeDust draws during rendering. The left and right xorshift seeds are 123456789 and 987654321. Mono kernels use the left seed.

The [generator](src/reference.rs) gives Mastering and MasteringMono the same 64-bit `long double` temporaries and filter state as on Apple Silicon. Otherwise the extra precision of x86 intermediates can change which side of a quantizer threshold a sample lands on. This applies to both profiles. The original checkout, the Rust processors and the `1e-7` comparison threshold stay unchanged.

Both profiles keep three safeguards in the reference. Both hosts provide space for 44,100 predelay frames so kPlateA through kPlateD can run on their original clock in the unmodified comparison. The original 24,010-frame capacity can be exceeded at intermediate sample rates. PunchyGuitar needs 16 history columns for its maximum drive and indexes past the original 12 even at the default. Ditherbox, NotJustAnotherCD, Righteous4 and StudioTan can convert a negative value outside the signed 32-bit range before classifying a leading digit. The reference clamps those conversions to match Rust. These safeguards avoid relying on undefined C++ behavior. The checkout on disk stays unchanged.
