# Local verification

This record describes what the tests measured, which changes affected
the sound, and where the results apply. To repeat a comparison, start
with [one packaged effect](validation/README.md#verify-a-package)
to check a host adapter. Use the [Rust comparison](validation/README.md#comparing-rust-revisions)
to check a refactor or the [C++ comparison](validation/README.md#compare-with-c)
to measure a port. The [provenance ledger](validation/PROVENANCE.md)
explains the deliberate differences from Airwindows.

This file records how to test the catalog packages and what changed in
specific builds. Jump to [LV2](#lv2-on-linux), [VCV Rack 2](#vcv-rack-2),
[AUv3](#auv3-on-macos), or [32-bit hosts](#32-bit-hosts). The
[console editors](#0100), [direct processors](#080), [fork variants](#fork-variants),
and [original AU settings](#original-au-settings) have separate checks.
Historical counts and measurements describe the revisions tested.
For current build commands, see [Contributing](CONTRIBUTING.md#build-a-format).

## BezEQ2 native crossover timing

The default delay is seven host frames at 44.1 kHz and varies with the two crossover settings. Removed the 4,094 design-frame pad and rate conversion; no constant extra delay remains. The Rust kernel checks the actual impulse arrival and zero reported latency at four rates, including both minimum and maximum crossover values. Native VST3 tests exercise both sample precisions, the first input frame and Mid gain transitions. The corrected C++ comparison at six rates matched exactly in double precision and within 5.45e−8 in float (26,778 stereo frames each). Eight unmodified upstream character cases at six rates matched within 1.33e−8 double and 5.45e−8 float (81,920 stereo frames each); the ordinary-setting cases start at zero to isolate the deliberately corrected first-frame loss when the original upper predelay is zero. Earlier design-rate and latency figures describe the preceding implementation.

## Silken native FIR timing

At zero Amount the actual default dry-tap delays at 44.1, 48, 96 and 192 kHz are 20, 21, 38 and 74 frames, rather than 168, 183, 366 and 731. Frequency and Window change the delay; no fixed pad or reported constant latency remains. A kernel regression measures the impulse arrival at each rate; a shared DSP regression checks that a live retune crossfades both dry positions while retaining the wet response. The corrected C++ comparison at six rates matched within 5.56e−16 double and 5.45e−8 float (26,778 stereo frames each). Twelve original C++ character cases at six rates, including zero amount and nonzero wet settings, matched within 2.55e−9 double and 5.32e−8 float (49,152 stereo frames each).

## Native biquad timing

Biquad2, BiquadPlus, BiquadHiLo and BiquadStack now process directly at the project rate. A native VST3 impulse at every standard rate in both precisions has immediate output and zero reported delay. BiquadPlus matches its analytic bilinear response at each rate, including the native high band, and its reversible type edits settle correctly. BiquadHiLo retains its endpoint fade and short-tail recovery. The corrected C++ comparison (24 cases, 107,112 stereo frames per precision across all four effects) matched within 1.54e−13 double and 5.96e−8 float. Earlier fixed-grid response and latency checks describe the superseded implementation.

## Native Baxandall timing

Baxandall, Baxandall2 and Baxandall3 now run at the project rate and retain separate gain trajectories for the two alternating filter banks. At all six standard rates both precisions produce immediate impulse output and zero reported latency. The one-frame shelf edits, shared zero crossings and queued boost-tail regressions passed. Corrected C++ comparisons use native float processing with its original dither and native double processing; 18 cases per precision, 80,334 stereo frames each, matched within 1.21e−13 double and 5.44e−8 float.

## Variant migration

Compared the [manual exporter](manual/src/bin/export_catalog.rs) output with
[v693](https://github.com/robhanlon22/rsAirwindows/tree/d4ae1b4c5171d479419a2055ab4f54b5983ccbc4).
The 565 upstream entries matched in order, including identities, article text,
all 2,198 controls, and the reported delays at six rates. The three trailing
entries moved to [rsAirwindowsPlus](https://github.com/robhanlon22/rsAirwindowsPlus).
See [upgrading existing sessions](PORTING.md#fork-variants).

## Comparing documented behavior

The [character regressions](validation/README.md#compare-intentional-behavior-with-unmodified-upstream)
compare Linux x86-64 VST3 builds with the unmodified Airwindows sources at
[`2b01569`](https://github.com/airwindows/airwindows/tree/2b01569fde968f0ff7cd6c8caa0cbb5bea7eff89).
The C++ test host supplies deterministic random seeds and emulates the
Audio Unit API for BiquadStereo, Gatelinked and ToTape9Mono. All three
use float sample boundaries. Native macOS hosting is a separate check.

The baseline used the same signals and controls against Rust revision
[`de71485`](https://github.com/robhanlon22/rsAirwindows/commit/de714850e3161960cc59b0e36ce574217e330a28).
The two runs use the same tolerance of `1e-7` on every sample of each
channel, including startup. Every one of the 89 processors differed in
at least one case before restoration. Channel5’s double path already
matched. Its rounding history affects the float bus.

The reference files, including callback lengths, settings, inputs and
C++ outputs, were byte-identical across the two runs. A case counts
as different if any sample exceeds the tolerance.

| Reference | Processors | Stereo frames | Cases different before | Cases different after | Largest error after |
| --- | ---: | ---: | ---: | ---: | ---: |
| VST double and AU | 89 | 777,674 | 180 of 185 | 0 of 185 | 5.4469e−8 |
| VST float | 86 | 693,122 | 173 of 177 | 0 of 177 | 5.4469e−8 |

These are selected **left-channel samples** from the double comparison.
Frame numbers start at zero. There is no time alignment or gain matching.

| Test signal | Frame | Before | Original |
| --- | ---: | ---: | ---: |
| [BitShiftGain](validation/src/character/switches.rs) at 48 kHz, one frame at maximum gain with input 1/131,072 | 17 | 0.00000763 | 0.5 |
| [Gatelope](validation/src/character/dynamics.rs) at 44.1 kHz, 0.25 after a second at 0.001 | 44,100 | 0.011338 | 0.25 |
| [Podcast](validation/src/character/dynamics.rs) at 44.1 kHz, 0.125 after a burst and a one-second pause | 48,510 | 0.116561 | 0.090215 |
| [DeNoise](validation/src/character/dynamics.rs) at 44.1 kHz, 997 Hz with Wet at 0.1% | 0 | 0.005289 | 0.119417 |
| [Spiral2](validation/src/character/clocks.rs) at 88.2 kHz, 0.5 following one quiet sample | 2 | −0.094600 | 0.5 |
| [Meltdown](validation/src/character/rooms.rs) at 48 kHz, 0.25 at the head of a 64-frame buffer | 0 | 0 | 0.988281 |

The host also checked [filter changes](validation/host/tests/native/filter_motion.rs)
and [quiet tails](validation/host/tests/native/retuning.rs) through 192 kHz.
At 48 kHz the right output of the smallest Infinity2 room changed by
0.02527 in a single sample before the first 32-frame Size edit. The
[room sweep](validation/host/tests/native/sweep_steps.rs) checks the slope
change over the whole render and bounds steps from the second sweep
onward to 0.015 in both generations.

The [decision record](validation/PROVENANCE.md#restoring-documented-behavior)
separates the behaviors tested here from retained corrections. For
example, [Echojam](validation/host/tests/native/rates.rs) keeps the
rate-dependent Speed curve but avoids an early update at divisors 9
and 11. [Meltdown](lv2/src/plugin/tests.rs) must find a peak in frame
8,193 before writing the first LV2 sample. That check compares crossed
in-place buffers to an unsplit render and counts allocations.

The [native CLAP and VST3 check](validation/host/src/lib.rs) sends
small Dry/Wet edits ahead of different peaks on the left and right.
Treating each edit as a separate block gave 1.0 for the first left
sample in both formats. With one scan over the full callback, the
first sample is 0.21875 to within 2e−7 in both precisions.

The separate [corrected references](validation/README.md#compare-with-c)
matched all 565 double or AU processors and all 538 float processors.
All 6,618 cases stayed within 1e−7, with a maximum error of 6.7297e−8.

The [format test](validation/host/tests/formats.rs)
compared the float outputs of both formats bit for bit across all 568
processors at six rates. The headless LV2 host checked 568 processors
and 13 UI descriptors. These checks cover the adapters separately from
the comparisons with the original C++.

## LV2 on Linux

Install the Lilv command-line tools (`lilv-utils` on Debian and Ubuntu).
Verification needs an X11 display for the console editors. Run from the
repository root, before copying the bundle to a host scan path.

```sh
cargo xtask package lv2
cargo xtask verify lv2
```

On a headless machine with Xvfb and xauth, run the second command as
`xvfb-run -a -s "-noreset -screen 0 1600x1000x24" cargo xtask verify lv2`.
For a [32-bit x86 host](CONTRIBUTING.md#32-bit-hosts), add
`--i686` to both commands.

The verifier limits Lilv's search to the local bundle. It checks all 565
URIs with `lv2ls` and inspects rsConsoleX2Pre with `lv2info`. A separate
[test host](lv2/examples/host/check.rs) built for the plug-in architecture
loads the library. It compares in-place stereo output with each Rust
kernel at defaults and after control changes, checks latency on a zero-frame
call and tests delayed bypass. Six processors also run 16,387-frame blocks
at 44,100, 47,999.5, 88,200, 96,000 and 192,000 Hz to cross the adapter's
8,192-frame scratch boundary.

The [X11 checks](lv2/examples/host/window.rs) exercise all 13 editors
through two attach, resize and detach cycles and verify a host change
while the engine is stopped. CI also sets `RSAIRWINDOWS_XVFB_DRAG=1` on
a private virtual display to check knob gestures. This option moves the
pointer and changes focus. Leave it off on a shared desktop.

## VCV Rack 2

Use [the Rack build instructions](rack/README.md#build) on
Apple silicon or x86-64 Linux. Run `cargo xtask verify rack` from the same
checkout and output directory as `cargo xtask package rack`. The verifier
compares the archive with the staging tree, then the [SDK host](validation/rack.cpp)
loads the staged library through its exported `init` function. It checks all
565 model slugs, control defaults, CV labels, stereo renders and bypass.
BitShiftGain exercises patch settings, per-voice inverted modulation, trims,
16 voices, five rates including 47952.05 Hz and block sizes from 4 to 64.

Set `RACK_DISPLAY_FONT` to a TrueType font file before verification to add
the [offscreen panel check](validation/rack_display.cpp). Linux needs a
working X11 display, for example `xvfb-run -a cargo xtask verify rack`.
It constructs every browser preview, checks that controls and ports fit
without overlap, then renders four panels through NanoVG and checks the
pixels at the jacks. The PNGs go to `rack/build/`.

The [Rust tests](rack/src/tests.rs) compare samples with the corresponding
kernel and check that processing allocates nothing. To exercise the bank
exchange, CV and MixMaster routing without the SDK, run
`cargo test --locked -p airwindows-rack -p airwindows-rack-core`.

## AUv3 on macOS

On macOS 14 or later, build and check the complete catalog before moving
the app. The GUI checks need a logged-in desktop.

```sh
cargo xtask package auv3
cargo xtask verify auv3
```

The [test host](auv3/examples/host/check.rs) checks the staged app and
extension signatures, identifiers, build numbers and all 565 component
records. It creates each Audio Unit in process from the same factory,
round-trips its state and compares the public render block with the Rust
kernel at 48 kHz stereo. Mono processors also run at 44.1 kHz mono.
The checks cover setup latency, bypass and a ramp across blocks.
During a ramp the parameter tree reports the scheduled destination.
The saved state follows the last rendered value. A reset cancels the
remaining interpolation and keeps the destination. Menu controls accept
steps and ignore ramps with nonzero duration. The test checks the audio and
state immediately, then allows AudioToolbox to refresh its cached readout.
The host opens, resizes and reopens all 13 console editors plus one
generic parameter view and one effect without controls.

Stage the [eight pairs of presets](docs/manual/README.md#update-a-preset)
from the workspace root. Each factory must restore its AUv3 file and
reject its AUv2 counterpart.

```sh
cargo run --locked -p airwindows-manual --bin au_starts -- target/presets
cargo run --locked -p airwindows-auv3 --example auv3_host -- --presets target/presets
```

The [registration check](auv3/examples/host/registry.rs) runs separately
on a disposable Mac runner. It asks AudioToolbox to find every registered
component and instantiate representative effects out of process. Local
verification leaves the system registry untouched.

## 32-bit hosts

Set up the [i686 target and native tools](CONTRIBUTING.md#32-bit-hosts).
The build tool checks the binary architecture. The verification command runs
a 32-bit test executable and compares both audio precisions with the Rust
kernel. The separate [packaged host](validation/host/tests/packaged.rs)
opens ConsoleX2Pre twice in a native parent, renders audio, tests the VST3
meter connection, checks resizing and releases the child and any timers.

```sh
cargo xtask package all --i686 Mackity PurestGain ToTape9Mono ConsoleX2Pre
cargo xtask verify all --i686 Mackity PurestGain ToTape9Mono ConsoleX2Pre
export RSAIRWINDOWS_BUNDLES="$PWD/dist/i686"
RSAIRWINDOWS_XVFB_DRAG=1 xvfb-run -a -s "-noreset -screen 0 1600x1000x24" \
  cargo test --locked -p airwindows-host \
  --features editor-checks --test packaged --target i686-unknown-linux-gnu \
  -- --ignored --test-threads=1
```

On Windows, set `RSAIRWINDOWS_BUNDLES` to the absolute path of `dist/i686`,
run the last Cargo command directly and substitute `i686-pc-windows-msvc`.
Windows checks the visible HWND and its client bounds. X11 also checks
painted pixels. Set `RSAIRWINDOWS_XVFB_DRAG=1` only on a private virtual
display. This opts in to XTest pointer and focus changes. The test holds
the High knob for 900 ms before moving it, then checks the host edit.
On reopen, moving focus away must end the drag before release.
The i686 Linux run under QEMU with Xvfb and software OpenGL
passed all eight kernel comparisons and both editor checks. Both first drags
and focus-loss completion passed at both Linux widths. The same held drag
failed to produce an edit in each 32-bit format before the X11 focus fix.

## 0.10.0

The [layout tests](editor/src/layout/plan.rs) check the first width of
each arrangement against the original editors at zero tilt. The
[interaction tests](editor/src/tests.rs) check the control under the
pointer after reflow, including embedded desks at fractional display
scale. On X3, reducing either dimension from 170 to 169 hides the
controls and ends an open gesture exactly once. Check that the meter
keeps writing columns as you restore the controls.

The Apple hosts exercise a wide desk, an X3 meter strip and a portrait
desk. On Windows and Linux the CLAP and VST3 checks move a portrait
view to 125% twice and back to 100%. The second call must preserve the
first size. See [AUv3](#auv3-on-macos) and [LV2](#lv2-on-linux) for the
catalog hosts.

The [console tests](editor/src/tests/audio.rs) compare the observed and unobserved kernels for all 13 consoles at 44,100 and 192,000 Hz in single precision and at 50,003 and 96,000 Hz in double precision. Samples matched bit for bit with no audio-thread allocations during processing, including one-frame blocks, control edits and reset. A second reader on another instance received no updates. See [display calibration](validation/PROVENANCE.md#console-displays-in-0100).

```sh
cargo test --locked --all-features -p airwindows-dsp -p airwindows-editor -p airwindows-panel
cargo test --locked --all-features -p airwindows-clap -p airwindows-vst3 -p airwindows-au
```

For the [AppKit host](validation/host/examples/console-views.rs), run the following on a Mac with Metal. The render test produces preview images under `target/console-previews`. The host exercise loads each trusted local bundle, changes its fader, resizes the child and reopens the editor. On Apple silicon all 39 CLAP, VST3 and AUv2 bundles passed, and their audio matched their respective Rust kernels.

```sh
cargo run --locked -p airwindows-gpui --example embedded
cargo test --locked -p airwindows-editor --lib render_ -- --ignored --test-threads=1
consoles=(ConsoleHChannel ConsoleHPre ConsoleHBuss ConsoleXChannel ConsoleXPre ConsoleXBuss ConsoleX2Channel ConsoleX2Pre ConsoleX2Buss ConsoleX3 ConsoleX3Mono ConsoleR ConsoleRMono)
cargo run --locked -p airwindows-auv3 --example auv3_host -- --gui "${consoles[@]}"
cargo xtask package all "${consoles[@]}" --out target/console-native
cargo xtask verify all "${consoles[@]}" --out target/console-native
RSAIRWINDOWS_BUNDLES="$PWD/target/console-native" cargo run --locked -p airwindows-host --features editor-checks --example console-views
```

On Linux, `xvfb-run -a -s "-noreset -screen 0 1280x800x24" cargo test --locked -p airwindows-gpui --test x11 -- --ignored` checks the displayed pixel value before and after resizing and hiding, timer suspension, resume and teardown. A separate X11 CLAP host exercised ConsoleX3 fader gestures on the host thread and verified two open/close cycles on Debian ARM64 with Mesa llvmpipe. Windows was cross-checked at compile time.

## 0.9.0

Run `cargo test --locked -p airwindows-processors --test latency` for the [graph latency checks](processors/tests/latency.rs). Both queries made zero allocations and matched preparation or rendering across all 568 entries at 8,000, 32,000.125, 44,100, 44,107, 48,000, 96,000 and 192,000 Hz. The checks include unsupported modes and rates, independent controls, every setup menu choice and reset.

On Apple silicon with Rust 1.101.0, direct stereo output and reported latency matched the [0.8.0 baseline](https://github.com/robhanlon22/rsAirwindows/tree/0f630684f8ad004561e8149528548f994462319c) bit for bit in 5,472 supported combinations of processor, mode and rate. The comparison used plug-in, clean and seeded (77) modes at 8,000, 44,107, 48,000, 96,000 and 192,000 Hz. Each run started at defaults and changed shared controls across blocks of 1, 31, 128, 77, 255 and 64 frames.

## 0.8.0

Run `cargo test --locked -p airwindows-processors` for the following direct-consumer checks.

- [Catalog](processors/tests/catalog.rs) compares the plug-in path with each descriptor at 48 kHz through a one-frame call, a block and reset.
- [Graph processing](processors/tests/graph.rs) checks clock limits, reported delay, exact dry settings, independent controls, split blocks, reset and allocation counts. The [converter tests](dsp/src/resample/frame.rs) measure the actual impulse peak, DC gain, analysis ticks and control timing. See [calibration](validation/PROVENANCE.md#direct-processing-in-080).
- [Noise](processors/tests/noise.rs) exercises all 80 seedable paths, the 28 processors that can generate from silence, and a delayed 10⁻⁵⁰ sample. [Tape and drive](processors/tests/clean.rs) checks the linked flutter sequence and fractional history at 12 rates.

On Apple silicon the 568 original descriptor paths matched their pre-adapter renders bit for bit in both precisions at 44.1, 47.952048, 48, 88.2, 96 and 192 kHz. The test used six block lengths including a single frame, silence, signal and control edits. The packaged ToTape6 and PurestDrive VST3s also matched the [0.7.0 baseline](https://github.com/robhanlon22/rsAirwindows/tree/14a794aa980fa04ce72dbc86c568cb609b559763) across the six validation rates, both precisions, 64 blocks and reset replay. AU, CLAP and VST3 matched their Rust kernels for a 17-processor selection.

## 0.7.0

[PR #128](https://github.com/robhanlon22/rsAirwindows/pull/128) restores six aspects of the sound across 14 processors. Compare the [0.6.0 baseline](https://github.com/robhanlon22/rsAirwindows/tree/eea0386daeb02450ec26e6d3f9edda9677149341) and [0.7.0 DSP](https://github.com/robhanlon22/rsAirwindows/tree/e95658c5f72d30b3376dd26d1254e1c424d8653e) against [unmodified Airwindows](https://github.com/airwindows/airwindows/tree/2b01569fde968f0ff7cd6c8caa0cbb5bea7eff89). The [ledger](validation/PROVENANCE.md#sound-restoration-in-070) links the original decisions, test inputs and changes. Values below are normalized unless a unit is shown. Level differences are Rust minus original in dB. Peak errors are absolute sample differences.

### Remaining catalog

After the 63 effects in [0.6.0](#060), 505 of the 568 effects in that build remained. ClipOnly3Mod, Slew4Mod and Madoggy have no corresponding standalone original. Use the [same five tones and three held settings](#held-controls) with 256-frame calls. Run each at its [registered rate](validation/design-rates.csv), using 44.1 kHz for independent designs. This gave 427 effects at 44.1, nine at 48 and 66 at 96 kHz. Compare the last 100 ms of 200 ms without time alignment. The original host uses VST double where available and AU for the remaining 26. Compare VST float separately. Check all three settings per processor against a peak error of 1e−7.

| Original path | Cases | 0.6.0 within tolerance | 0.7.0 within tolerance |
| --- | ---: | ---: | ---: |
| VST double or AU | 1,506 | 370 / 502 | 372 / 502 |
| VST float | 1,428 | 351 / 476 | 352 / 476 |

The 0.6.0 pass used fresh packaged VST3 renders. Replay the 31 distinct priority, secondary and initialization cases on 0.7.0 and carry forward the remaining 471 unchanged implementations. CrickBass passed both comparisons and ToTape9Mono passed the AU comparison after restoration. The other effects retained their previous pass or fail status. The 130 double/AU differences include deliberate changes, startup, sample format and reported delay. For example, OrbitKickMono's 5.86e−7 difference vanishes with Float32 input and output as in the AU. GoldenSlew's 0.466 default discrepancy vanishes after aligning its 47-frame latency.

The number of processors exceeding 0.1 / 0.5 / 1 dB in any double/AU setting went from 58 / 28 / 20 to 56 / 26 / 18. These counts include silent outputs measured with a −300 dB floor. DubSub's original VST double squares its output controls while float and AU use signed gains. Lowpass2's original double leaks a −124 dB signal at the default zero cutoff. A ratio to silence can dominate this ranking.

### Room tone, early reflections and decay

At maximum regeneration and wet level, keep the other constructor settings and measure the final second of 12 seconds of silence. Use stereo RMS. For a random, recirculating sound the level and timing are more useful than a same-sample null.

| Room | Design rate | Original, dBFS | 0.6.0, dBFS | 0.7.0, dBFS |
| --- | ---: | ---: | ---: | ---: |
| kCyberCity | 44.1 kHz | −74.53 | below −300 | −74.68 |
| kRockstar | 48 kHz | −74.64 | below −300 | −74.57 |
| kRockstar2 | 48 kHz | −60.73 | below −300 | −60.77 |

At all controls maximum, the last 30 seconds of a minute of silence differed from the originals by −0.36, +0.20 and +0.01 dB respectively. The [rate test](validation/host/tests/native/delay_rates.rs) measures seconds one to two in both precisions and requires less than 0.05 dB spread across four rates. The [quiet-source test](validation/src/checks/recovery.rs) uses opposite input polarities to separate room excitation from the played signal.

For the transient comparison use a 550 ms stereo loop with a decaying kick every 125 ms, a short noise burst every 62.5 ms and 997/311 Hz tones. Append 550 ms of silence to the room tests. The 0.7.0 wet levels were −0.88, −3.81 and −1.08 dB from the three originals. To isolate the cause, change only the [right-channel ZA cursor](validation/src/corrections.rs) in a second copy of the C++ source. This reduced peak error to 5.56e−8 and 6.21e−8 for the first two. In kRockstar2 it left a 0.0054 dB difference. Selecting the requested early delay positions immediately as well reduced that peak error to 5.11e−8. Keep U081 and U219. Restoring the original cursor would skip a delay line and change the stereo tail.

At 48 kHz, play the mean of six sines at 110, 164.81, 220, 277, 330 and 523.25 Hz with gain 0.35 and a 20 ms attack for one second. Append seven seconds of silence. Measure stereo RMS over the full tail using 960-frame calls.

| Effect and controls in parameter order | Original, dBFS | 0.6.0, dBFS | 0.7.0, dBFS |
| --- | ---: | ---: | ---: |
| [Ultralight](https://www.airwindows.com/ultralight/) · 0, 0, 1, 1, 0, 1, 0 | −1.32 | −9.59 | −6.62 |
| [Ultralight2](https://www.airwindows.com/ultralight2/) · 0.11, 0, 0, 0, 1, 0 | −20.90 | −20.93 | −20.90 |
| [Ultralight3](https://github.com/airwindows/airwindows/blob/2b01569fde968f0ff7cd6c8caa0cbb5bea7eff89/plugins/LinuxVST/src/Ultralight3/Ultralight3Proc.cpp) · 0.11, 0, 0, 0, 1, 0, 0, 0.125 | −19.09 | −20.71 | −19.10 |

Ultralight at maximum decay remains deliberately quieter. A constant 0.125 for three seconds followed by one second of silence peaked at 22.60 upstream and 1.65 in both Rust builds. A 0.125 impulse on tick two reached 112,906 upstream over 21 seconds. Both Rust builds stayed below 0.058. The [feedback test](dsp/src/reverb/ultralight.rs) exercises isolated and simultaneous returns separately. The [monitor test](validation/host/tests/native/delay_history.rs) checks the hidden tail on reopening.

### Speaker movement

At 96 kHz, set the first two controls to 0.5 and the remaining controls to 1. Feed the left input a 96,000 / 215 Hz sine at 0.125 peak with the right silent. Over the last 430 ms of 860 ms, measure the stronger of the 297.67 and 1,190.70 Hz sidebands relative to the carrier. Each window contains 192 tone periods and 320 speaker cycles. The [native check](validation/host/tests/recovery/amps.rs) measures both sidebands at several host rates.

| Effect | Original, dBc | 0.6.0, dBc | 0.7.0, dBc |
| --- | ---: | ---: | ---: |
| BigAmp | −48.14 | −99.37 | −48.14 |
| MidAmp | −47.67 | −102.98 | −47.67 |
| FireAmp | −39.19 | −87.57 | −39.19 |
| LeadAmp | −48.04 | −96.70 | −48.04 |
| CrickBass | −41.43 | below −300 | −41.43 |

A sustained 110, 164.814, 220, 277.183 and 329.628 Hz chord and the transient loop each matched the original sample for sample in double precision at these settings. After matching RMS, the old chord residuals were between −45.4 and −37.0 dB relative to the originals. At partial wet settings the four guitar amps still use a host-rate direct signal and the calibrated cabinet alignment.

### Attacks and tape

- **Point** at 44.1 kHz, trim 0 dB and Reaction Speed 50%. After reset a 0.05 input at Point 0.90 and 0.95 produced 0.2336 and 0.4612, as in C++. In 0.6.0 it produced 0.1572 and 0.1783. At maximum Point and minimum speed a 0.25 input produced 249.997 upstream and 0.9995 in 0.7.0. On the transient loop at 0.95 the RMS difference went from −0.70 to −0.05 dB and the level-matched residual from −13.3 to −32.8 dB. The initial five-tone comparison showed only 0.00055 dB difference. See the [attack tests](validation/host/tests/native/overload.rs).
- **TapeFat** at 44.1 kHz, Depth 3. Measure the second half of a one-second, 0.2 peak, 60 Hz sine with opposite polarity on the right. The Fat endpoint moved from −2.499 to +0.00001 dB relative to C++. Lean moved from −28.305 to −0.00013 dB. The level-matched Lean residual on the transient loop improved from −0.44 to −27.70 dB. Over the three held settings the largest level difference is 0.0197 dB. The largest sample difference is still 0.0845 where the old wrap loses a tap. Keep [all delayed taps](dsp/src/tape/fatness.rs) and omit the original one-code DC offset.
- **ToTape9Mono** at 44.1 kHz. At all controls 0.32 and 0.68 the differences were +7.57 and −3.73 dB. The largest error over all three settings is now 8.90e−8. With Input at 0.75 and Flutter and Head Bump off, the transient residual improved from −20.5 to −149.8 dB after level matching. The [997 Hz gain test](validation/host/tests/native/precision.rs) compares mono and stereo separately at four drive levels. The original mono AU has no second VST precision to compare.

### Differences retained

To check the eleven other large differences, repeat the five tones six times, then measure the last 200 ms of 1.2 seconds. Repeat with a one-frame first call, a copy of the left signal on both channels, swapped channels and 20 dB less input. Exercise moving controls with a 4 Hz sine centered at 0.5 with amplitude 0.34, updated every 256 frames. The early column uses the original 100–200 ms window and double precision.

| Effect | Controls | Early, dB | What changes the comparison and what stays |
| --- | --- | ---: | --- |
| ZHighpass | 0.32 | −16.10 | Double applies the input trim twice. Float matches. Keep one application (U106). |
| BassAmp | 0.32 | −10.91 | After warmup the difference was +2.53 dB in double and −0.041 dB in float. Keep the repaired left phase, unity resonator weights and stable cubic feedback (U030, U031, U118). |
| [Galactic2](https://www.airwindows.com/galactic2/) | defaults | −9.69 | The original input trim starts at 1 and reaches 0.0625 over one callback. At full sustain this difference can continue into the tail. Start at the requested value and keep the feedback and Darken guards (U131, U220). |
| Pop3, StoneFireComp, ConsoleXPre, ConsoleXChannel | 0.68 | +9.53, +3.82, +5.95, +5.79 | The last stereo window still differed by +9.82, +4.04, +8.18 and +8.00 dB. With the left signal on both channels the samples agreed within 2.2e−14. Stepping past the smaller gain can trigger a second attack in the opposite channel. Keep the stereo link bounded (U166). |
| VerbTiny | defaults | +6.02 | Double halves wet gain. At 0.68 the final difference was +1.38 dB in double and +0.47 dB in float. Retain the common gain and carry unused fractional time into the next interval (U104, U212). |
| X2Buss | defaults | +3.89 | The original decoder differs only in double. Keep the float curve at both precisions (U105). |
| ResEQ | 0.68 | −3.17 | The difference disappeared after warmup. The original refreshes two of 59 taps per callback, taking about 170 ms at 256 frames and 44.1 kHz. Keep the refresh on the design clock (U097, U326). |
| [AverMatrix](https://www.airwindows.com/avermatrix/) | 0.32 | −2.97 | Inverting the wet signal also boosted dry gain. Keep subtraction from unity as described by the author, including the tenth tap at maximum width (U024, U025). |

For Galactic2, halve the input level, set the four controls to 0.5, 1, 0.5 and 1, then follow one second of input with three seconds of silence. The last second differed by −0.762 dB. With a one-frame first call it matched in double precision. Changing the length of the first callback should leave a frozen tail alone.

For 14 more outliers, extend the held comparison to 2.8 seconds on the unchanged implementations. Compare the first measured window with the final 200 ms, with and without a one-frame first call and again in dual mono.

- **Cabs** at 0.68 still differed by −1.56 dB. A 22.04 kHz component dominated the difference in cabinet 5. On the original 200 ms signal, the fraction of energy above 20 kHz was −6.84 dB upstream and −28.86 dB in Rust. Applying the ten-step sag cursor, bounded DC discharge and 21.3 kHz low-pass to a separate C++ build reduced peak error to 1.86e−15 (U021, U056, U231).
- **ConsoleX3** at 0.68 went from +1.224 to 0.000 dB. **ConsoleX3Mono** went from +1.172 to −0.177 dB. **Dynamics3Mono** at 0.32 retained +0.749 dB. Keep the startup gain and detection of peaks of either sign (U034, U036).
- At defaults **Isolator3** went from −0.592 to 0.000 dB, **PocketVerbs** from −0.671 to +0.007 dB and **AutoPan** from +1.089 to +0.129 dB. **Galactic** at 0.68 went from −0.976 to −0.046 dB. **GalacticVibe** at 0.32 went from −1.110 to −1.324 dB. Keep the repaired initial modulation speeds in the latter three. The original first revolution could run a million times too fast (U144, U268).
- **LRConvolve3** at 0.68 retained −0.982 dB with the persistent trigger release (U053). **SampleUndelay** retained +0.598 dB at 0.68 with its 50 ms dry reference (U062, I021).
- **Lowpass2** at 0.68 differed by −0.884 dB in double and **Tape** at 0.32 by −1.144 dB in float. Both follow the other original precision (U054, U101). **Compresaturator** at 0.68 in float went from +1.270 to +0.883 dB. Keep the separate channel envelopes and common expansion curve (U046, U047).

### Original AU settings

Compare the [MacAU initial values](https://github.com/airwindows/airwindows/tree/2b01569fde968f0ff7cd6c8caa0cbb5bea7eff89/plugins/MacAU) with the [VST constructors](https://github.com/airwindows/airwindows/tree/2b01569fde968f0ff7cd6c8caa0cbb5bea7eff89/plugins/LinuxVST/src). The [eight presets](docs/manual/presets) offer the AU starting sounds without changing plug-in IDs, normalized defaults or session recall. Each file was exported through the rsAirwindows AU's native ClassInfo property, loaded into a second instance and checked against the displayed controls. The [manual settings](docs/manual/au-starts.json) also work in CLAP and VST3.

| Effect | Existing start | Optional AU start |
| --- | --- | --- |
| DubSub, DubCenter | Signed Grind, Bass and Sub outputs at zero | +0.33, +0.49 and 0, corresponding to 0.665, 0.745 and 0.5 normalized |
| Biquad | Notch at 2,752.663 Hz, Q 3.75875 | Lowpass at 11,002.95 Hz, Q 0.7071. Use the AU frequency at 44.1 kHz across host rates. Invert the cubic controls to get approximately 0.793674 and 0.285391. |
| TapeFat, TapeDelay | Depth 3 | Depth 8. Set Depth to 5.5/29 inside the eighth tap's interval. TapeDelay still starts dry. |
| ResEQ, SingleEndedTriode | Dry/Wet 0% | Dry/Wet 100%. Raise a resonance to hear ResEQ. |
| HighImpact | Output off, Dry/Wet 0% | Output 0 dB, Dry/Wet 100% |

### Room overload and host verification

With wet at maximum and all other controls at 0.68, send +2²⁰ at frame 512 on the left and −2²⁰ at frame 623 on the right. Leave the rest of two seconds silent. Measure the largest absolute sample from 250 ms up to 500 ms in double precision at the design rate.

| Effect | Original | 0.6.0 | 0.7.0 |
| --- | ---: | ---: | ---: |
| kCyberCity | 2,649.7 | 2,625.3 | 0.25535 |
| kRockstar | 1,698.2 | 1,729.8 | 0.16471 |
| kRockstar2 | 1,035.2 | 1,028.1 | 0.01556 |
| Ultralight | 3,416.1 | 24.24 | 0.05170 |
| Ultralight2 | 10,101 | 10,037 | 0.15413 |
| Ultralight3 | 3,392.9 | 2,297.9 | 0.05177 |

The [room send](dsp/src/reverb/mod.rs) passes magnitudes through 8 unchanged. Above 8, send magnitude becomes `16 − 64 / abs(x)` with the original sign. This protects the delay history. Dry gain is independent and the output can still exceed full scale. Against the preceding draft, impulse magnitudes 4 and 8 produced identical audio across six rates and both precisions. From 250 ms to one second, the maximum fully wet peak stayed below 0.53 at 2²⁰ and 0.541 at 10¹². See the [native overload check](validation/host/tests/native/overload.rs).

The local build verified 42 staged bundles across AU, CLAP and VST3 for the 14 changed effects. The validation binaries passed 71 tests. For the following comparisons use 44.1, 48, 88.2, 96, 176.4 and 192 kHz.

- The **corrected C++** check covered 31 effects. All 31 passed 186 double or AU cases (1,262,779 stereo frames, maximum error 4.38e−8) and the 30 with VST float passed 180 (1,236,001 stereo frames, 5.45e−8). These runs check the implementation of the documented differences. The comparisons with unmodified source above assess the sound.
- To check **automation**, hold every control at 0.68 or set parameter `j` to `abs(((i + 13*j) % 64) / 32 − 1)` for each 32-frame block `i`, starting at zero. Play 240 ms of the transient signal below at gain 0.36, adding 0.28 at frame 100 on both channels. Split the calls into eight frames with the same event times. All 336 comparisons produced identical samples. Reported latency matched 0.6.0 for every processor, rate and precision.
- To check **invalid samples**, use the same signal for 600 ms, silence from 125 to 250 ms and controls at 0.68. Inject NaN, both infinities and +10¹² starting at frame 511 on the left, then −10¹², NaN and both infinities at frame 620 on the right. Play 0.4 and −0.2 at the end of the gap. In all 168 renders, the output stayed finite and matched a second run with only the nonfinite inputs replaced by zeros.
- To measure **processing cost**, run one instance of each changed VST3 in double precision at 48 kHz, 32 frames. Use a 997 Hz sine at 0.24 peak on the left and −0.7 times that on the right. Warm up for 256 callbacks, then time 4,096 per mode. Alternate versions in ABBA and BAAB order. The median sum of the 14 mean processing times went from 2,215.6 to 2,198.0 ns/frame held (−0.8%) and 2,957.4 to 2,939.6 moving (−0.6%). The two builds were effectively even at this run-to-run spread. LeadAmp had the highest median moving callback p99, 23.15 to 23.98 µs. At 48 kHz the five amps report 47 frames, kCyberCity and TapeFat 53, ToTape9Mono 55 and the remaining six zero.

Use this transient signal for the short renders and host checks. The 550 ms renders use gain 0.29, except Point at 0.08. Level-matched residuals use one gain across both channels to match the original stereo RMS before subtraction.

```python
import numpy as np

def transient(rate, seconds=0.55, gain=0.29):
    t = np.arange(round(rate * seconds)) / rate
    beat = t % 0.125
    kick = np.cos(2 * np.pi * (65 * beat - 1.9 * np.exp(-beat * 100)))
    noise = np.random.default_rng(42).uniform(-0.4, 0.4, t.size)
    drum = 0.7 * kick * np.exp(-beat * 34) + noise * np.exp(-(t % 0.0625) * 142)
    left = 0.45 * np.sin(2 * np.pi * 997 * t) + drum
    right = 0.28 * np.sin(2 * np.pi * 311 * t) - 0.35 * drum
    return gain * np.stack([left, right + 0.18 * np.sin(2 * np.pi * 997 * t + 0.5)])
```

## 0.6.0

[PR #127](https://github.com/robhanlon22/rsAirwindows/pull/127) restores seven processors. Compare the [0.5.0 baseline](https://github.com/robhanlon22/rsAirwindows/tree/6515ed320c84cd327d85592ca63127c120340104) and [0.6.0 DSP](https://github.com/robhanlon22/rsAirwindows/tree/9d84e85344ef4fdaf7c5daf1241c1268d1b46c12) with [original Airwindows](https://github.com/airwindows/airwindows/tree/2b01569fde968f0ff7cd6c8caa0cbb5bea7eff89). The [provenance ledger](validation/PROVENANCE.md#sound-restoration-in-060) explains which audible artifacts belong to the sound and which protections remain.

### Held controls

Run the original C++ processing paths with the [reference host](validation/README.md#auditing-behavior-changes) and send the same input and normalized controls to the packaged VST3s. Start a fresh instance at constructor settings, all controls at 0.68 and all at 0.32. Use 256-frame calls and the [design rate](validation/design-rates.csv), 96 kHz for Distortion, HipCrush and Nikola and 44.1 kHz for the other 60 candidates. Sum five sines at 50, 230, 1290, 5070 and 11030 Hz. For zero-based tone index j use 0.07 peak and 0.917j radians on the left and 0.062 peak and −0.817j radians on the right. Measure the final 100 ms of 200 ms with no time shift.

**44 of 63** now agree within 1e−7 peak sample error over all three renders in double precision, up from **39**. Single precision went from **40 to 45 of 62**. RingModulatorMono has only an AU source. The tables below separate the original comparison from tests against the corrected C++ implementation.

| Processor | Largest absolute stereo RMS difference, dB (0.5.0 → 0.6.0) | Peak sample error, double (0.5.0 → 0.6.0) | Peak sample error, single (0.6.0) |
| --- | ---: | ---: | ---: |
| PitchNasty | 0.983 → 0 | 0.353 → 0 | 2.98e−8 |
| DeRez | 0.647 → 0 | 0.281 → 0 | 0 |
| DeRez2 | 0.292 → 0 | 0.209 → 1.39e−17 | 2.98e−8 |
| DeRez4 | 0.081 → 3e−7 | 0.0597 → 1.09e−8 | 2.98e−8 |
| DeRez5 | 0.290 → 2e−7 | 0.0103 → 3.45e−9 | 7.45e−9 |
| GlitchShifter | 1.782 → 1.782 | 0.343 → 0.349 | 0.349 |
| TripleSpread | 1.782 → 1.782 | 0.165 → 0.164 | 0.164 |

The other 56 processors gave identical before and after samples. The 39 that already passed were BitGlitter, Chamber2, Creature, CrunchyGrooveWear, Deckwrecka, Discontinuity, Disintegrate, Distortion, Ditherbox, Echojam, ElectroHat, Fracture, Gringer, HipCrush, MultiBandDistortion, Nikola, Noise, PitchDelay, Pockey2, RawGlitters, RawTimbers, Silhouette, SoftClock2, TPDFWide, TapeDust, TapeDustFix, Texturize, TexturizeMS, VoiceOfTheStarship, XBandpass, XHighpass, XLowpass, XNotch, XRegion, YBandpass, YHighpass, YLowpass, YNotch and ZRegion.

### Pitch and splice character

At 44.1 kHz send fully wet 997 Hz left and 641 Hz right sines. Use zero feedback unless shown. Apply a Hann window to the second half of each left-channel render and measure power above 5 kHz relative to total power in dB. Use two seconds at 0.5 peak for PitchNasty and one second at 0.25 peak for the other two.

| Setting | Original | 0.5.0 | 0.6.0 |
| --- | ---: | ---: | ---: |
| PitchNasty, shift −24, Grind −18 | −31.26 | −62.47 | −31.26 |
| PitchNasty, shift −12, Grind 0 | −25.85 | −63.05 | −25.85 |
| PitchNasty, shift +12, Grind +12 | −18.52 | −64.75 | −18.52 |
| PitchNasty, unison, Grind 0, Feedback 0.7 | −21.48 | −204.90 | −21.48 |
| GlitchShifter, centered Note, Trim 0.875, Tightness 0.99 | −11.09 | −27.59 | −13.65 |
| GlitchShifter, centered Note, Trim 0.875, Tightness 0.94, Feedback 0.3 | −14.28 | −29.76 | −21.87 |
| TripleSpread, Spread 1, Tightness 0.99 | −20.92 | −51.85 | −24.04 |

Repeat PitchNasty at 0.05 peak. Divide each result by its input amplitude before subtracting. At +12/+12 the RMS difference was −12.58 dB for both the original and 0.6.0. The 0.5.0 difference was below the −300 dB measurement floor. The [native wrap test](validation/host/tests/native/rates.rs#L488) checks both level dependence and pitch over five settings, six rates and both sample formats.

GlitchShifter and TripleSpread still differ at unison. The original reads toward the writer and can reach a previous lap. The port reads a causal group of taps and retains the corrected crossing history. The short switch is audible again at high Tightness. The [splice test](validation/host/tests/native/pitch.rs#L6) measures second differences to catch accidental long fades. It allows crossings to occur at different samples.

To separate read order from splice shape, compare a second C++ build changing only the interpolation neighbors from +1/+2 to −1/−2. Use centered Note, Trim or Spread at 0.25, 0.6, 0.6875, 0.875 and 1, and Tightness at 0, 0.5, 0.7, 0.81, 0.85, 0.87, 0.9, 0.925, 0.94, 0.95, 0.96, 0.97, 0.98, 0.99 and 1. Repeat GlitchShifter at Feedback 0.3. Across 225 settings, the median absolute difference in high-band energy over non-silent channels fell from 18.25 to 2.44 dB for GlitchShifter and 39.73 to 1.35 dB for TripleSpread. Against **unmodified** C++ the respective medians fell from 28.44 to 4.55 and 56.75 to 6.33 dB. These figures describe one signal and frequency band. The switches, tuning and feedback can still differ.

### Other differences retained

| Effects | What isolated the difference |
| --- | --- |
| DeRez3, Pockey, DeBez, RingModulator, RingModulatorMono, Fracture2, ZRegion2 | Give the original one initial frame at the requested controls before the regular blocks. The startup ramp accounts for the discrepancy, including the carrier phase. Focused comparisons then agreed within 5.96e−8. Keep the block-independent startup. |
| DustBunny | The VST float path matched exactly. AU and float VST inspect float bits and divide the correction by 2.5. The double path inspects a word of a widened float and uses 0.734. Keep safe float masks in both precisions. The [dropout test](plugins/dust_bunny/src/lib.rs) counts input and midpoint losses separately over 4096 bit patterns. |
| StarChild and StarChild2 | One continuous C++ call agreed with 256-frame Rust processing through 22,051 frames. Repeated C++ calls reset offsets and diverged at frame 435. Keep the [integer grain behavior](dsp/src/grain.rs) and continuous offsets. |
| TremoSquare, SoftClock and SoftClock3 | Retaining the oscillator or bar remainder in the reference removes accumulated timing error. TremoSquare still waits for each side's zero crossing and can miss several fast switches. |
| Melt and Meltdown | The mirrored tap in Melt and the ramp precision and 256-frame alignment in Meltdown account for the differences. Isolating these and the clock corrections above gave agreement within 5.97e−8 on 32,768-frame tone and impulse renders. |
| Doublelay and StereoDoubler | With damping, first-pass writer protection and continuous tap curvature (U065, U066, U389), the reference agreed within 1.67e−16. The original and port retained the same dominant shifted frequencies. |

### Constructor differences

Keep the existing normalized Linux VST defaults for all 62 effects with a VST source. RingModulatorMono follows its AU source. The [Mac AU constructors](https://github.com/airwindows/airwindows/tree/2b01569fde968f0ff7cd6c8caa0cbb5bea7eff89/plugins/MacAU) and [Linux VST constructors](https://github.com/airwindows/airwindows/tree/2b01569fde968f0ff7cd6c8caa0cbb5bea7eff89/plugins/LinuxVST/src) differ in these cases. Set the controls explicitly for comparisons between formats.

| Effect | Original AU | Original VST and rsAirwindows |
| --- | --- | --- |
| PitchNasty | Note 0, Bend 0, Grind −12 | Note −12, Bend −12, Grind −18 |
| Doublelay | Detune +0.2 | Detune −0.6 |
| Echojam | Pattern index 5 | Pattern index 8 |
| SoftClock, SoftClock2, SoftClock3 | 120 BPM, pattern 4, one pulse per beat | 80 BPM, pattern 6, 0.75 pulses per beat |
| Silhouette | Wet control 50% (3.125% after taper) | 0% |
| Discontinuity | 100 dB | 105 dB |
| Pockey2 | 12 bits, 4096 levels | 11.92 bits, 3875 levels |

### Automation, safety and cost

The seven effects passed 42 corrected-reference cases per precision (212,022 stereo frames each, maximum errors 5.07e−8 and 5.45e−8). All 21 macOS AU, CLAP and VST3 bundles matched their Rust kernels. The corrected comparisons include the port's chosen departures. The original measurements above use a separate profile.

At 44.1, 48, 88.2, 96, 176.4 and 192 kHz, render 375 ms of tones, decaying drum hits and stereo impulses at 811-frame intervals. Hold all controls at 0.68, then run a separate render with staggered triangular sweeps updated every 32 frames. Split each call into four 8-frame calls without moving the events. Both precisions gave finite, identical output and unchanged latency across 6,769,364 stereo frames. A separate DeRez4 test ran 2,000,117 frames at seven subdivisions up to 999,999 ticks without losing a capture.

Measure packaged double VST3s in 32-frame calls on Apple Silicon. Warm up for 256 calls, then time 4096 calls with a 0.24-peak 997 Hz sine and right gain −0.7. Hold controls at 0.68 or move each through a 64-call triangle, offset by 13 calls per control. Run 0.5, 0.6, 0.6, 0.5 twice and take medians of four runs per build. Summing these seven processors within each run, time fell 11.9% held and 16.8% moving at 48 kHz. At 44.1 kHz it rose 1.2% and 4.9%. At 96 kHz it fell 1.0% and 4.6%. These are short host calls on a specific workload.

| Effect at 48 kHz | Held ns/frame | Moving ns/frame | Moving p99 µs/call | Reported delay, frames |
| --- | ---: | ---: | ---: | ---: |
| PitchNasty | 100 → 44 | 169 → 55 | 11.81 → 2.15 | 0 → 53 |
| GlitchShifter | 54 → 57 | 71 → 79 | 3.12 → 3.52 | 53 → 53 |
| TripleSpread | 52 → 56 | 73 → 79 | 3.31 → 3.21 | 53 → 53 |
| DeRez | 70 → 65 | 58 → 54 | 2.42 → 2.27 | 53 → 53 |
| DeRez2 | 111 → 105 | 110 → 107 | 4.65 → 4.15 | 53 → 53 |
| DeRez4 | 56 → 56 | 67 → 69 | 2.79 → 2.69 | 53 → 53 |
| DeRez5 | 66 → 65 | 77 → 77 | 3.10 → 2.94 | 53 → 53 |

PitchNasty reports zero frames at 44.1 kHz and 105 at 96 kHz. Each memory run opened two instances of a given VST3, then added 32 more, rendering eight 128-frame calls each. Divide the change in macOS heap bytes in use by 32. For one additional set of the seven instances, including host storage, the difference was −2,336 bytes at 44.1 kHz, +2,944 at 48 kHz, −17,280 at 96 kHz and −57,728 at 192 kHz. Three runs agreed. This excludes first-load costs and shared tables already resident.

## 0.5.0

The [upstream comparison](https://github.com/airwindows/airwindows/compare/6d87013e5091dbc907af7d62ab9451c0afb44b6e...2b01569fde968f0ff7cd6c8caa0cbb5bea7eff89) removed the separate PurestConsole4Channel and PurestConsole4Buss projects. The combined PurestConsole4 and PurestConsole4Mono sources are unchanged. TapeDustFix was already present in the previous source tree. The new revision updates its listing in both Airwindopedia.txt and what.txt.

The catalog now has 538 VST references, 27 AU-only references and three Rust variants. The [current reference instructions](validation/README.md) use the new revision. Earlier results below retain the original catalog sizes.

## 0.4.0

[PR #124](https://github.com/robhanlon22/rsAirwindows/pull/124) reduces processing cost and moves eligible returns one host frame earlier. The [0.3.0 baseline](https://github.com/robhanlon22/rsAirwindows/tree/f6529f95010f6c2f177a2a5e6fd19eba96912d43) and the [measured DSP revision](https://github.com/robhanlon22/rsAirwindows/tree/efdf2898e9b446fd5dbbeeef115a328c48576e16) use the same [per-effect calibrations](validation/design-rates.csv). See the [78 cost and verification records](validation/PROVENANCE.md#processing-costs-and-verification-in-040) for individual changes and regression tests.

### Audio and host timing

Compare the overlapping output of each stream after accounting for the difference in reported delay. Check both the original and shifted schedules at the same input positions, including one-frame automation. The [new schedule](dsp/src/resample/parallel.rs) emits a window early only when the unavailable input has zero weight. It retains the full filter response and supplies the real input for later windows. The corresponding dry audio, delayed controls, bypass and host delay move together. Detectors and final host stages that require the full interval retain it. The [C++ regression](validation/host_test.cpp) compares the corrected clock against the full history. The original C++ profile is unchanged.

| Direct comparison with 0.3.0 | Cases | Overlapping channel samples |
| --- | ---: | ---: |
| Prepared at the active rate | 12,540 | 229,780,104 |
| Direct Rust with a rate change and reset | 12,540 | 229,767,008 |
| Zero and near-endpoint controls | 6,840 | 125,322,912 |
| Delay wraps and moving taps | 96 | 31,157,292 |

All 616,027,316 values matched bit for bit in these comparisons. For the endpoint comparison only, the baseline received +0 instead of −0 for the seven corrected room clocks. Each precision runs at seven standard rates and four unusual rates in the first two schedules. The sweep comparison retained all 4,420 results at the compensated positions. Concurrent rendering matched another 50,048,472 samples. The lifetime probe covered 5,130 create, activate, render, reset and drop cases. The instrumented build recorded no allocation or shared-cache entry during rendering and reset. After destruction the tracked allocation balance was zero.

- **Signed zero.** With a sustained input, change the subdivision to −0 and compare with +0. In CreamCoat, kBeyond, kCathedral3, kCathedral4, kGuitarHall, kPlate140 and kPlate240 the two signs previously selected different periods. They now select the slowest subdivision. The separate two-sign comparison matched all 8,210,720 samples across 70 cases.
- **Edits near a boundary.** Shifting the input edit by the latency difference changes the guitar waveform under the control. Keep the input edit fixed and move only the observation. All 648 trials across nine neighboring phases of 12 edits at three rates matched, including 4,616,064 samples of held and edited audio. The [PointyDeluxe2 regression](validation/host/tests/native/filter_motion.rs) also records the two largest neighboring responses. For [kRockstar2](validation/host/tests/recovery/reverb.rs), three 1,024-frame peaks changed when samples crossed a block boundary. The two corrected C++ schedules agreed on all 233,474 overlapping channel samples at 44.1, 48 and 192 kHz.
- **Live change without reset.** Using the standalone unprepared Rust processor, change the sample rate without resetting. Some effects have already processed an additional design tick at that boundary. In 3,030 of 12,540 cases the output following the switch differed from 0.3.0, affecting 2,662,047 of 15,987,972 post-switch samples. With a reset, all cases matched. Native plug-ins prepare for the active rate on activation. The final automation pass also matched all 229,793,488 samples of the previous 0.4.0 build including these transitions.

### Direct processor cost

Apple M4 Pro, 48 GB, macOS 27.2.1, arm64, Rust 1.93.1. Run each stereo processor with the same 501 Hz left and 230 Hz right input. Hold continuous parameters at 0.68 or move them together in a 64-block triangle between 0 and 1. Leave menus at their defaults. Time the render call after warmup. The four rounds put each build in every position once. Take the median of three 512-block mean times per effect in each round and then the median across rounds. For callback p99, pool each round’s 1,536 timings per effect before taking the median across rounds.

At 48 kHz and 32 frames the time columns sum per-effect costs in µs per stereo frame. Tail columns are the median individual callback p99 in µs. These totals treat all effects equally. Host scheduling and the combination of effects in a project determine actual DAW load.

| Build | Held | Sweep | Held p99 | Sweep p99 |
| --- | ---: | ---: | ---: | ---: |
| 0.1.0 | 31.38 | 30.48 | 0.854 | 0.917 |
| 0.3.0 | 46.70 | 67.92 | 2.146 | 3.407 |
| 0.4.0 [before the last pass](https://github.com/robhanlon22/rsAirwindows/tree/98ae7a746622596557c44bfe67a3fd4b331c474b) | 41.26 | 56.16 | 1.823 | 2.823 |
| 0.4.0 | 41.15 | 55.83 | 1.834 | 2.802 |

Compared with 0.3.0 the totals fell 11.9% held and 17.8% moving. Of 570 effects, 545 measured faster on sweeps and 394 saved at least 10% in one or both modes. Compared with 0.1.0, totals remain 31.1% and 83.2% higher respectively. No 0.4.0 direct call exceeded 666.7 µs in the 3,502,080 observations per mode. The longest moving call took 485.5 µs. These observations do not establish a worst-case bound.

The last pass saved another 0.59% during sweeps. Summing every measured sweep duration instead of taking medians gives 0.57%. That fell below the 5% threshold for another broad optimization pass. The 11 ConsoleH and ConsoleX processors saved 3.99% together. Their median sweep p99 fell from 25.77 to 24.63 µs. The biggest wins in this family came from processing adjacent ticks through each ConsoleX3 filter stage, retaining per-sample crossfade weights and separate histories for quiet channels. Small changes varied between runs.

Each entry below gives sweep ns per stereo frame and p99 µs per 32-frame call. The last three rows cover two sweep regressions and a held-control outlier in the direct benchmark.

| Processor | 0.1.0 | 0.3.0 | Before last pass | 0.4.0 |
| --- | ---: | ---: | ---: | ---: |
| ConsoleHBuss | 69.8 / 3.04 | 322.9 / 16.81 | 206.9 / 8.12 | 201.3 / 7.96 |
| ConsoleHChannel | 243.7 / 12.42 | 684.9 / 31.21 | 568.8 / 27.21 | 564.7 / 26.10 |
| ConsoleHPre | 210.4 / 8.69 | 630.0 / 28.71 | 522.6 / 24.50 | 517.4 / 23.42 |
| ConsoleX2Buss | 76.4 / 3.29 | 314.3 / 17.35 | 282.8 / 11.71 | 275.8 / 11.94 |
| ConsoleX2Channel | 255.6 / 11.40 | 657.2 / 29.75 | 554.2 / 26.69 | 555.0 / 26.81 |
| ConsoleX2Pre | 210.1 / 8.94 | 615.6 / 29.19 | 514.2 / 26.17 | 509.3 / 23.63 |
| ConsoleX3 | 298.5 / 21.71 | 593.7 / 36.33 | 547.1 / 33.96 | 460.8 / 27.23 |
| ConsoleX3Mono | 355.8 / 23.19 | 612.1 / 35.42 | 555.7 / 33.65 | 460.6 / 27.08 |
| ConsoleXBuss | 131.6 / 5.77 | 764.9 / 34.35 | 474.5 / 23.29 | 472.6 / 23.38 |
| ConsoleXChannel | 135.7 / 6.00 | 720.1 / 31.00 | 552.1 / 25.77 | 551.3 / 26.21 |
| ConsoleXPre | 107.5 / 4.40 | 648.3 / 28.02 | 490.4 / 23.15 | 490.6 / 24.62 |
| ADClip7 | 138.8 / 5.77 | 384.8 / 17.75 | 327.1 / 16.54 | 325.7 / 14.31 |
| ChimeyGuitar | 599.6 / 65.52 | 796.7 / 68.62 | 758.8 / 66.83 | 822.5 / 71.17 |
| ToTape7Mono | 157.0 / 8.06 | 197.3 / 10.23 | 182.3 / 8.83 | 212.6 / 11.25 |
| ToTape9Mono | 181.4 / 9.48 | 215.9 / 9.81 | 195.4 / 9.65 | 195.3 / 11.60 |

Three additional rounds per host setting rotated 0.1.0, 0.3.0 and 0.4.0. They used 512 blocks per trial at 44.1, 48, 96 and 192 kHz, 192 at the other rates and 128 in the 128-frame test. The table gives time saved relative to 0.3.0 in this independent run. Delay counts are for default settings. No reported delay increased in 6,270 comparisons across 11 host rates.

| Host kHz | Frames | Held saving | Sweep saving | Median delay in frames, 0.3 → 0.4 | One frame earlier |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 44.1 | 32 | 9.0% | 13.8% | 0 → 0 | 75 |
| 48 | 32 | 11.6% | 17.3% | 48 → 47 | 328 |
| 88.2 | 32 | 11.3% | 18.2% | 90 → 89 | 337 |
| 96 | 32 | 12.1% | 18.6% | 96 → 95 | 272 |
| 132.3 | 32 | 13.3% | 19.2% | 134 → 133 | 332 |
| 176.4 | 32 | 12.5% | 18.1% | 178 → 177 | 332 |
| 192 | 32 | 15.7% | 21.2% | 192 → 191 | 331 |
| 48 | 128 | 12.3% | 17.4% | 48 → 47 | 328 |

At 48 kHz, 367 processors still report more delay than 0.1.0. Among those, the median increase is 53 frames (1.10 ms). The largest is BezEQ2 at 4,510 frames (93.96 ms). Its impulse peak occurs at the reported frame with default, minimum and maximum band settings. The shorter wait removes only the unused edge. Trimming active filter support would change the response.

### Host comparisons

The local workspace passed 3,405 tests. The 1,710 locally signed AU, CLAP and VST3 bundles matched their Rust kernels. All three archives contained the same files tested, with unique plug-in identifiers, version 0.4.0 and build 4. All 638 tests in the release host suite passed with `STRESS_BLOCKS=512`, including the normally ignored cases.

- VST3 covered all 570 effects at six rates in both precisions, plus longer renders of 13 effects. All 443,225,300 and 101,087,828 overlapping channel samples respectively matched 0.3.0 after delay compensation. Fresh and reset output matched. All 583 VST3 output file hashes matched the previous 0.4.0 build.
- CLAP covered five rates, both precisions and four buffer layouts. Comparing layouts checked 597,360,000 samples over 1,094,400 callbacks. All 149,329,256 overlapping samples matched the reference. Bypass follows the host event position, so the check selects wet or compensated dry output there.
- With the same 32-frame input at 48 kHz, a CLAP host timed 20 modules sequentially. Each instance wrote to its own output buffer. Each row shows mean / p99 time in µs for the whole group. The figures are medians across nine 2,048-block trials from three processes per version.

| Automation | 0.1.0 | 0.3.0 | 0.4.0 |
| --- | ---: | ---: | ---: |
| Defaults | 25.85 / 37.25 | 50.77 / 59.25 | 44.32 / 52.42 |
| One control per block | 27.53 / 36.12 | 78.92 / 94.33 | 68.74 / 85.62 |
| One control per sample | 43.43 / 52.12 | 100.15 / 116.46 | 91.01 / 116.25 |
| All continuous controls per block | 49.51 / 82.54 | 133.76 / 173.08 | 117.10 / 180.17 |

With all continuous controls moving, the mean fell 12.5% from 0.3.0 but p99 rose 4.1%. Across all four modes 5, 0 and 14 of 73,728 calls per version exceeded the 666.7 µs block duration. In 0.4.0 one occurred with a per-sample edit and 13 with all controls moving. The longest took 8.38 ms.

A second experiment timed the calling thread's CPU use alongside elapsed time. It ran all six orders of the same three versions, with 36,864 observations per mode and version. Captured output matched each version's original run. With all controls moving, pooled elapsed p99 fell from 172.83 to 139.83 µs and thread CPU p99 from 172.92 to 140.04 µs. Across all modes, two 0.3.0 calls exceeded the block duration in elapsed time. No 0.4.0 call did so in 147,456 observations. No thread CPU interval exceeded the budget in any version. The initial run measured elapsed time alone, so the cause of the original stalls is unknown. Both runs used an offline host with ordinary scheduling.

The same test using eight instances of one packaged processor, with every continuous control moving once per block, gave these times.

| Eight copies | 0.1.0 | 0.3.0 | 0.4.0 |
| --- | ---: | ---: | ---: |
| ConsoleXChannel | 35.62 / 42.54 | 186.66 / 211.25 | 157.07 / 179.58 |
| ConsoleHChannel | 67.57 / 83.29 | 166.71 / 188.17 | 140.41 / 168.33 |
| ConsoleX2Channel | 67.48 / 77.67 | 165.14 / 189.92 | 138.41 / 164.21 |
| ConsoleX3Mono | 66.31 / 148.79 | 151.13 / 251.92 | 98.36 / 161.17 |

Across the four eight-copy groups and four modes, 0.4.0 exceeded the block duration once in 294,912 calls, with one moving control per block on ConsoleXChannel. The counts for 0.1.0 and 0.3.0 were zero and eight.

The direct benchmark's ChimeyGuitar and ToTape7Mono regressions did not repeat in separate CLAPs. In the last pass, mean times for all controls moving changed from 25.14 to 24.92 µs and 5.78 to 5.76 µs respectively. ToTape9Mono at defaults changed from 3.27 to 3.29 µs. ConsoleX3 and X3Mono fell from 17.16 and 17.30 to 12.15 and 12.34 µs. ConsoleHChannel and ConsoleX2Pre increased from 17.27 and 15.78 to 17.72 and 16.03 µs, but both improved with one control edited every sample.

In separate 128-frame CLAP calls, the summed time at defaults for the 20 effects fell 13.4% from 0.3.0. For the 16 with continuous controls it fell 19.4% with all controls moving every 32 frames and 11.8% with one control moving every sample. Median activation and start time per plug-in after opening the module rose from 214.1 to 246.7 µs. It was 4.8 µs in 0.1.0.

### Process memory

A fresh macOS CLAP host opened each of the 570 independent bundles at one project rate, rendered 64 blocks of 128 frames per instance and kept them all active. Three more sets were added without releasing earlier ones. These are median increases in physical footprint in MiB from three processes per version and rate. They include loaded code, wrappers and touched pages. The first 0.4.0 run coincided with other validation processes loading the same new bundles. It took 110 seconds to complete all four layers, followed by 6.3 and 6.0 seconds on repeat. This experiment measures memory and does not isolate cold scan or activation time.

| Host kHz | 570 in 0.1.0 | 570 in 0.3.0 | 570 in 0.4.0 | 2,280 in 0.1.0 | 2,280 in 0.3.0 | 2,280 in 0.4.0 |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 44.1 | 114.64 | 127.77 | 115.67 | 234.00 | 257.92 | 242.39 |
| 48 | 114.67 | 150.98 | 120.30 | 234.28 | 281.89 | 248.94 |
| 88.2 | 113.31 | 120.77 | 114.97 | 228.77 | 245.66 | 237.39 |
| 96 | 113.44 | 176.06 | 121.16 | 229.00 | 299.28 | 241.89 |
| 132.3 | 112.03 | 133.06 | 118.17 | 223.23 | 257.56 | 240.33 |
| 176.4 | 110.72 | 117.61 | 113.80 | 218.31 | 235.64 | 229.78 |
| 192 | 110.75 | 229.44 | 127.89 | 218.50 | 346.81 | 243.25 |

At 48 kHz the footprint of one set fell 20.3% from 0.3.0 and remained 4.9% above 0.1.0. Four sets fell 11.7% and remained 6.3% above 0.1.0. Savings depend on which processors run together. With 64 copies of Acceleration at 48 kHz the median increase was 560, 1,248 and 1,264 KiB in the three versions. For ConsoleXChannel it was 944, 1,744 and 1,584 KiB. Repeating one processor already shared its filters in 0.3.0.

The [macOS table registry](dsp/tables/src/lib.rs) shares byte-identical immutable buffers between plug-ins in one process. Each activation uses the current rate. Non-Mac hosts and separate processes cannot share storage this way. A separate counting-allocator test in one linked Rust program at 48 kHz used 54.69 MiB for the first set and 54.13 MiB for a second set. Counting each processor’s first allocation in isolation gives 82.76 MiB because it repeatedly counts identical filters.

A second test opened all 570 CLAPs eight times at both 48 and 192 kHz. It varied the order on every pass and closed each owner before the next effect rendered its last block. The same audio repeated bit for bit in each build. From cycles two through eight, 0.4.0 live heap above the empty process after closing all instances remained at 237,488 bytes at 48 kHz and 247,424 bytes at 192 kHz. Physical footprint did not fall by the same amount. It includes mapped libraries and pages the allocator keeps for reuse. A smaller comparison closed the first owner while a second processed audio across that boundary. All 80 cases matched, including an unusual 50 kHz rate. macOS kept the modules mapped, so this exercise covers object release. It cannot establish how the runtime behaves if it unmaps executable code.

## 0.3.0

Compare the [0.2.0 baseline](https://github.com/robhanlon22/rsAirwindows/tree/7d6f85305a9d4e70f91638438ce362e1fd73120d) with [PR #123](https://github.com/robhanlon22/rsAirwindows/pull/123). The target is identical audio in both precisions with the same automation, reported latency and tail. See [performance provenance](validation/PROVENANCE.md#processing-costs-and-verification-in-030) and the [native comparison instructions](validation/README.md#comparing-rust-revisions).

### Activation and audio checks

- [Every effect](validation/src/checks.rs) compares its fixed-rate activation with a reference that calculates conversion phases on demand at 44.1, 47.952048, 48, 96 and 192 kHz. The check changes controls over unequal block lengths, splits one host callback and resets between precisions. The counting allocator covers the first callback, rendering and reset.
- A host rate change calls for a new activation. Each active converter holds at most one phase table. At the design rate and on faster hosts where the effect runs natively it needs no phase table. Uncommon rates use the continuous window. Instances of the same plug-in share coefficients until the last one is released.
- The [conversion tests](dsp/src/resample/parallel.rs) compare four-frame reads against separate dot products across phase boundaries, startup and ring wrap. A reversed pair shares coefficients only when every bit matches. Each phase keeps its own normalization sum. The tests cover the longer driven filter as well as the regular filters.
- Duration-based histories reserve the maximum tap age for the active rate, including rounding, interpolation support and any alignment lag. At 192 kHz, the two detune heads in StereoDoubler and Doublelay need up to 10,021 slots each, and PitchNasty needs all 5,877 slots. At fractional rates the allocated duration rounds up while tap selection still uses the actual clock.
- A separate regression compares [ConsoleX3Mono](plugins/console_x3_mono/src/lib.rs) in stereo with two independent single-channel processors. The AU continues to use one channel. [ADClip7](plugins/ad_clip7/src/lib.rs) checks consecutive phase reads against the same history advanced one phase at a time, including wrap.
- [ToTape9Mono](plugins/to_tape9_mono/src/lib.rs) compares paired processing with two independent mono instances. The tracks use different input and silence schedules. [Transport](dsp/src/tape/transport.rs) checks the shorter tape histories against the full ring at maximum flutter. [ADClip8](plugins/ad_clip8/src/lib.rs) checks that each stage applies the gain from the correct incoming frame at every depth.
- The [half-band test](dsp/src/resample/parallel.rs) moves a stereo impulse over every history position at 2:1 and 1:2. The four outputs must match four independent reads bit for bit. The optimization requires a single phase with exact zeros at all the taps it skips. [ConsoleMC and MD](dsp/src/console/m.rs) also check the sign of zero at a master gain endpoint.
- The [Silken test](dsp/src/sinc/automation.rs) compares groups of four filter outputs with single-frame processing during changes of window length and frequency. The [CLAP bypass test](clap/src/tests.rs) checks both channels against the expected samples during five bypass changes and one gain edit in eight frames. The next block stays dry until a new edit restores the wet signal.

### Comparison with 0.2.0

The offline comparison found no sample differences, nonfinite output or tracked allocations during rendering and reset. Each stereo frame contributes two channel samples. In both precisions the reported delay and tail matched at every metadata comparison.

| Test | Cases | Channel samples |
| --- | ---: | ---: |
| Fixed activation at 11 host rates | 12,540 | 229,793,488 |
| Direct Rust processor with a rate change near the end | 12,540 | 229,793,488 |
| Signed zero, tiny positive controls and the nearest value below one | 6,840 | 125,329,632 |
| Long histories through wrap and fast tap changes | 96 | 31,157,320 |

The first two schedules cover all 570 effects. Each uses seven standard rates, 47,952.048, 69,999.5123, 44,100.1 and a value one representable step above 48,000 Hz. The long test covers ADT, BezEQ2, Doublelay, PurestEcho, StereoEnsemble and Vibrato. All 4,420 fast automation measurements matched the saved 0.2.0 results.

A separate test used 11 threads to compare the prepared and reference processors at concurrent rates. All 50,061,820 channel samples matched. Instrumenting the coefficient cache across 5,130 lifecycle cases found no cache entry during rendering or reset, no hot allocations and no retained heap after dropping both instances. The cache instrumentation was excluded from the timing builds.

### Native verification

On an Apple M4 Pro with macOS 27.2.1 and Rust 1.93.1, `cargo xtask test` passed 3,351 tests on the [DSP revision](https://github.com/robhanlon22/rsAirwindows/tree/fc9bc3624fa91c4d6f0aeccabd760cea9a1dacfd). The [packaging update](https://github.com/robhanlon22/rsAirwindows/tree/c67b7159406c43f14ae7c0db0405e0c084b1f9fc) passed the 18 package tests and `cargo xtask check`. Its new regression assertion caught the old Mac build number before the rebuild. All three archives matched the files tested locally. Every bundle had a valid local signature, its own identifier, release 0.3.0 and build 3.

- `cargo xtask verify all` checked all 1,710 Apple Silicon AU, CLAP and VST3 bundles against their kernels. The [extended host command](CONTRIBUTING.md#full-catalog-checks) passed 636 tests with `STRESS_BLOCKS=512`, including the three packaged smoke tests and the seven-rate automation sweep. Together these runs exercised all 1,714 cases skipped by the ordinary workspace command.
- The [VST3 comparison](validation/README.md#comparing-rust-revisions) matched all 570 effects against 0.2.0 at six rates and both precisions. Each case used 64 variable blocks of 1 to 2,048 frames. Thirteen effects also ran for 640 blocks per case. All 544,320,000 channel samples and reported block delays matched. Reset reproduced the same output.
- The CLAP comparison covered all 570 effects at 44.1, 47.952048, 48, 96 and 192 kHz in both precisions. For each plug-in the separate-buffer stream matched 0.2.0. The left, right and both-channel in-place layouts each matched that stream. Across the four layouts, 597,360,000 channel samples matched in 1,094,400 callbacks, including bypass changes, fast automation and nonfinite inputs.

### CPU and callback time

For each release the harness measured the same 570 processors individually with 48 kHz stereo Float64 input in 32-frame blocks. The two channels carry 501 Hz and 230 Hz. Held controls stay at 0.68. During sweeps every continuous control moves one step per block on a 64-block triangle. Stepped controls retain their defaults.

Each workload has one warm-up and three timed passes of 512 blocks. For each effect the harness recorded the median of the pass means and the p99 callback time from the fastest pass. The table takes the median again for each effect over three runs with different build orders. The time totals add the individual means. The p99 rows give the median of the 570 individual p99 measurements. Heap totals add the retained DSP allocations for one instance of each effect, then for an additional copy while the first is active.

| 48 kHz, 32 frames | 0.1.0 | 0.2.0 | 0.3.0 | Change since 0.2.0 |
| --- | ---: | ---: | ---: | ---: |
| Held total, µs/frame | 31.04 | 63.39 | 46.17 | -27.2% |
| Sweep total, µs/frame | 30.14 | 98.66 | 67.32 | -31.8% |
| Held callback p99, µs | 0.75 | 2.92 | 1.83 | -37.1% |
| Sweep callback p99, µs | 0.83 | 5.12 | 2.94 | -42.7% |
| First DSP heap, MiB | 64.13 | 439.70 | 83.33 | -81.0% |
| Additional DSP heap, MiB | 56.52 | 66.57 | 54.70 | -17.8% |

Against 0.1.0 the catalog still took 48.7% more time with held controls and 123.3% more under automation. The savings recover 53.2% and 45.7% of the increases introduced in 0.2.0. A DAW’s CPU use depends on which processors are active and how it schedules them.

Across the seven rates in the memory table below, processing time fell by 15.7–32.4% with held controls and 17.8–39.2% during sweeps compared with 0.2.0. At 48 kHz, 366 effects were at least 10% faster in one or both workloads.

The focused sweep repeated the same control changes over five timed passes of 2,048 blocks in each of five rotations. Each cell gives ns per stereo frame followed by p99 µs per callback.

| Effect | 0.1.0 | 0.2.0 | 0.3.0 |
| --- | ---: | ---: | ---: |
| ADClip7 | 145 / 5.88 | 976 / 38.33 | 396 / 15.96 |
| ConsoleHChannel | 244 / 10.17 | 1070 / 40.46 | 677 / 26.96 |
| ConsoleXChannel | 135 / 5.58 | 1131 / 42.83 | 707 / 28.12 |
| ConsoleXBuss | 132 / 5.21 | 1141 / 42.71 | 755 / 29.58 |
| ConsoleXPre | 105 / 4.29 | 1070 / 40.38 | 640 / 25.88 |
| ConsoleX2Channel | 258 / 10.88 | 1034 / 40.00 | 655 / 26.67 |
| ConsoleX3Mono | 352 / 21.58 | 1629 / 72.79 | 609 / 32.12 |
| ConsoleX3 | 299 / 20.79 | 1056 / 52.83 | 597 / 31.96 |

A separate CLAP host processed 20 plug-ins serially on one thread at 48 kHz and 32 frames. Each plug-in received the same input in its own call. The table shows the median mean and median p99 across nine passes of 2,048 callbacks. Both numbers are µs for the whole group, including host dispatch.

| Workload | 0.1.0 | 0.2.0 | 0.3.0 |
| --- | ---: | ---: | ---: |
| Defaults | 24.1 / 30.5 | 89.5 / 99.5 | 49.9 / 57.5 |
| One control per block | 27.2 / 33.6 | 127.3 / 145.4 | 77.4 / 93.0 |
| One control every frame | 42.7 / 48.8 | 150.2 / 167.6 | 98.0 / 115.5 |
| Every eligible control per block | 48.6 / 80.7 | 220.8 / 264.2 | 131.3 / 168.9 |

All 73,728 measured 0.3.0 group callbacks finished within the 666.7 µs block duration. These offline measurements exclude other DAW tasks and system audio I/O.

### Slowdowns and latency

To check individual slowdowns at 48 kHz, a follow-up alternated builds six times for 31 effects, with five passes of 2,048 blocks per run. ConsoleLAChannel rose from 182 to 202 ns/frame with held controls and from 190 to 208 during sweeps. Its held p99 increased from 7.56 to 8.58 µs. Pear’s held p99 increased from 3.17 to 3.60 µs and Righteous4’s sweep p99 from 6.21 to 7.06 µs. The apparent sweep slowdown for ChimeyGuitar in the shorter runs did not repeat.

Four more alternating runs checked outliers at each of the other rates and at 48 kHz with 128-frame blocks. At 44.1 kHz and its integer multiples, ADT, Vibrato and PurestEcho took longer during sweeps. At 44.1 kHz ADT went from 32 to 53 ns/frame held and from 88 to 105 ns/frame swept. Its heap fell from 338,600 to 82,408 bytes. At 48 kHz, where ADT interpolates fractional taps, its sweep time fell from 281 to 183 ns/frame. Other increases at 44.1 kHz included ADClip7 with controls held and Smooth and SoftGateMono under automation.

Host delay compensation stayed the same as in 0.2.0. At 48 kHz with defaults, 367 effects still reported more latency than in 0.1.0. Among those, the median increase was 54 frames (1.125 ms). The largest was BezEQ2 at 4,511 frames (93.98 ms).

### Host memory

Each measurement started a fresh CLAP host, loaded one of every plug-in and rendered 64 blocks of 128 stereo frames per instance. All used one project rate. Three more sets were added without releasing any earlier instances. The table gives the median increase in macOS physical footprint over the empty host, in MiB, across three runs per build and rate. This includes native loading and adapter costs. It excludes the rest of a DAW.

| Host kHz | 570 in 0.1.0 | 570 in 0.2.0 | 570 in 0.3.0 | 2,280 in 0.1.0 | 2,280 in 0.2.0 | 2,280 in 0.3.0 |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 44.1 | 113.88 | 517.38 | 126.78 | 233.27 | 674.86 | 256.75 |
| 48 | 113.91 | 517.06 | 149.59 | 233.58 | 672.97 | 280.56 |
| 88.2 | 112.58 | 513.94 | 119.73 | 228.05 | 660.22 | 244.31 |
| 96 | 112.61 | 513.75 | 174.81 | 228.30 | 659.39 | 298.03 |
| 132.3 | 111.27 | 512.16 | 132.11 | 222.52 | 652.49 | 256.67 |
| 176.4 | 109.97 | 510.38 | 116.41 | 217.61 | 643.30 | 234.42 |
| 192 | 109.98 | 509.84 | 228.64 | 217.77 | 642.25 | 345.88 |

At 48 kHz the first set recovered 91.1% of the added footprint but still used 31.3% more physical memory than 0.1.0. With four copies the difference was 20.1%. With one set the increase over 0.1.0 was 5.9% at 176.4 kHz and 107.9% at 192 kHz. The extra cost depends on the conversion ratio. At 192 kHz the 44.1 kHz filters need many more phases and taps. At 176.4 kHz the clocks have an integer ratio and share a much smaller set of phases.

Each standalone binary has its own cache. In a separate experiment, all 570 effects remained active in one linked Rust program. Sharing coefficients between effects lowered the 0.3.0 DSP heap for the first set from 83.33 to 55.26 MiB at 48 kHz and from 172.62 to 63.98 MiB at 192 kHz. These are requested heap bytes before native host costs. The distributed bundles remain independently installable.

## 0.2.0

Tested [0aa34feca](https://github.com/robhanlon22/rsAirwindows/commit/0aa34fecaad0e801faada06c6aaa0bdd09ee827e) on Apple Silicon with macOS 27.2.1 and rustc 1.93.1. This covers 570 effects and 2,210 controls. See the [causes and changes](validation/PROVENANCE.md#audio-and-host-changes-in-020), the [reference chosen for each effect](validation/design-rates.csv) and [how to run the reference checks](validation/README.md). The measurements below come from offline processing. They do not establish that every mix will sound the same across hosts.

### Recalling sessions

**Keep a render of an existing mix and enable delay compensation.** Host identifiers, control order and saved parameter values carry forward. Timing, tuning, gain, feedback, bandwidth and the response to automation can change.

- Compared VST3 recordings from before the PR with both sample formats at 44.1, 48, 88.2, 96, 132.3 and 192 kHz using [64 blocks per case](validation/src/schedule.rs). All 570 headers matched. Each version reproduced its own render after reset. Of 570 effects, 554 produced at least one different sample and 377 changed reported latency on at least one schedule. A difference in the last bit counts here.
- At 48 kHz with defaults, 370 effects reported a delay and 367 reported a different one from the previous version. The largest were BezEQ2 at 4,511 frames (93.98 ms) and SampleUndelay at 2,400 (50 ms). A change of setup, such as Madoggy oversampling, can require the host to recalculate compensation.
- For a separate level comparison, played 50, 230, 1,290, 5,070 and 11,030 Hz together for 500 ms with a 10 ms fade-in. Measured the final 100 ms after compensating reported delay. Among default settings with at least one version at −90 dBFS RMS or louder, 39 effects changed by more than 0.1 dB at 44.1 kHz. Across the six rates above plus 176.4 kHz, 235 crossed 0.1 dB and 118 crossed 1 dB at least once. AngleFilter at 176.4 kHz went from −158.8 to −27.6 dBFS, matching its 44.1 kHz level. The test includes both corrections and deliberate changes.

### Comparisons with Airwindows

The design register uses the original DSP at the [pinned revision](https://github.com/robhanlon22/rsAirwindows/tree/6d87013e5091dbc907af7d62ab9451c0afb44b6e) with the reference host’s storage guards. For 567 originals, measured defaults and two fixed control settings at 44.1, 48 and 96 kHz. Each row summarizes the three profiles at its selected reference. The three fork variants identify their parent. These comparisons retain the differences introduced by the fixes.

For a separate implementation check, regenerated the [corrected references](validation/README.md) and compared the optimized Mac builds at six rates. The absolute tolerance stayed at 1e−7. Isolator3 initially failed a stricter Rust comparison because the optimized square and a variable exponent rounded differently. Both builds now square explicitly.

| Corrected source | Within tolerance | Exact effects | Stereo frames | Maximum absolute error |
| --- | ---: | ---: | ---: | ---: |
| VST double and AU-only originals | 567/567 | 328 | 22,633,386 | 6.7297e−8 |
| VST single | 540/540 | 381 | 21,783,767 | 6.7297e−8 |

A fixed musical reference does not give every sample rate the same bandwidth. Frequency components above the host Nyquist limit cannot survive intact. Nonlinear harmonics, quantization, noise sequences, phase and feedback trajectories can still differ. Some converters process just the wet contribution. Full-path conversion can also limit the top end at high host rates.

### Automation and recovery

- At 48 kHz swept every control on a 2,048-frame triangle, updating every frame and every 32 frames. Of 4,420 cases, none passed the original discontinuity screen after correction. Replaying 372 saved pairs of adjacent Float32 values reduced cases above 0.025 full scale from 159 to zero. The largest remaining difference was 0.013672 in BitShiftGain. These measurements identify discontinuities, without establishing a threshold for audibility.
- Compared 26,520 single-frame jumps with unchanged controls at 44.1, 48 and 96 kHz. The only control exceeding both 0.02 full scale and 5% of the peak with a 0.25 floor on the event frame was Madoggy’s setup-only oversampling. A separate check covered 26,268 ordered changes across the 76 automatable menus after a 470 ms warmup.
- A separate check at 48 kHz moved a control to the adjacent Float32 value for one frame. In Pockey2 the 0.5 boundary changed the capture period from four ticks to three. With the control back at 0.5 the output still differed by up to 0.888. The [C++ implementation](https://github.com/robhanlon22/rsAirwindows/blob/6d87013e5091dbc907af7d62ab9451c0afb44b6e/plugins/LinuxVST/src/Pockey2/Pockey2Proc.cpp#L71) and Rust both showed a late error of 0.34427 on a [simpler 44.1 kHz example](validation/host/tests/native/edits.rs#L222). Preserving the running hold during the transition reduced the 48 kHz difference to less than 1e−15. With initially stationary controls, none of 17,064 one-frame deviations exceeded 0.025 after 650 frames plus the reported delay. A quantized setting held across the same boundary can still select a different sound.
- Checked 1,025 positions per control, including both ends, for display and parser round trips. All 2,265,250 positions passed, including Float32 conversion.
- The [extended sweep](validation/host/tests/native/automation.rs) passed 159,600 combinations of processor, rate, control trajectory, precision and input level. Its broad finite-output and runaway limits allow intentional high gain. DitherFloat can generate large noise and DC. BitShiftGain, MultiBandDistortion and Creature can exceed full scale by large amounts. Run extreme cases offline with monitoring muted.

### Time and memory

Compared to [the pre-PR code](https://github.com/robhanlon22/rsAirwindows/tree/9f065b525603887fb807aa650fab1f1d136ae519) in optimized processor-only runs. Each processor rendered 512 stereo blocks of 32 frames after warmup. The left input was a 501 Hz sine at 0.25 peak and the right a 230 Hz sine at 0.125. Set continuous controls to 0.68 or sweep them in steps of 1/32 per block. Menus stayed at defaults. Each cell is the median across 570 effects of the change in median time over three runs.

| Host rate | Fixed controls, extra ns/frame | Moving controls, extra ns/frame |
| --- | ---: | ---: |
| 48 kHz | 55.4 | 105.4 |
| 192 kHz | 26.7 | 62.0 |

The cost varies widely. At 48 kHz with moving controls ConsoleX3Mono went from about 362 to 1,670 ns per stereo frame. At 192 kHz with fixed controls PointyDeluxe2 went from 1,305 to 367. Processor time excludes the host, loading and synchronization with a device. Scheduling noise and compiler options affect these numbers.

A second simultaneous instance used a median 12,280 extra heap bytes. The first instance can also need shared tables, typically about 1.04 MiB in a plug-in that converts rates. A test instrumenting the shared cache across all 570 processors found no cache setup entries or heap allocations in render and reset, no output differences after reset, and no tracked bytes left after the last owner dropped. It used both precisions at seven distinct rates including 69,999.5 Hz and revisited 48 kHz. A separate Mac regression loaded 569 VST3s and activated eight ToTape8 instances concurrently.

### Workspace and packaged builds

`cargo xtask test --prebuilt target/native-tests` passed 2,736 Rust tests. The 1,714 ignored cases ran separately. The three packaged smoke tests and the extended sweep passed. After `cargo xtask package all`, `cargo xtask verify all` matched all 1,710 optimized AU, VST3 and CLAP bundles against their Rust processors. AU registration was local to the test process. These checks did not install or audition plug-ins in a DAW.

---

## Local verification for 0.1.0

The sections below retain the earlier measurements and their original revisions.

Tested on Apple Silicon running macOS 27.2.1 with rustc 1.93.1. The source revision is `6d87013e5091dbc907af7d62ab9451c0afb44b6e`. All 567 upstream names match the MacAU and MacSignedAU directories. The three fork variants bring the standalone build to 570 plug-ins per format.

See the [fork variant measurements](#fork-variants), [C++ audio comparison](#c-audio-comparison) and [instructions for reproducing the checks](validation/README.md). The measurements below include development builds. Each comparison describes the processors, settings and test signals it covered.

## Native IDs and control readouts

The standalone Apple Silicon VST3 comparison used [this baseline](https://github.com/robhanlon22/rsAirwindows/commit/f64e05ebeba59646d7c95063b74ad0b915de0908). The [Rust comparator](validation/src/bin/compare-rust.rs) recorded all 570 effects at six rates and both precisions with 64 blocks per case. Both builds reproduced their own output after reset. The comparison checked the expected identifier in each recording header. **All 437,760 latency readings and 221,616,000 stereo frames** matched byte for byte, as did the other header fields.

A local sweep tested the [display and parser](dsp/src/display.rs) at 1,025 equally spaced positions per control, including both endpoints. All 2,265,250 formatted values with their units parsed back to the same text, including after conversion to Float32. Continuous controls returned the same Float32 value through the host automation conversions. All menu choices kept their labels.

The [catalog tests](catalog/tests/display.rs) cover distinct full and compact names, menu ordering, host ranges and specific readout boundaries. The rendered manual matched the catalog on all 570 pages, including 2,210 controls and 77 menus.

On the [tested revision](https://github.com/robhanlon22/rsAirwindows/commit/d1e52c1d675ec1e63a7eb96a8b5868fe2e7e79b7), `cargo xtask verify all` checked all 1,710 optimized Mac bundles against their Rust processors. The Audio Component registry resolved all 570 names to their subtypes under `rsAw`.

All 570 installed Audio Units passed Apple’s `auval` checks. The reported control names, endpoints, defaults and 567 menu choice strings matched the catalog. The validator also flagged the absence of the recommended Tail Time property.

## CLAP and native packages

On Apple Silicon, `cargo xtask package clap` and `cargo xtask verify clap` built and compared all 570 standalone CLAP plug-ins against their Rust processors at 44.1, 48, 88.2, 96, 132.3 and 192 kHz. The [native check](validation/host/src/clap/render.rs) covers Float32 and Float64, a control change at frame 37, bypass in the middle of a block and delayed dry audio across a block boundary. A separate [catalog check](validation/host/tests/clap.rs) sends explicit control changes and reloads state. The [adapter tests](clap/src/tests.rs) check that edits cancelled at one sample offset leave the gain ramp unchanged and that rendering and reset allocate no memory.

[clap-validator 0.4.1](https://github.com/free-audio/clap-validator/tree/0.4.1) reported the following exceptions on the same 570 Mac bundles.

- The varying-rate test starts at 8 kHz. Every plug-in rejected this unsupported rate. The supported range is 44.1–192 kHz.
- Both parameter event tests reported unchanged values on 56 plug-ins. Fifty expose only bypass. Six also expose a stepped control. Sending the current value again can leave every control unchanged. A trace of rsClipOnly3Mod confirmed that both events repeated zero. The catalog check uses values distinct from the current settings.
- The timing check for subnormal input warned on 39 plug-ins while the Mac was compiling. Three serial runs across the catalog flagged 24, 30 and 35 plug-ins. Only rsDubSub triggered the warning in all three runs. The [CLAP input path](clap/src/audio.rs) replaces subnormal input with zero before rendering.

The rsDubSub timing check used 512-frame Float32 blocks at 48 kHz with constant inputs of opposite polarity. Each of 12 runs per level began with a reset and 16 warm-up blocks, followed by 256 timed blocks. The input order rotated on each run. Median nanoseconds per stereo frame were 244.7 at zero, 242.4 at the smallest positive subnormal, 232.5 at 1e−8 and 98.9 at 0.125. Zero and subnormal input produced identical final blocks. The extra cost tracks the [oscillator’s filter decay](dsp/src/bass/resonance.rs) below half gate, including for normal quiet samples. Under the same conditions, rsBassKit took 152.8 ns per frame at zero and 153.4 ns with subnormal input.

The [format comparison](validation/host/tests/formats.rs) matched Float32 output bit for bit across all 570 Mac AU, VST3 and CLAP test libraries at the same six rates. Each render uses blocks of 53, 1, 257, 17 and 64 frames, then repeats the sequence after reset. [Boundary tests](validation/host/tests/float_boundaries.rs) check that a bad sample on one channel leaves the other available for mid/side processing and that a large gain cannot bring subnormal Float32 input back into the signal.

The [Linux comparisons](validation/README.md) run the two C++ precision profiles against VST3. The [PR #120 run](https://github.com/robhanlon22/rsAirwindows/actions/runs/50246181679) passed all 540 single-precision comparisons and 567 default comparisons across 42,621,449 stereo frames at a tolerance of 1e−7. On macOS the same commands also compare the native Audio Unit where a float reference exists. CLAP uses the direct Rust processor as its reference.

### Linux reference portability

The first Linux comparison passed 537 of 540 single-precision effects and 563 of 567 effects in the default profile. MatrixVerb and Reverb started with different modulation phases because the Linux and Mac C libraries return different sequences for `rand()` after the same seed. Mastering and MasteringMono crossed a quantization boundary by one step (2⁻²³) at 48, 88.2 and 132.3 kHz. The [test host](validation/README.md) now reproduces the Mac random sequence and the width of Mastering’s intermediate values. Before and after this change, all 567 default reference files had identical SHA-256 hashes on Apple Silicon.

The remaining measurements use the control names and ranges of the builds under test. The recipes often give normalized inputs between 0 and 1. Use the [manual](https://robhanlon22.github.io/rsAirwindows/) for current labels and units.

## Gain recovery, gates and sample-rate changes

### Alternating gain on a sine

In Pressure5 at 44.1 kHz, set Pressre, Speed, Mewines and Dry/Wet to 1, PawClaw and Output to 0.5. Send 32,768 frames at 1/64, one frame at 1 with Speed at zero, then 65,536 silent frames with Speed back at 1. Turn Pressre down to zero. Feed a 12 kHz sine with peak 0.125 and measure the second tenth of a second.

In the original C++, one detector’s duration jumped from 25.13 to 89,632.57 samples. Each update could reduce it by at most one. One detector recovered during silence while the other was still attenuating alternate samples. That creates a component at half the sample rate minus 12 kHz. The table gives amplitudes from [offline renders](validation/host/tests/recovery/detectors.rs). Pressure4 uses one linked detector. Pressure4Mono runs two per channel. For VariMu, which measures the smaller of two adjacent magnitudes squared, use 0.05 during warm-up and two samples at 4 during the change.

| Processor | Original C++ at 10.05 kHz | Previous VST3 at 10.05 kHz | Updated VST3 at 10.05 kHz | Updated VST3 at 12 kHz |
| --- | ---: | ---: | ---: | ---: |
| Pressure4 | <1e−9 | <1e−9 | <1e−9 | 0.12476 |
| Pressure4Mono | — | 0.06119 | <1e−9 | 0.12476 |
| Pressure5 | 0.06013 | 0.06013 | <1e−9 | 0.12500 |
| VariMu | 0.06176 | 0.06176 | <1e−9 | 0.12496 |

Pressure4’s 12 kHz amplitude was previously 0.00238. The original Pressure4Mono edition is AU-only. The VST3 columns use double precision. A second check covers AU and single-precision VST3 at 44.1 and 192 kHz.

The [envelope](dsp/src/linked/pressure.rs) now limits each increase to its initial duration. At a fixed threshold, the upper bound is the larger of the initial duration and the equilibrium for a detector input of 40. Pressure’s maximum makeup brings an input of 2 to that level. BlockParty and PurestSquish use moving thresholds. Applying that second bound to their changing release shortened the decay and moved the output of PurestSquish by up to 0.207 at ordinary levels. Both now use only the growth bound.

Across 1,296 pairs of double-precision VST3 renders of eight processors, the maximum absolute difference was zero during the signal, the following silence and a quieter return. This check used a two-tone signal, gated sine bursts and constant input up to a peak of 2 at three intensities, three speed settings where available, and 44.1 and 192 kHz.

### Opening and closing gates

The [native checks](validation/host/tests/recovery/detectors.rs) compare AU and single-precision VST3 exactly and check the double-precision output separately. The preceding build failed all four detector tests.

- Dynamics2 and Dynamics2Mono at 44.1 kHz with controls 1, 0, 0, 0.5 turned a constant 0.125 into repeating levels of 0.09375, 0.0625, 0.03125 and zero. Both now pass 0.125. With Attack and Release halfway, seven seconds of silence closes the gate to a subsequent input of 0.03125. An input at 0.125 reopens it.
- In DeNoise, 8,192 silent frames with all controls full could keep an input of 0.125 muted after setting Speed and all band thresholds to zero. The output now reaches 0.125 as each disabled band returns to unity.
- SoftGate at 44.1 kHz with controls 1, 1, 0 left an offset of 0.00952 after 4,096 frames at 1/64 and 65,536 zeros. The residual now falls below 1e−6 in both SoftGate and SoftGateMono. Repeat with an input floor of 1e−8 and check that a louder signal still opens the gate.

### Direct sample-rate changes

Both Mac adapters already reset on a sample-rate change. A [direct Rust test](validation/src/checks.rs) changes the rate in place and returns to the first rate after 65,536 quiet frames. The previous implementation could revive samples from the earlier rate. An expanded sweep covered six rate pairs, four stimuli and both precisions. The largest absolute value in the following 8,192 frames fell from 1.368 to below 1.3e−7 across 432 cases.

- BussColors4, PeaksOnly, Pop and PodcastDeluxe now write continuously into fixed histories. A rate change selects the new tap ages.
- Sweeten, Distortion and ConsoleMCChannel retire the averaging stages skipped by the current rate. MidBump and the ConsoleR equalizer keep the preceding input available to the interpolator.
- Hype and the Console8 input stages read two fractional lags from the most recent eleven frames.

### Processing time

These offline VST3 measurements compare the release build from PR #116 with the updated processors on the same Mac. Each run alternated builds at the default settings with the same repeating seven-sample input. The table shows the median change in nanoseconds per stereo frame across four runs, both precisions and 32- and 512-frame blocks. Positive values mean more time per frame.

| Processor | 44.1 kHz | 192 kHz |
| --- | ---: | ---: |
| SoftGate | +1.01 | +1.07 |
| DeNoise | +23.25 | +23.49 |
| VariMu | +1.48 | +1.42 |
| Pressure4 | +0.84 | +0.82 |
| BlockParty | −5.18 | −5.04 |
| PurestSquish | −4.31 | −4.25 |
| BussColors4 | −12.12 | −30.08 |
| PodcastDeluxe | −8.17 | −7.42 |
| TapeDust | −5.70 | −5.59 |
| TapeDustFix | −9.33 | −8.78 |

SoftGate took 20–22% longer on this input. The largest absolute increase was in DeNoise, about 12% at both rates. TapeDust and TapeDustFix took 42% and 47% less time respectively. These are timing comparisons for one workload. They do not predict the CPU load of a session.

## Speaker reflections on a steady tone

The original speaker alternates two delay lines and writes a second copy of each sample 128 positions away. Its cursor visits 129 positions. As the cursor wraps, each positive tap skips one input sample and repeats another. A steady sine gains sidebands spaced by the sample rate divided by 129.

The [speaker](dsp/src/guitar/amp.rs) now reads two fixed delays per tap. For example, at 44.1 kHz BigAmp’s offset of 31 read a sample 32 frames old on 32 of every 129 frames and a sample 160 frames old on the other 97. It now mixes those two samples in the same proportions on every frame. This preserves the mean impulse response of the delay itself. Just reading the nominal offsets changed the output level of MidAmp by up to 2.70 dB in the sine sweep.

The [direct test](dsp/src/guitar/amp.rs) replays the original two lines with numbered samples and counts the ages at every offset from 0 to 127. A second check shifts the input impulse through all 256 cursor positions. The [C++ comparison](validation/src/corrections/amps.rs) uses an independent 257-slot line.

### Measuring the sidebands

At 44.1 kHz, feed the left channel a sine with period 215 frames and peak 0.125. Leave the right channel silent. Set Gain and Tone halfway, Output and Dry/Wet full. In CrickBass use Drive and Tone halfway. Discard 5,160 frames and measure the next 5,160. The sine completes 24 cycles while the original cursor completes 40. Divide the larger amplitude at bins 16 and 64 by the amplitude at bin 24.

| Processor | Original C++ | Previous 64-bit VST3 | Current 64-bit VST3 |
| --- | ---: | ---: | ---: |
| BigAmp | 2.051% | 2.051% | 0.00488% |
| MidAmp | 0.444% | 0.444% | 0.00050% |
| FireAmp | 1.429% | 1.429% | 0.00102% |
| LeadAmp | 2.044% | 2.044% | 0.00094% |
| CrickBass | 1.601% | 1.601% | <0.00001% |

The [native regression](validation/host/tests/recovery/amps.rs) checks both output channels in AU and VST3 with the sine on both inputs, except in CrickBass where only the left input feeds the bass amp.

Across 2,240 VST3 renders in both precisions at seven rates from 44.1 to 192 kHz, the RMS level changed by less than 0.011 dB. The sideband ratio fell in 1,966 of 2,016 measurements through the affected paths. The 50 exceptions were short measurements of FireAmp and LeadAmp. In 160 additional double-precision comparisons on those two amps, increasing the warm-up to 51,600 frames left 12 exceptions. Increasing the measurement to 51,600 frames as well reduced the ratio in all 160 cases, to below 0.028%.

In 8,400 paired renders of impulses, tones, noise, square waves and decays, all 26,607,616 samples on the fully dry paths and the isolated right input of CrickBass matched the preceding build. For input peaks up to 1 and a previous RMS above 0.00001 the largest RMS difference was 0.046 dB. With default controls, median processing time changed by less than 1.3% in either direction at 44.1 and 192 kHz across four alternating release runs with both precisions and 32- and 512-frame blocks.

## Amplifier overload and cabinet history

### Output after a muted overload

Run these checks offline. Set all four controls to zero in GrindAmp at 44.1 kHz. Send opposite polarities on left and right, then raise Output and Dry/Wet to full on the first zero frame. Measure the absolute peak across both channels over the next 1,024 frames. The original C++ and the previous 64-bit VST3 gave the same peaks to the precision shown.

| Input per channel | Previous peak | Current peak |
| --- | ---: | ---: |
| 132 frames at 2 | 3.3010 | 3.3010 |
| 132 frames at 8 | 34.5006 | 4.5639 |
| 132 frames at 256 | 29,572.87 | 4.6747 |
| One impulse at 4,096 | 723,401.42 | 0.4366 |

The [cabinet](dsp/src/guitar/amp.rs) receives a blend of dry and driven samples. Each tap multiplies the stored sample by a gain that depends on its magnitude. With Output full and Dry/Wet fixed at half, 132 frames at 256 left a peak of 3,719.82 on silence. It is now 0.8243. Above a dry magnitude of 2, the feed approaches 2.5 with a continuous slope. The final dry path can still pass the full input level. These peaks describe particular stimuli and do not establish a maximum output.

Across 30,720 VST3 trials on the six amps, the peak during the first 1,024 zero frames stayed below 4.76. Tests covered both precisions at 44.1, 96, 132.3 and 192 kHz. Each used an impulse, a constant, alternating polarity or a nine-sample sine at one of 20 levels up to the largest finite 32-bit float. The [native tests](validation/host/tests/recovery/amps.rs) compare AU with 32-bit VST3 and check 64-bit VST3 separately.

### Tone near zero

Send 255 zero frames followed by one stereo impulse at the largest finite 32-bit float with opposite polarities and Tone at 0.000175. Set the other three controls to full. The table shows peak magnitudes in the final 1,024 of 65,536 zero frames at 44.1 kHz.

| Processor | Original C++ | Previous 64-bit VST3 | Current 64-bit VST3 |
| --- | ---: | ---: | ---: |
| BigAmp | 1.0218 | 1.1191 | 6.57e−34 |
| MidAmp | 0.7609 | 0.8591 | 1.83e−30 |
| LilAmp | 0.7107 | 0.6901 | 4.58e−35 |

At 44.1 and 192 kHz, 648 combinations of level, processor and Tone gave a peak below 1e−24 in that interval and in the following 4,096 frames with Tone full. Limiting every low-pass input in a trial changed 68,404 samples in 42 of 2,016 comparisons with input peaks up to 2. The final change tapers the preamp input above 8 before the first ultrasonic filter.

### Overload before the first gain stage

Use the same opposite-polarity impulse in the first frame and measure frames 7,168 through 8,191 with zero-based indexing. Set every control to full except in GrindAmp, where Gain and Tone are at 0.5 and Output is at 0.8. CrickBass uses the skew calculation from the bass and combo amps. In GrindAmp and LeadAmp the bass filter stores a sample before the first saturation stage.

| Processor | Rate | Original C++ | Previous 64-bit VST3 | Current 64-bit VST3 |
| --- | ---: | ---: | ---: | ---: |
| CrickBass | 44.1 kHz | 0.59664 | 0.50381 | 4.01e−26 |
| GrindAmp | 192 kHz | 0.85307 | 0.85425 | 1.68e−26 |
| LeadAmp | 192 kHz | 1.37487 | 1.37518 | 1.16e−16 |

The [direct tests](validation/src/checks/amps.rs) check both precisions before host conversion. Another 3,402 double-precision VST3 trials covered seven processors, three rates, six control combinations and nine levels. Use an impulse, 132 constant frames or 132 frames of alternating polarity, then 65,536 zeros and 2,048 more zeros with all controls full. No sample in the last 1,024 frames before the change or the 2,048 after it exceeded 1e−6 in magnitude.

### Opening a slow filter after a level drop

At 192 kHz, send 65,536 frames at +0.5 on the left and −0.5 on the right, then the same duration at ±1e−20. Keep that floor and move one control to full. Other controls stay at Gain 0.75, Tone 0.75, Output 1 and Dry/Wet 1. The table gives the peak over the next 2,048 frames. The normalized controls are rounded here.

| Processor | Control before the change | Original C++ | Previous 64-bit VST3 | Current 64-bit VST3 |
| --- | --- | ---: | ---: | ---: |
| BigAmp | Tone 0.00034830 | 0.28928 | 0.29439 | 8.67e−19 |
| BigAmp | Output 0.00278639 | 0.20282 | 0.19165 | 5.75e−19 |
| MidAmp | Tone 0.00034830 | 1.02971 | 1.02830 | 1.70e−19 |
| LilAmp | Tone 0.00034830 | 0.01303 | 0.01385 | 2.95e−19 |
| FireAmp | Gain 0.00278639 | 0.23271 | 0.23271 | 1.07e−17 |
| LeadAmp | Gain 0.00174150 | 0.03611 | 0.03611 | 2.40e−18 |

A first trial damped every filter after 2,048 quiet frames. At full Gain it changed FireAmp’s ordinary decay by up to 0.0181. A second trial changed the slowest filters even with an active input. The [final release](dsp/src/guitar/amp.rs) acts only on a quiet channel and fades out as the input or the base coefficient increases. Across 1,440 paired renders the other channel, the first 2,048 frames after the level drop and both channels at full Gain with Tone at 0.75 and Output full matched the preceding build bit for bit.

The [native regression](validation/host/tests/recovery/amps.rs) subtracts the output for the same low floor without the earlier constant. This separates the amplified floor from a stored signal. Across 880 paired VST3 renders with floors from 1e−20 to 0.002, the residual stayed below 1e−9 for floors through 0.0001. Above 1/1,024 the input keeps the ordinary filter response.

The [corrected C++ model](validation/src/corrections/amps.rs) now includes the existing near-zero release. The [ultrasonic bank](validation/src/corrections/retuning/feedback.rs) also bounds each pair of stored values as Rust does. Without the latter correction, a 1e12 impulse in FireAmp led to a peak error of 0.139 at 192 kHz. The 96 comparison cases across both precisions and all eight processors stayed within the standard 1e−7 tolerance.

### Stereo convolution

The [shared history](dsp/src/convolution.rs) stores each stereo frame twice so the taps always read a contiguous slice, including when the cursor wraps. Each amp spends one additional stereo frame per tap and one cursor to avoid shifting two arrays per cabinet update. Cabs already used that layout. Tap order and per-channel level calculations stay the same.

Two sets of 4,032 VST3 renders straddled the cabinet and preamp thresholds with dry, wet, mixed and moving controls. All 17,882,928 samples outside the changed ranges matched bit for bit, including the fully dry renders. So did 2,110,080 samples in CrickBass at input magnitudes up to 8 and all 18,385,920 samples in 1,120 Cabs renders.

Before changing the speaker reflections, the six stereo amps took 8–19% less processing time than the build from PR #116 at 44.1 kHz and 2–8% less at 192 kHz with the default controls. Cabs and CrickBass measured within 0.5% of that build. These are median changes over four alternating runs of both release builds in both precisions with 32- and 512-frame blocks on this Mac. The [speaker measurements](#measuring-the-sidebands) cover the additional change to the delay lines.

## Desk slew and supply recovery

### DC on a repeating ramp

The [native checks](validation/host/tests/recovery/desk.rs) use opposite channel polarities at 44.1 and 192 kHz. They compare AU to 32-bit VST3 sample for sample and also check 64-bit VST3. The following measurements use the left output of 64-bit VST3 at 44.1 kHz. Repeat a linear ramp from −0.5 to +0.5 inclusive for one second, then send zeros. For Desk4 use Overdrive 0.27, Hi Choke 0.3, Power Sag and Frequency zero, Output Trim and Dry/Wet full. Move Overdrive to zero at the first silent sample.

| Processor | Samples per ramp | First output on silence, previous | First output on silence, current |
| --- | ---: | ---: | ---: |
| Desk | 3 | 7.407407 | 0.00000013 |
| Desk4 | 3 | 395.504850 | 0.00000215 |
| TransDesk | 3 | 7.692308 | 0.00000011 |
| TubeDesk | 3 | 2.000000 | 0.00000007 |
| Desk4 | 147 | 10.854783 | 0.02113704 |

The upward and downward changes sum to zero before the sine curve. After it, the small rises can add up to more than the single drop. The [accumulator](dsp/src/console/desk.rs) now keeps the signed sum within a range set by the drive and the previous output. Across 1,152 VST3 ramp trials at 44.1, 96 and 192 kHz, the magnitude after 8,192 zero frames stayed below 0.000001.

### Desk4 after overload

These tests run offline. Use 192 kHz, Hi Choke, Power Sag and Frequency at zero and both final controls at full. Send opposite polarities for one frame, then two frames at ±0.5. The table gives the next two samples on the positive input side.

| First input | Overdrive | Previous output | Current output |
| ---: | --- | ---: | ---: |
| 4,096 | Full to zero | −250.079, +250.228 | +0.370, +0.536 |
| 256 | Zero throughout | −1.061, +1.967 | +0.072, +0.885 |

The previous slope could reach the next sample through the delayed subtraction. Tapering the weighted result in a trial still gave −3.505 and +4.463 in the first case. The correction now acts on the stored slope. Across 1,728 VST3 trials with a single overload and two quieter frames, the largest absolute value on those two frames fell from 1,219.04 to 2.38 or less.

A further 7,200 trials used single impulses and four repeating patterns up to the largest finite 32-bit float. For example, at 192 kHz send 4,096 frames at 6,553,600 with Overdrive, Hi Choke, Power Sag and Frequency at zero. Raise Hi Choke and Frequency to full at silence. The old output was still 10,000 after 16,384 zeros. In the new build the first magnitude on silence stayed below 1.58 and the peak in the final 512 frames was below 0.000001 in every trial. With the overload still present, the output can reach 10,000.

### Signed steps and level

One trial used a slew limiter that kept approaching a constant input. In an isolated stage at 44.1 kHz, 157 samples at +0.5 followed by 166 at −0.5 in a loop raised RMS from 0.0135 to 0.4574 at maximum Hi Choke. Another trial reversed the slope whenever it pointed away from the input. With all six Desk4 controls at full, a 997 Hz square wave at ±1 and 192 kHz rose by 18.5 dB in the second quarter second. The [square wave test](validation/host/tests/recovery/desk.rs) checks that interval. The signed update reproduced all 96,000 frames of the previous 64-bit VST3 render exactly.

At the defaults, the RMS change in each of the four processors stayed below 0.026 dB for sines at 60, 997, 5,000, 11,025 and 16,000 Hz, at 44.1 and 192 kHz with input peaks from 0.01 through 1. The comparison uses the last quarter second of each half-second render. The [direct test](dsp/src/console/desk.rs) also checks that Desk still passes a peak above 1.9 for an input of 2.

### Rate changes within a processor

The [Rust test](validation/src/checks.rs) changes rates without resetting. At 192 kHz send TransDesk five samples at 8 followed by three at 1e−20. For TubeDesk use 1,841 samples at 1 followed by 549 at 1e−20. Process another 65,536 samples at 1e−20 at 44.1 kHz. On returning to 192 kHz, the first input of 1 produced 0.781688 in TransDesk and 0.857692 in TubeDesk. They now match fresh processors at 0.769682 and 0.788993 respectively in double precision. The largest difference from a fresh response in 128 trials across both precisions was below 0.00000006. The native adapters already start with fresh state at a new rate.

## Quantizer resolution and slope history

### Word length and DeRez

The [native tests](validation/host/tests/recovery/quantization.rs) compare AU and 32-bit VST3 sample for sample and check 64-bit VST3 separately at 44.1 and 192 kHz. For these 44.1 kHz measurements, use opposite input polarities and leave Beam’s Focus at 0.5. The table gives the peak on the left after the control change. The previous version read old codes at the new resolution.

| Quant and DeRez | Input before the change | Next 4,096 frames | Previous peak | Current peak |
| --- | --- | --- | ---: | ---: |
| CD 16, 0 to 0.75 | 1,024 frames at 1/8,192 | Same level | 0.125 | 0 |
| HD 24, 0 to 1 | One frame at 1/8,388,608 | Silence | 0.125 | 0 |
| CD 16, 0.75 to 1 | 1,024 frames at 0.125 | 1/8,192 | 0.125 | 0 |
| HD 24 to CD 16, DeRez 0 | 1,024 frames at 1/8,388,608 | Same level | 1/32,768 | 0 |

The third case checks a change in the input multiplier while the output divisor stays at eight. In 160 VST3 renders switching Quant alone, the previous output differed from starting at CD 16 in every case. Both processors now match a fresh instance for every sample. Another 672 changes of DeRez matched from the first sample. These checks include both input polarities and both VST3 precisions.

### Residual steps at fixed settings

Prime the left side with −0.125 and the right with +0.125 for 1,024 frames. At CD 16 with DeRez at 0.75, send Dark and Beam −0.000001 on the left and the opposite on the right. In Monitoring2 and the three Mastering editions with Dark selected, reverse the input polarity and lower the magnitude to 0.000000055. Count 2,048 frames at the quantizer before checking for zero. In Mastering, allow the tone filters to settle first. These three tests failed on the previous binaries.

Across 810 VST3 trials with different starting levels and input floors, 384 previously had a nonzero sample in the last 2,048 of 10,240 frames. The fresh and corrected instances both gave zero in that interval. At the half-step boundary, [Beam](plugins/beam/src/lib.rs) can still choose the upper code.

The fixed-setting comparison used 8,192 frames per render at six rates and both VST3 precisions. It included impulses, tones, overload followed by silence, a nonzero floor and values beyond the 32-bit code range. All 5,760 Dark and Beam renders matched the previous build, including repeated Dark controls. Of 5,040 renders of the other five processors, 90 changed in Monitoring2. All 1,692 changed samples went from one 24-bit step in magnitude to zero.

### Rate changes without reset

At 96 kHz in Out16, send Monitoring3 a constant 0.125 for 1,024 frames. Switch to 44.1 kHz for 65,536 zeros and return to 96 kHz. The first zero previously produced −1/32,768. All 1,024 samples now remain zero. [Both monitoring tests](dsp/src/monitor.rs) keep the Rust processor alive. The AU and VST3 adapters recreate the processor for a rate change.

The old code shifted only the range selected by the current sample rate. The [slope tests](dsp/src/quantize.rs) compare the new history against ordered arithmetic through wraps, resets, the signed 32-bit limits and every supported depth. For codes within ±2²³, all differences and partial sums fit exactly in a float. The sum equals the oldest code minus the newest. Larger codes use the original arithmetic in order. In 2,160 direct comparisons isolating the history change, all 326 differences followed a sample-rate change.

## Compressor release and quiet inputs

### Stereo link

At 44.1 kHz set Pop3 to 0.5, 1, 0, 1, 0, 0, 0, 0. Set StoneFireComp to 0.5, 0, 1, 0.5, 1, 0.5, 0.5, 0, 0, 1 to put the signal in Fire. Send 0.03125 on both sides except for the first left sample. Measure the left output 4,096 frames later at double precision.

| First left sample | Previous Pop3 | Current Pop3 |
| --- | ---: | ---: |
| 0.0625 | 0.031250 | 0.031250 |
| Next higher float32 value | 0.000314 | 0.031250 |
| 1 | 0.000314 | 0.031196 |

The [kernel tests](dsp/src/linked/pop.rs) reverse the two inputs and check the direction of each gain change. The [native tests](validation/host/tests/recovery/pop.rs) exercise Fire and Stone separately in both the compressor and the three ConsoleX strips. At 44.1 kHz a 0.5 left peak in ConsoleXPre could reduce the steady right Fire signal from 0.005699 to 0.000057. It now measures 0.005676.

### Quiet thresholds

For Pop3 and Pop3Mono, start with the settings above and lower the first threshold to 1/256. After 8,192 frames, set the threshold to 0.5 and send 0.03125 to both channels. To check the gate instead, start at 1, 0, 0, 1, 1/256, 1, 0, 0 and raise the second threshold. Measure the peak in the first 32 frames.

| Input during the first 8,192 frames | Previous Pop3 compressor | Current compressor | Previous gate | Current gate |
| --- | ---: | ---: | ---: | ---: |
| Silence | 0.000587 | 0.031250 | 0.031250 | < 1e−8 |
| 1e−20 | 0.031250 | 0.031250 | < 1e−8 | < 1e−8 |

A real signal of 1e−8 still triggers both detectors. The [native test](validation/host/tests/recovery/pop.rs) repeats these comparisons at 44.1 and 192 kHz and checks the available bands in StoneFireComp and ConsoleX. A separate gate test sends 0.125 for 4,096 frames. Even after compression drops the level below 0.0625, the gate must stay open because its input precedes compression.

At 44.1 kHz, 409,600 frames at 0.25 with minimum compression threshold and attack left the old Pop3 gains at 1.23e−321. The fastest gate release could stop there too. The [shared detector tests](dsp/src/linked/pop.rs) require zero and check recovery. Sending zeros directly to the ConsoleX filters left subnormal residuals in a trial. The lower guard preserves filter activity without driving the detectors.

In ConsoleXPre, ConsoleXChannel and ConsoleXBuss, set Highpas to 1 at 44.1 kHz. Send one stereo frame of 0.125 and −0.125, set Fader to 0 for one silent frame and send 64 more blocks of 1,024 zeros. Before cleanup, the last four blocks contained subnormal values on both sides. The [raw tests](validation/src/checks.rs) now require exact zeros in the final block. The [native tests](validation/host/tests/recovery/pop.rs) repeat the check with 256 blocks at 192 kHz. Each filter checks its two integrators together at a block boundary.

### Output dither at zero

At 44.1 kHz, feed 65,536 zeros to Pop3 with normalized controls of 1, 0, 0, 1, 0.5, 1, 0, 0. Feed its 32-bit output to Pop3Mono set to 1/256, 1, 0, 1, 0, 0, 0, 0. Raise the compressor threshold on the second instance to 0.5 and send 0.125 directly to it. The first left output was 0.003245 with [PR #113](https://github.com/robhanlon22/rsAirwindows/pull/113) and is now 0.124875. In a trial with just the detector fixes, the first gate fell quiet and started emitting noise again at sample index 18,190. After 32,768 frames the probe still returned only 0.003019. The [chain test](validation/host/tests/recovery/pop.rs) covers the shorter stimulus and both Pop3 variants.

To isolate dither, compare the same detector build with and without the zero check. Count individual left and right sample values in VST3 renders of all 570 processors at both precisions. The six-rate comparison uses 64 blocks per rate and precision. At 44.1 and 192 kHz, also check defaults, all controls at 0, 0.5 or 1, alternating endpoints, then each control at each end with the others at default. For each setting start with silence, then opposite polarities, a shared square wave with periodic changes on the right, and silence again. Each segment has 1,024 frames.

| Comparison | Values | Values changed | Changed results rounding to a nonzero float |
| --- | ---: | ---: | ---: |
| Six rates | 443,232,000 | 12,037,085 | 0 |
| Two rates with control changes | 231,669,760 | 20,680,154 | 0 |

The first comparison changed 255 processors, the second 379. GuitarConditioner and PowerSag changed only in the first. The longer gate renders added Pop3 and Pop3Mono for 383 processors in all. DitherFloat had the largest absolute difference, 6.735e−8 at most. The [noise tests](dsp/src/noise.rs) check the following random draw. An offline check also compared all 4,278,190,080 finite binary32 encodings with the exponent calculated directly from the 32-bit fields, including both signed zeros and the two largest finite values.

### Compresaturator

Set Drive to +12 dB, Clamp to 100%, Expand to 50 samples and both output controls to 1. Send 0.125 for 200 frames at 44.1 kHz. Return Drive to 0 dB and send silence. The window starts at 500 samples and shrinks by one each frame. After 149 silent frames, the first 0.125 probe still returns 0.043077. After 150 it returns 0.124675. With 512 silent frames followed by 65,536 samples at 0.125, the last output rose from 0.018961 to 0.124509. Alternating between 0.001 and −0.001 for the same 512 frames gave the same result to six decimal places. A separate check keeps the small, valid contributions of a steady 0.008 input.

The [processor tests](plugins/compresaturator/src/lib.rs) keep the other channel active and check a sustained 220 Hz sine. The [native tests](validation/host/tests/recovery/dynamics.rs) also cover Clamp at zero, a nonzero contribution that rounds to zero in float storage, and a loud return after silence. To check clipping, keep Drive at +12 dB and send 1,024 zeros, ten samples at 0.125, 25 at 1 and one at 0.25. The last output must stay near 0.588207. A zero detector contribution during clipping must not restart the gain.

## DeRez filter and capture histories

At 44.1 kHz, start with normalized controls of 1, 1, 0, 1 for DeRez4 and 1, 1, 0, 1, 0, 1 for DeRez5. Activate one stage as shown below. Send 1,024 frames at 0.125 on the left and −0.0625 on the right. Keep the right input constant and send zeros on the left. Switch the stage out for 1,023 frames and back in for one frame. Repeat for eight cycles, then leave it active for 512 frames. Measure the left peak in those last 512 frames.

| Active controls | Bypass | Previous DeRez4 peak | Previous DeRez5 peak |
| --- | --- | ---: | ---: |
| Bright at 0 | Bright at 1 | 0.050520 | 0.089155 |
| Bassis at 0.5 | Bassis at 0 | 0.193074 | 0.096537 |
| DownRez at 0.25 or Derez at 0.25 with Trim at 0 | DownRez at 0 or Derez and Trim at 1 | 0.126953 | 0.125000 |

The six double-precision peaks are now below 1.1e−7. The [raw kernel checks](validation/src/checks.rs) also require the earlier signal to remain after one and two cycles. The [native tests](validation/host/tests/recovery/de_rez.rs) use −0.125 on the right and compare that channel with a separate render at 44.1 and 192 kHz.

- To check the **held input**, send two samples at 0.5 with DownRez at 1. Lower it to 0.01 and send zeros for 4,096 frames. After 128 frames at Bright 0 the output reaches 0.599376. Briefly enabling Bright once every 1,024 frames must preserve that level while the clock continues to supply the held sample.
- To check the **capture interval**, start DeRez5 with a single 0.5 at Derez 0.25 and Trim 0. Bypass reduction between one-frame returns at Derez 0.875 and Trim 1. After eight cycles and a final 1,023-frame gap, send 0.25, 0.125 and 0. The previous first output was 0.264706. The first three outputs are now 0, 0.25 and 0.125 within 1e−6.

In separate VST3 renders, 1,728 fixed-setting comparisons matched the previous build at both precisions. Automation with 1 to 2,048 frames between changes gave identical samples across 336 comparisons when split into blocks of at most 37 frames. With both inputs active, levels down to 1e−20 and up to 12.5 also matched the previous build.

## Tape and console histories

### Bias and head resonance

Test ToTape7, ToTape8, ToTape9 and their three mono variants. Use these normalized controls in order.

| Processors | Controls with Bias centered and HeadBmp off |
| --- | --- |
| ToTape7 and Mono | 0, 1, 0.5, 0, 0.5, 0.5, 0, 0, 0, 0.5 |
| ToTape8, ToTape9 and Mono | 0.5, 0.5, 0.5, 0, 0.5, 0.5, 0, 0, 0.5 |

In separate runs, set Bias to 0 or HeadBmp to 1. At 44.1 kHz feed 1,024 samples of a 110 Hz sine at 0.125 peak, starting at zero. Send zeros for 64 cycles of 1,024 frames at the table setting and one frame with the stage active. Keep the stage active for another 4,096 silent frames and measure the peak across that interval.

In ToTape7 at double precision the previous peaks were 0.051515 for Bias and 0.057899 for HeadBmp. The latter arrived 186 frames into the measurement. Both are now below 0.00000034. The [kernel tests](validation/src/checks/tape.rs) repeat this with the right input at −0.125 and check that a single short change preserves the original response.

The [AU and VST3 checks](validation/host/tests/recovery/history.rs) start with a constant 0.125 on the left and −0.125 on the right at 44.1 and 192 kHz. Keep the right input unchanged. Send zeros on the left or keep both inputs active and set TapeDrv or Input to zero. Compare the right side against a separate render with a different left input.

[Deck tests](dsp/src/tape/deck.rs) check both sides of the 2,048-frame bypass boundary. The hold applies to the idle stage. The separate magnetic decay in ToTape9 continues. Splitting 1,024-frame gaps into four blocks gave identical output. Repeated short changes with continuous input of 1e−12, 0.25 or 1.75 also matched the previous build.

### Rate-dependent averages

Use the [direct Rust checks](validation/src/checks/tape.rs) to change the rate without resetting. Feed opposite constants of ±0.125 for 1,024 frames at 192 kHz, then 65,536 zeros at 44.1 kHz. Return to 192 kHz and measure the next 1,024 samples. The table gives the left peak in double precision. Use defaults except for normalized Trim and More at 0.5 in the preamps and channels, and Tilt at 1 with Flutter and HeadBmp off in ToTape9 and Mono.

| Processor | Previous peak | Current peak |
| --- | ---: | ---: |
| TapeHack2 | 0.022848 | < 1e−7 |
| ToTape9 and ToTape9Mono | 0.024770 | < 1e−7 |
| ConsoleHPre and ConsoleX2Pre | 0.279504 | < 3e−7 |
| ConsoleHChannel and ConsoleX2Channel | 0.299728 | < 3e−7 |
| ConsoleHBuss and ConsoleX2Buss | 0.033552 | < 1e−7 |

The old averages added a four-sample stage at 88.2 kHz and an eight-sample stage at 176.4 kHz. The previous history fix extended the last input when a longer window switched on. Its 20,736 fixed-setting VST3 renders matched the build before that fix. In 0.2.0 the [averages](dsp/src/delay/interval.rs) use a single continuous recording. The lag between the two samples and the timing of the transient detector both follow the 44.1 kHz design. Repeat the kernel test at 192 → 96 → 192 and 96 → 44.1 → 96 kHz in both precisions. AU and VST3 require reinitialization for a rate change.

### Console, crossover and resonance timing

For the [neighboring-rate tests](validation/host/tests/native/rates.rs), sum five sines at 50, 230, 1,290, 5,070 and 11,030 Hz. On the left use 0.07 peak per tone and advance the starting phase by 0.917 radians per successive tone. On the right use 0.062 peak and −0.817 radians. Render 300 ms, measure the last 100 ms and subtract the input level in dB. Repeat one hertz below and at each former change of spacing in both precisions. At 88,199 and 88,200 Hz Hype and the Console8 inputs now follow the same curvature curve. An impulse train, cubic sequence and linear ramp also test all fractional taps across history wrap.

At each of the six standard rates, start fresh with every continuous parameter at 0.68 and Dry/Wet fully up. Repeat with 0.32 and with the defaults. Keep menus at their factory positions. The table gives the widest left-channel level span over the three settings for each version.

| Processor | Before | After | Cause |
| --- | ---: | ---: | --- |
| ResEQ | 16.204 dB | 0.024 dB | Tap times followed host samples while gain decreased with rate. |
| ResEQ2 | 2.679 dB | 0.006 dB | The filter switched between integer groups of taps. |
| Pear | 1.314 dB | 0.001 dB | The bit shift changed at a rate boundary. |
| Pear2 | 1.105 dB | 0.027 dB | The cutoff moved with host rate. |
| SubTight | 15.512 dB | 0.033 dB | Rate changed the input trim while the feedback timing remained fixed. |

The [tap reader](dsp/src/delay/grid.rs) uses cubic interpolation without changing the direct path or adding host latency. The [Pear crossover](dsp/src/pear.rs) retunes both state variables. The [bass stage](dsp/src/bass.rs) solves the nonlinear feedback at the new rate. The [comparison code](validation/reference.hpp) stores full histories and iterates the bass feedback independently. These tests check time and level. They do not require identical waveforms across rates for nonlinear processing or filters near Nyquist.

## Feedback and detector recovery

Run these stress tests offline. The [native feedback checks](validation/host/tests/recovery/feedback.rs) and [detector checks](validation/host/tests/recovery/history.rs) compare single-precision AU and VST3 output and test double-precision VST3 separately.

### ShortBuss

At 44.1 kHz, feed one second of a 220 Hz sine at 0.9 peak, starting at zero, with opposite polarities and both normalized controls at 1. The previous left peak was 7.975646 and 9,024 left samples reversed polarity. The current peak is 1.371387 with no reversals. A peak above one is expected. At 0.75 input, the entire first second still matches the previous double output, peaking at 0.998133.

The [curve](plugins/short_buss/src/lib.rs) adds 2x²s to input x using stored asymmetry s. At positive drive the slope on one side reaches zero when |2xs| reaches 0.5. Continuing the two tangents there prevents the quadratic from folding back and feeding a larger correction into itself. Reverse drive keeps the original response up to |2xs| = 1. A short transition around center joins the two curves. The next stored coefficient cannot invert the same input level.

For reverse drive, alternate +34 and −34 once every 2,048 frames. Repeat 64 times. The magnitude of each output stays within twice its input. The raw tests also check a large opposite-polarity sample, the largest finite Float32 value, the two neighboring control values around center and the original transfer on a zero-mean asymmetric waveform.

After the 0.75 sine, center ShortBs and send 65,536 zeros. A stereo sample at 0.25 previously returned 0.274752 on the left and 0.225248 on the right. Both now return 0.25. In 2,016 fixed-setting comparisons across six rates and both VST3 precisions, the only 24 changes were at full positive drive with alternating ±1.25 input and nonzero mix. The 1,992 unchanged renders include 480 with peaks above unity.

### Linked console compressors

At 44.1 kHz, set Thresh to 0.25 and feed only the left channel. For ConsoleHBuss and ConsoleX2Buss use 4,096 frames at 0.75. For ConsoleX2Channel set Attack to 0.875 and use 16,384 frames at 0.25. Set Thresh to 1 and send zeros. Restore Thresh to 0.25 and send 0.01 on the right. Compare with an otherwise identical run that starts with zeros.

After 2,047 bypassed frames the previous gain reduction is still present. After 2,048 frames the first right sample matches the silent lead-in at 0.012296 on the buses and 0.040089 on the channel. Previously the right side stayed below 0.001 for 25 frames on the buses and 4,366 frames on the channel.

Repeat 64 cycles of 1,023 silent frames at Thresh 1 and one silent frame at 0.25. ConsoleX2Channel previously kept the right output below 0.001 for another 4,302 frames. The [linked counter](dsp/src/stages.rs) recognizes simultaneous silence on both inputs even when a short activation interrupts the bypass. The [processor tests](validation/src/checks.rs) exercise both precisions before host output conversion.

### PurestSquish

Set all four controls to 1. Feed six left samples at 0.25 with zeros on the right. Lower BassBlm to zero and send 65,536 silent frames. Restore the control and feed 0.01 to both sides. At 44.1 kHz the previous left output was 0.000884 against 0.162549 on the right, a difference of 45.29 dB. Both now return 0.162549. At 192 kHz the two sides agree within 3% at BassBlm settings of 0, 0.067 and 0.1.

The [five detector histories](plugins/purest_squish/src/lib.rs) update in two groups on two- and three-frame cycles. Only the two estimates used on the current frame respond to a falling cutoff below about 2 Hz. At 44.1 kHz, alternate BassBlm between 0.29 and 0.30 each frame with Squish at 0.5 and Output and Dry/Wet at 1. A one-second 20 Hz sine at 0.25 peak gives the original RMS of 0.308040 over its last half. An earlier trial reduced it to 0.201950.

The three console processors and PurestSquish also matched the previous VST3 output in 5,472 fixed-setting renders in both precisions at six rates from 44.1 to 192 kHz.

## Brief changes in the number of active stages

The [offline renders](validation/host/tests/recovery/history.rs) compare single-precision AU and VST3 and repeat the test in double-precision VST3 at 44.1 and 192 kHz. The [processor checks](validation/src/checks.rs) read the output before host conversion.

### Creature

At maximum Drive, Depth and Inv/Wet, feed 1,024 samples at 0.125 on the left. Keep the right input at −0.125 throughout. Send zeros on the left while repeating 1,024 frames at minimum Depth and one frame at maximum. Leave Depth at maximum and measure the next 1,024 samples. The earlier build could return a peak of 0.997188 after 64 cycles.

An intermediate build passed that long test. At 192 kHz after just six cycles, the first output was below 1e−10 but the following block still peaked at 0.997188. A tiny value in an early stage can grow through the remaining stages. After the first 2,048 quiet frames, [Creature](plugins/creature/src/lib.rs) clears only the skipped stages on that side. After 2, 3, 6 and 64 cycles, double-precision output on the left is zero. A single short change preserves the original tail.

### Filter, slew and delay histories

Use the normalized controls in the table at 44.1 kHz. Feed 8,191 samples at 0.125 and one at −0.25 on the left. Keep the right input at −0.125. With zeros on the left, lower the named control to zero for 2,047 frames and restore it for one. Repeat 16 times. Measure the next 2,048 samples at the original settings against a second render with zeros on the left from the start.

| Effect | Controls in order | Control changed | Previous peak difference | Current peak difference |
| --- | --- | --- | ---: | ---: |
| Pear | 0.3, 1, 1 | Poles | 0.125000 | < 1e−9 |
| Pear2 | 0.08, 0.5, 1, 1 | Poles | 0.125000 | < 1e−9 |
| AverMatrix | 1, 1, 1 | Depth | 0.124099 | < 1e−9 |
| GrooveWear | 1, 1 | Dry/Wet | 0.012977 | < 1e−9 |
| CrunchyGrooveWear | 1, 1 | Apply | 0.052002 | < 1e−9 |
| Disintegrate | 1, 1, 1, 0.75, 1 | Layers | 0.212083 | < 1e−9 |
| EverySlew | 0.84, 1, 0.16, 1 | Depth | 0.005784 | < 1e−9 |

Lowering the same controls to 0.34 also passes. The original right channel remains identical to the comparison throughout the native test. The short delay in Disintegrate clears once on the quiet side. Its other channel keeps the same write position. EverySlew retains its active sample hold at maximum Slew and zero Halo.

### Unchanged audio

Compared the eight effects and both reverbs using the shared Pear filter in 7,488 fixed-setting VST3 renders. Each render contained 8,192 stereo frames at one of six rates from 44.1 to 192 kHz. Both precisions matched the earlier build for offset impulses, two tones, overload followed by silence and a constant input of ±1e−12. Another 864 renders of the eight effects matched across brief changes in silence and repeated changes with continuous input from 1e−20 to 3 in magnitude.

## Reverb controls and retained audio

These tests run offline. The measurements use double-precision VST3 at 44.1 kHz unless stated otherwise. Controls are normalized. The [native tests](validation/host/tests/recovery/reverb.rs) compare AU and VST3 at single precision and repeat the checks at double precision in VST3.

### MV and MV2

Start with Depth 0.04, Bright 1, Regen 0, Output 1 and Dry/Wet 1. Send a single 0.5 impulse on the left. Use zeros on the right and for all subsequent input. Lower Depth to zero, then restore it and measure the next 4,096 frames.

| Time at zero Depth | Previous peak | Current peak |
| --- | ---: | ---: |
| 31 or 2,047 frames | 0.367806 | 0.367806 |
| 2,048 or 131,072 frames | 0.367806 | 0 |
| 64 intervals of 127 frames with one active frame after each | 0.367806 | 0 |

A continuously bypassed delay expires after 2,048 missed updates. With shorter gaps, [the cascade](dsp/src/reverb/mv.rs) counts missed updates in groups of 2,048 and retains writes from the current group. A recent right impulse survives while an older left impulse disappears. In MV2 at 192 kHz the delay advances once every four host frames. [Check the boundary](validation/host/tests/recovery/feedback.rs) with 8,191 and 8,192 host frames. With Regen 1 during the entire test, the original input can still circulate. At 44.1 kHz after 131,072 frames at zero Depth its return peaked at 0.003587.

For a separate damping test, change the starting Depth to 0.08 and Bright to zero. Keep Depth fixed. Raise Bright to 1 for 131,072 frames and return it to zero. The first sample previously measured 0.059964. The peak now stays below 1e−7. A shorter test reopens the damper while the delay still holds the impulse and verifies the echo arrives on time.

### PocketVerbs

Use Size 0, Gating 0 and Dry/Wet 1. Send a left impulse of 0.5 in Room, then two zeros in Chamber and 65,536 zeros in Room. Switch to Zarathu and measure the next 16,384 frames. The left peak fell from 0.00103012 at index 10,760 to 0.000000144. The [processor test](plugins/pocket_verbs/src/lib.rs) checks all six modes. The C++ comparison sends 0.5 on the left and −0.25 on the right at 88.2 kHz with 32,768 zeros in Room after Chamber and 12,288 in Zarathu.

### kRockstar2

Set Feedback to zero, Position to 0.75 and both Distance and Dry/Wet to 1. Send 0.25 on the left for the first half of the input and 0.125 for the second, with −0.125 on the right throughout. Send zeros with Distance at zero for 135,168 frames. Restore Distance and measure the left peak over 8,192 frames.

| Rate | Rate Reduction | Input frames | Before the original recovery fix | Previous build | 0.2.0 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 44.1 kHz | 1 | 2,048 | 0.04665563 | 0.00000184 | 0.000000006 |
| 44.1 kHz | 0.5 | 32,768 | 0.05843975 | 0.00000085 | 0.000000007 |
| 192 kHz | 0.5 | 32,768 | 0.03251242 | 0.00000241 | 0.000008944 |

The [two filter banks](plugins/k_rockstar2/src/lib.rs) run at different rates. Version 0.2.0 continuously updates both cascades and blends adjacent outputs. Even the deepest pole follows the current signal. At 192 kHz with Rate Reduction 0.5, replace the gap with 128 silent frames at Distance 0, then alternate 2,047 frames at zero with a single frame at 1 for 64 cycles. The left peak in the next 16,384 frames was 0.01713338 before the original recovery fix, 0.00000241 in the previous implementation and 0.000010136 on the new room clock. At this rate the test leaves 0.68 seconds for the room to decay.

### First use and fixed settings

With Rate Reduction 0.5 at 44.1 kHz, the [first distance change](validation/host/tests/recovery/reverb.rs) peaked at 0.077937 in an intermediate build that miscounted inactive frames and 0.104267 after that fix. In 0.2.0 the filter banks stay live and the Position setting takes effect immediately at startup. After a single far frame and 2,047 near frames, four far blocks of 1,024 frames peak at 0.066492011, 0.142111645, 0.193505356 and 0.215743314. Both precisions agree with the corrected C++ replay to within 1e−7. In MV and MV2, putting 1,024 zero frames before the first impulse changed the result after 25 intervals of 127 bypassed updates and one active update. Both starts now give 0.367806.

Before the 0.2.0 clock changes, all four plug-ins matched the preceding build in 4,512 fixed-setting VST3 renders of 8,192 stereo frames each. Use both precisions at 44.1, 48, 88.2, 96, 176.4 and 192 kHz. Include the defaults, each control endpoint, all six PocketVerbs modes, six depths with full regeneration and six paired DownRez and Distnce settings. Compare offset impulses, two tones, an overload followed by silence and constant ±1e−12.

## Alternating filters in EQ, CStrip and CStrip2

Run these tests offline at 44.1 kHz. The table gives absolute peaks over the 64 frames after the final control change in double-precision VST3. Use normalized controls with the other settings at their defaults.

In EQ and CStrip, enable one control from the table for 1,024 frames at 0.125 left and −0.125 right. Lower the inputs to 1e−5 and −1e−5. For 65,538 frames keep the control at its default except on every second or third frame as indicated. Then leave it enabled.

| Active setting | Period in frames | Before | After |
| --- | ---: | ---: | ---: |
| Lowpass 0 | 2 | 0.09302941 | 0.00001000 |
| Hipass 1 | 2 | 0.10013344 | <0.00000001 |
| Bass 1 | 2 | 0.06632969 | 0.00003129 |
| Bass 1 | 3 | 0.06932859 | 0.00003129 |

The [strip filters](dsp/src/strip.rs) alternate between two banks and cycle through three crossover phases. A short bypass could always skip the same phase. After 2,048 missed frames that phase takes its state from the most recently active one. The [native checks](validation/host/tests/recovery/filters.rs) repeat 8,192 cycles, compare against a quiet start, check a constant signal and compare a 64-frame return with 64 single frames.

- In CStrip set Compres and CompSpd to 1 and send 8,192 frames at ±0.25. Reduce the input to ±0.00125. Repeat one frame with Compres at 0 and one at 1 for 8,192 pairs. At Compres 1 the first two left outputs used to alternate between 0.00071786 and 0.00136588. [Both now give 0.00136588](validation/host/tests/recovery/dynamics.rs).
- In CStrip2 start at Bass 1 and Compres 0.1 with 1,024 frames at ±0.125. At ±1e−5 alternate 1,024 frames at Compres 0 with two frames at Bass 0.5 and Compres 0.1. Repeat 64 times. Restoring both initial settings gave a peak of 0.06519150. It now gives 0.00003088. Compression advances the half-rate EQ bank even when the tone controls are flat.
- In either strip, send ±0.125 for 8,192 frames with Bass 1 and BassFrq 0. Keep sending the same samples. In [CStrip](plugins/c_strip/src/lib.rs) set Gate to 1. In [CStrip2](plugins/c_strip2/src/lib.rs) set HiCap to 1 and leave LowCap at 1. Repeat 1,024 frames at Bass 0.5 and one frame at Bass 1 for 64 cycles. At Bass 1 the peaks fell from 0.25567495 and 0.25267776 respectively to zero before dither. The silent channel of a closed gate now releases while the other side can stay open.

At fixed controls the three VST3s matched the previous build in 4,032 renders of 8,192 frames each, including peaks above 0 dBFS. Use both precisions at 44.1, 48, 88.2, 96, 176.4 and 192 kHz. Test the defaults, each individual endpoint and seven combinations of equal or alternating settings. Inputs include impulses, sines, a periodic overload followed by zeros and constant ±1e−12.

## Filter changes between visits

### Alternating samples

At 44.1 kHz send a 0.125 impulse on the left and −0.125 on the right, then 1e−20 and −1e−20 respectively. Compare two double-precision VST3 renders. Keep the controls steady in one. In the other, change them for the second frame only. Return to the initial settings for frame three. That frame goes to the filter that processed the impulse.

| Left output on frame three | Steady | One-frame edit before the fix |
| --- | ---: | ---: |
| BiquadOneHalf | 0.101623620 | 0.003347023 |
| Baxandall | 0.007711776 | 0.024262079 |
| Baxandall2 | 0.007731819 | 0.026638250 |
| Baxandall3 | 0 | 0.008394033 |
| DubPlate2 | −0.002633642 | 0.005579248 |

Use normalized BiquadOneHalf controls `[0, 0.75, 0.5, 1]` and switch to `[0.625, 0.5, 1, 1]`. For the three Baxandalls and DubPlate2 set Treble to minimum for the second frame and leave the other controls at their defaults. [Each phase](dsp/src/filters/classic.rs) now stores its own tuning. The [shelves](dsp/src/filters/baxandall.rs) remember each phase’s gain. Frame three now matches the steady column. The [native tests](validation/host/tests/recovery/filters.rs) vary the starting phase and use normalized Q of 0.75 for the first BiquadOneHalf setting.

### XRegion, ZRegion and ZRegion2

At 44.1 kHz send 128 frames of a 1 kHz cosine at amplitude 0.125 with the right channel inverted. Use normalized controls `[0.5, 0.5, 0.25, 1, 1]` in XRegion and `[0.1, 0.5, 0.25, 1, 1]` in ZRegion and ZRegion2. Continue with 1e−20 on the left and −1e−20 on the right. For one frame turn Nuke or Poles to zero. Compare Last at 0.25 and 0.75 during that frame only. Both give the same distance from First, so the one active band has identical gain and tuning. Restore all five controls for one frame, then process 127 more without moving them. ZRegion2 ramps to its targets over a block, so the one-frame return removes any difference in the intended control ramp.

| First left sample after reopening | Last unchanged | Last moved and restored before the fix |
| --- | ---: | ---: |
| XRegion | 0.700347035 | 0.000141146 |
| ZRegion | 0.312032446 | 0.071323942 |
| ZRegion2 | 0.312032446 | 0.071420017 |

A first attempt changed the XRegion result even with Last unchanged, to 0.685159546. The [revised calculation](dsp/src/filters/regions.rs) keeps the last active tuning and decay rate of each bypassed band while tracking the drive from the depth control. A new or expired band has no previous gain to carry forward. Test that case from reset with a single 0.125 impulse, First at 0.25 and depth at zero. Compare Last at 0.1875 and 0.3125, then set Last to 0.1875 and depth to one in both runs. The two tails now match in both tests at 44.1, 48, 96 and 192 kHz in AU and both VST3 precisions.

The [ZRegion2 processor regression](plugins/z_region2/src/lib.rs) checks the one-frame change on both sides of the expiry boundary too. Send constant 0.125 on the left and −0.125 on the right for 1, 2,047 or 2,048 frames with Poles at zero. Compare the output after restoring Poles from reset and after an initial 128 frames of the cosine. At fixed controls, 540 renders spanning 6,279,120 stereo frames matched the previous build exactly.

## Dynamics gain recovery and gate thresholds

Run the following tests offline. Measurements in the table use the double-precision Dynamics VST3 at 44.1 kHz. With normalized Comp, Speed, Gate and Dry/Wet set to `[1, 1, 0, 1]`, repeat 1,023 samples of 0.75 followed by one sample of −0.0002. Then send 65,536 zeros and measure the peak over 1,024 samples of 0.005.

| Repetitions | Before | After |
| ---: | ---: | ---: |
| 64 | 0.098509396 | 0.004999868 |
| 256 | 0.182634483 | 0.004999868 |
| 1,024 | 0.195398743 | 0.004999868 |

Each reversal updated the same alternating gain bank with the reciprocal of a depleted target. The input noise then kept selecting the other polarity throughout the zeros. [Dynamics and DynamicsMono](dsp/src/linked/classic.rs) now bound each stored gain at four and release the unused gain after 2,048 quiet frames. The [native regression](validation/host/tests/recovery/dynamics.rs) inverts the right input and checks both alternating banks against an unprimed processor. The [C++ reference](validation/src/reference.rs) runs the 64-repetition case at 48 kHz. A second test uses `[0, 0.5, 0, 1]` and 4,096 samples of 0.125 from reset. The entire signal used to be muted. The first output is now 0.12499998.

At 44.1 kHz the two versions of Dynamics matched the preceding build sample for sample in 3,240 renders. Each used 16,384 frames starting negative, both precisions, Gate at zero and Dry/Wet at one. Test sine, square, rising sawtooth and two 25% duty pulses, one alternating between −1 and 1 and the other between −1 and ⅓ before scaling. Use peak levels 0.044, 0.2 and 0.75 at 20, 55, 110, 440, 1,000 and 8,000 Hz. Set Comp and Speed independently to 0, 0.5 and 1. More asymmetric pulses can reach the new gain bound.

### Gate release and treble leakage

With Dynamics at `[0, 0.5, 0.5, 1]`, send 80 samples of −0.044, then one of 0.044. The magnitude stays above the opening threshold (0.04185) and below the retrigger threshold (0.04603). The old gate repeatedly closed and reopened. Repeat with signs reversed, then with a one-sample dip to magnitude 0.04 on the second frame. The [shared gate](dsp/src/gate.rs) lets the hold expire without closing on the steady input. A dip can still start a fade. CStrip at normalized Gate 0.59460354 and PointyGuitar and PunchyGuitar at 0.5 exercise the same transition.

A trial change passed the constant-level test but left the gate fading in and out on a quiet sine. At 44.1 kHz, send a 1 kHz sine of amplitude 0.044 starting one sample after a rising zero crossing. Discard 4,096 frames and measure the next 44,100. In Dynamics and CStrip the third harmonic went from −52.22 dB relative to the fundamental to −15.99 dB in that trial. Restoring the hold when the signal crosses the opening threshold during release brings it to −58.57 dB.

For [CStrip](plugins/c_strip/src/lib.rs), set Gate and Treble to maximum with other controls at their defaults. Send two frames of 0.125 left and −0.125 right at 44.1 kHz. The gate shut on the first frame, but the treble path saved its input. The second output was −0.219529 left and 0.219529 right. Both channels now give zero before dither, including when Treble moves from center to maximum on the second frame.

## Logical4 polarity and Ratio

Run these checks offline without monitoring. A compressor can produce a large sample from a small input when only one half of its detector has been active.

At 44.1 kHz set the five normalized controls to `[0.2, 0.4, 0.2, 0.5, 1]` (Threshold −12 dB, Ratio 3.4, Speed 4.96 ms, MakeupGn 0 dB, fully wet). Send −0.75 on both channels for 4,096 frames, 65,536 zeros, then 0.01 on both sides. The table shows the double-precision VST3 response before and after the change.

| Measurement | Before | After |
| --- | ---: | ---: |
| Peak in the gap | 7.631292 | 9.35e−8 |
| Third sample in the gap, left | 7.631292 | 2.9e−8 |
| Peak after the first 2,048 zeros | 0.247068 | 5.1e−8 |
| First new sample, left | 0.005905817 | 0.009999847 |

The [detectors](plugins/logical4/src/lib.rs) follow both polarities. Only the current sign normally updates the gain. A long signal of one sign can take the other target down to 0.000001. When even the tiny positive input noise selects it, the inverse square can reach a trillion. Bound the stored gain at four in the first two stages. In the third, Speed can multiply the incoming contribution by ten without speeding up the release. Allow eleven there to keep the overshoot measured with low-frequency pulses. The limits apply before the stereo link. They do not clamp the output.

In a separate [native test](validation/host/tests/recovery/dynamics.rs), set Threshold to 0 dB and normalized Ratio to 0.7. Send 0.75 for 4,096 frames. Switch Ratio to 0.4 for 1,023 zeros and back to 0.7 for one zero. Repeat 64 times. The first 0.01 probe changed from 0.00783939 to 0.00999968, matching the same test without the initial signal. Both alternating gain banks recover even though the stage processes just one frame each time. A continuous bypass of 2,048 frames retires a whole stage. During uninterrupted compression the opposite sign follows any remaining reduction after the initial hold.

For the [independent C++ check](validation/src/reference.rs), use the first sequence at 48 kHz and probe both alternating lanes. Compare ordinary audio separately. At 44.1 kHz the previous and revised kernels matched sample for sample in 2,304 renders. Each used 16,384 frames of a sine, square, saw or 25% duty pulse at amplitude 0.75. Test 20, 30, 55, 97, 1,000 and 8,000 Hz, Threshold and Speed at 0, 0.2, 0.5 and 1, Ratio at 0.4, 0.7 and 1, and both precisions. Peaks reached 6.5.

Two trials explain the gain limits. Flooring the reciprocal input at 0.5 changed 66 of 288 double-precision sine renders. Stopping the third gain at ten changed the 55 Hz pulse at minimum Speed, Threshold −12 dB and maximum Ratio. Raising the limit to forty let a signal alternating one positive sample with thirty negative ones reach 33.97 at amplitude 0.75, Threshold 0 dB and the same Speed and Ratio. At eleven this last test peaks at 9.23. Logical4 still applies gain and can exceed full scale.

The [supply test](plugins/logical4/src/lib.rs) changes the rate between kernel calls. At 192 kHz feed 0.75 on the left and −0.75 on the right for eight frames, then 1e−20 on both sides for two. Use normalized controls `[0.5, 0.4, 0.2, 0.5, 1]`. Switch to 44.1 kHz for 2,048 more frames at 1e−20. The supply window shrinks from ten frames to two, so the first eight inputs should no longer contribute.

Read the supply curve alone with input 0.75 and zero new demand. Its output used to be 0.683929, or 0.270287 when the first eight frames were ±256. Both now equal `sin(0.75)`, about 0.681639. At the full kernel output a 0.75 probe after the overload changed from 0.313649 to 0.607465. The compressor can still retain gain reduction.

## Filter histories and Limit automation

Keep these tests offline. The first case changes a plug-in control at a constant host rate. The other cases exercise callers of the Rust kernel that supply a different rate for the next block. Native hosts reconfigure an inactive plug-in as described below.

### Acceleration2

At 44.1 kHz set Dry/Wet to 1. Repeat two frames at Limit 0 and one at Limit 1 for 32 cycles. Use two 0.125 impulses at frames 0 and 95 with 1e−20 between them. On a second channel use a 0.125 sine at 1 kHz. Then hold Limit at 1 and feed 1e−20 to both channels for 1,024 frames. The [native regression](validation/host/tests/recovery/filters.rs) compares AU and VST3 at float precision and checks double VST3 as well.

| Double VST3 | Before | After |
| --- | ---: | ---: |
| Second impulse sample | −52.03077 | 0.01675 |
| Maximum magnitude during the sine | 21.86907 | 0.13111 |
| Peak following the sine | 58.35589 | 0.04996 |

The input can go straight to the output filter while the smoothing filter is still ringing. Translating the two delays whenever the cutoff changes prevents the second impulse from exposing an amplified residual. Previously a bound of 64 on the two delays kept the calculation finite but allowed a large burst. At a shorter detector spacing the signal history outside the new window is retired.

### Alternating sample rates

The [decay tests](validation/src/checks.rs) send a one-frame stereo impulse of 0.125, then 1e−20. The table shows the largest absolute sample in the final 96 of 192 pairs of blocks, measured before any host conversion. Each pair runs first at 44.1 kHz and then at 192 kHz unless noted.

| Effect | Frames per pair | Before | After |
| --- | ---: | ---: | ---: |
| Ultrasonic | 4, 1 | 8.27e179 | 1.16e−20 |
| Infrasonic | 512, 2048 | 8.52e77 | 5.30e−21 |
| Hypersonic | 4, 1 | 4.44e209 | 1.16e−20 |
| Console8ChannelIn, starting at 64 kHz | 2, 1 | 1.01e15 | 5.85e−7 |
| YLowpass, all controls at 1 | 4, 1 | 3.93e115 | 2.38e−83 |
| ZOutputStage, controls 0.1 and 1 | 1, 1 | 7.40e57 | 4.41e−5 |
| Srsly3, controls 0.5, 0.5, 1, 0.5, 0 and 1 | 1, 3 | 5.29e103 | 1.06e−20 |
| Focus, controls 0, 1, 0, 0 and 1 | 3, 9 | 1.57 | 1.00e−20 |
| PurestWarm2, both controls at zero | 4, 1 | 3.98 | 1.02e−20 |

[Coils2](plugins/coils2/src/lib.rs) needs a longer run. At one frame per rate, Saturate and Cheapness at zero and full wet, the difference filter overflowed during pair 575. A separate test alternates Cheapness between 1 and 0 at 44.1 kHz, then repeats the same move at 48 kHz. A trial that transferred the low-pass history on rate changes alone failed on the 973rd repetition. The current processor restarts that near-Nyquist stage on a rate change while carrying the 600 Hz band and the hysteresis. Over the second half of 8,192 frames the two tests peaked below 4.69e−15 and 5.55e−21 respectively. The regression also measures the two internal delays because saturation can conceal a growing filter state.

## Changing the sample rate and the reverb clock

Run these tests offline, with no connection to audio hardware. A plug-in sample rate change and an edit to a room’s internal processing rate exercise different paths.

### VST3 setup

The [VST3 setup contract](https://github.com/steinbergmedia/vst3_pluginterfaces/blob/master/vst/ivstaudioprocessor.h#L302-L305) requires an inactive component. The old adapter accepted a new rate, precision and block size on an active processor without rebuilding the signal path. This could leave a feedback filter using its old state with a new set of poles.

The [adapter test](vst3/src/processor.rs) attempts the change after activation and checks the original rate, precision and capacity. The [native verifier](validation/host/src/vst.rs) repeats the request during processing and after a stop. Both calls must fail. The intervening audio, latency and bypass must still match the original configuration. Deactivating the instance allows a new setup. Audio Units already reject a format change while initialized.

### Filter histories

To isolate the DSP, the [impulse tests](validation/src/checks.rs) call the kernels directly at alternating rates. A second test used signed VST3s with the old setup path available on both builds. This table gives the maximum absolute sample over the last 63 pairs of the 128-pair renders and the last 95 pairs of the 192-pair renders, all in double precision. Each pair starts at 44.1 kHz and ends at 192 kHz. Send a stereo 0.125 on the first frame and 1e−20 thereafter to keep the input guard out of the test.

| Processor | Frames per pair | Pairs | Before | After |
| --- | ---: | ---: | ---: | ---: |
| Console7Buss | 2, 1 | 128 | 2.72e55 | 1.24e−20 |
| Mackity | 2, 1 | 128 | 3.23e77 | 0.000247 |
| MackEQ | 2, 1 | 128 | 3.16e75 | 0.000660 |
| SmoothEQ3 | 2, 11 | 192 | 9.60e6 | 3.47e−8 |
| ConsoleHPre | 2, 11 | 192 | 16 | 3.47e−8 |

Use factory settings for the first three. For the last two set High, Mid and Bass or Low to 0, 1 and 0. The Rust tests also excite the lower crossover with 50 frames followed by 211. They check each precision before host conversion. No output limiter or gain correction is involved.

PurestConsole2Channel and PurestConsole2Buss bypass their 30 kHz filters at the lower rates. Send one stereo impulse at 0.125 at 96 kHz, then 65,536 frames at 44.1 kHz with both inputs at 1e−20. On returning to 96 kHz the first samples fell from 0.07717 and 0.09457 to below 1e−19.

With Big at 0 and Wet at 1, Reverb reached 3.6233 on digital silence over 3,072 repetitions of one frame at 44.1 kHz and three at 192 kHz. The peak stayed below 5.45e−8 at Big 0, 0.5 and 1 in both precisions. The [kernel regression](plugins/reverb/src/lib.rs) inserts empty callbacks too.

### Reverb histories

At full wet with Regen and Low Cut at zero, set kChamberAR’s Input and Delay to 1. At 64 kHz send a left impulse of 0.5 on frame zero, then switch after 64,000 frames. Run three seconds at 44.1 kHz. Over the first 22,000 frames back at 64 kHz the peak fell from 0.1071 to below 3.33e−11. The [predelay tests](plugins/k_chamber_ar/src/lib.rs) check that increasing the length still returns a valid echo from the shorter lap.

For kCathedral, ClearCoat and CloudCoat, compare two starts with the same number of room updates. At 96 kHz send a 0.5 impulse on the left at frame 1 and render 9,329, 1,355 and 5 frames respectively. At 44.1 kHz put the impulse at frame 0 and halve the frame counts, rounding down. Use a wet mix, the first Select setting and zero Sustain where available. Give both starts another 65,536 frames at 44.1 kHz. On the first frame at 96 kHz the absolute differences fell from 0.00414, 0.03108 and 0.06955 to below 1e−10. The [output average](dsp/src/reverb/render.rs) keeps the most recent direct sample.

### Internal clock changes

The [native room tests](validation/host/tests/recovery/reverb.rs) exercise the clock at a constant host rate. A separate VST3 render at 44.1 and 192 kHz put a 0.125 left impulse at index 4,096, inside the part of the predelay that a slower clock skips. Change the resolution at frame 4,120 to 0, 0.001, 0.01 or 0.1, then return to full resolution. Compare the next 65,536 frames with a run that omitted the impulse.

- Across eight rooms and both precisions, all 128 short pauses of 300 frames preserved the previous peaks and onset times.
- After 131,072 frames, residual peaks ranged from 0.000428 to 0.00436. All 128 differences now measure zero.
- At 44.1 kHz, put the impulse at frame 198 and lower resolution after 399 frames. Wait 2,001 or 18,009 frames. Give the room one full-resolution frame per 2,000 for 100 cycles. Peaks of 0.00186 to 0.00436 fell to zero in all 32 cases.

The [C++ comparison](validation/src/reference.rs) sends a second impulse at frame 135,193 after restoring full resolution. At full wet gain the first impulse should have decayed and the second should produce a measurable response. The corrected references peaked between 0.00074 and 0.0044 after reopening. Use 132.3 kHz for kPlate140 and kPlate240 and 48 kHz for the other six. Setting the slow control to 0.0001 reaches the minimum step without converting infinity to an integer in the upstream code. The native tests include zero.

A change exactly on a normal wrap must keep the completed lap. The [kCosmos regression](plugins/k_cosmos/src/lib.rs) moves Derez down for one frame on the wrap or immediately afterward. Both runs retained a peak of 0.003825. A [separate bass test](dsp/src/plate.rs) makes the same number of writes at two speeds and checks which bass samples remain in the buffer.

## Gain recovery and delay timing

The [dynamics](validation/host/tests/recovery/dynamics.rs), [filters](validation/host/tests/recovery/filters.rs), [history](validation/host/tests/recovery/history.rs) and [reverb](validation/host/tests/recovery/reverb.rs) tests run offline in the native plug-ins. These measurements use double-precision VST3 at 44.1 kHz. Controls are normalized. Keep overload tests disconnected from playback equipment.

| Plug-in | Measurement | Before | Now |
| --- | --- | ---: | ---: |
| Smooth | First 0.125 sample after turning Smooth from 1 to 0 for 32,768 frames | 0.00030847 | 0.125 |
| Smooth | Same test at 0.001 | 0.00064213 | 0.1250002 |
| Preponderant | Left and right output for identical 0.125 impulses after 8,192 silent frames | 0.102698 and 0.039100 | 0.11071976 and 0.11071974 |
| SubTight | Left output on the second return to Steep 0.5 | −0.025272 | −0.00000000246 |
| ADT | Output at frames 4,789 and 4,790 after a glide to maximum A Delay | −0.002499 and 0.130195 | 0 and 0.122660 |
| curve | Last magnitude of 65,536 alternating samples at ±0.03125 after a stereo impulse at 2 | 0.00024414 | 0.03125 |
| Recurve | Same probe after an impulse at 1.1 | 0.00024414 | 0.0625 |
| kCathedral | Peak of a 997 Hz probe after an impulse at 64 and 882,000 silent frames | 0.00064576 | 0.086191 |

- Feed Smooth 1,024 frames alternating between ±0.03125 with all three controls at 1. Use either silence or a steady 0.125 during the release. A [processor test](plugins/smooth/src/lib.rs) also checks a sustained slew with a zero gain target.
- Set Preponderant to 0.75, 0.25, 0.875, 0 and 1. The same impulse on a fresh instance gives 0.110811 on both sides. The small drift during the pause comes from the original pull toward a common gain.
- With SubTight at full Trim and Steep 0.5, feed the left channel 256 frames of an 80 Hz sine at 0.125 starting one sample past zero. Alternate 1,024 silent frames at Steep 0.49 with one at 0.5. Both builds give −0.067393 on the first return. The native test also keeps the right channel active.
- Start ADT at 1, 0.95, 1, 0, 0.5 and 0.5. After one frame switch A Delay to 1, wait 32,768 frames and send a 0.25 impulse. Both voices now match a fresh instance at the destination. In a separate test, moving from 0.9885033 to 0.9293715 after the same wait gave the first echo at frame 3,600 after a glide and 3,573 after a direct start. Both now arrive at 3,573.

The [shared detector](dsp/src/linked/curve.rs) preserves the ordinary hold. Recovery can start only if gain has reached 1/32 or lower. After 2,048 updates without further compression, gain eases toward the original maximum. New input interrupts recovery only if it reduces gain. The mono version has an independent detector in each channel.

For kCathedral use full wet gain and a 32,768-frame sine at 0.0625. A fresh instance also peaked at 0.086191. Releasing the output gain while the old tail was still audible caused a second swell in a trial build. The faster release now waits for 2,048 consecutive returns at or below 1/32768 before trim. Each channel waits independently. The [native test](validation/host/tests/recovery/reverb.rs) checks the tail and the response to the next signal on both channels.

A new source can keep the room ringing indefinitely. While either input exceeds 1/32768 in magnitude, the output detector can also recover slowly under the new material. After an impulse at 128 and only 8,192 silent frames, feed the same continuous sine. In the fourteenth second, left and right peaks rose from 0.000321 and 0.000806 to 0.04193 and 0.10863.

For kPlateA through kPlateD set the controls to 1, 0.5, 1, 0 and 1. Ramp both inputs from zero to −1.6 over 4,096 frames, hold for 4,096 more, send one sample at 6 and wait 100,000 silent frames. Peaks of the same sine rose from 0.00058–0.00177 to 0.07679–0.25170. The native test compares both channels against cold starts after 102,400 frames of silence.

A different signal exposes attenuation on just one side. Use the same plate controls or set kChamberAR to 1, 0, 0, 0 and 1. Record 8,192 frames of the wet response to a stereo impulse at 0.125 on frame 1, starting at frame 0. Reset the room. Read one side of the response backward. For each sample with magnitude at least 0.000001, feed its sign times the drive level into both inputs. Feed zero elsewhere. After the pause, measure the first 16,384 frames of a 997 Hz sine at 0.03125. These are left peaks when using the left response. The native tests repeat the check with the right response and 307,200 silent frames.

| Room | Drive | Silent frames | Before | Now |
| --- | ---: | ---: | ---: | ---: |
| kPlateA | 0.1875 | 300,000 | 0.000495 | 0.06531 |
| kPlateB | 0.25 | 300,000 | 0.000880 | 0.11900 |
| kPlateC | 0.0625 | 300,000 | 0.000282 | 0.03680 |
| kPlateD | 0.125 | 300,000 | 0.000611 | 0.07835 |
| kChamberAR | 0.03125 | 150,000 | 0.001187 | 0.16421 |

At five fixed or moving settings, six rates and both VST3 precisions, 31,638,552 stereo frames matched the previous build bit for bit across the eleven processors other than ADT and kChamberAR. The input included continuous sines and the output reached 5.07. Of 2,876,232 frames in ADT, 20,094 changed. The largest absolute difference in that comparison was below 9e-12.

For kChamberAR, set controls to 0.8, variable delay, 0.26, 0.15 and 1. Advance two sines by 0.081 and 0.1207 radians per frame. Test delays of 0, 0.25, 0.5 and 0.75, then automate the delay. All 11,504,928 frames matched at amplitudes 0.0625, 0.125, 0.25 and 0.5. At 1.07 the output gain reached the recovery range and 502,376 of 2,876,232 frames changed, with a maximum difference of 0.09624. At 2 the count rose to 1,105,404 and the maximum difference to 0.1048.

## Resonance, room size and silence

The [filter](validation/host/tests/recovery/filters.rs) and [reverb](validation/host/tests/recovery/reverb.rs) regressions run offline against both native formats. The figures below come from separate double-precision VST3 renders before and after the changes. Values are peak magnitudes unless specified. Settings are normalized and the rate is 44.1 kHz except where marked.

| Plug-in | Probe | Before | Now |
| --- | --- | ---: | ---: |
| Biquad2 | Silence with Type 0.6, Q, Output and Inv/Wet at 1. Repeat seven frames at maximum Freq and 137 at minimum for 4,096 cycles. | 1 | below 0.00000014 |
| Biquad2 | 192 kHz, 0.125 impulse on the right after 159,999 silent frames. At minimum Freq and maximum Q, change Notch to Bandpass for 220,000 silent frames. | 1 | below 0.0000054 |
| kGuitarHall | Silence at maximum Regen and Wetness, minimum Top dB and Predlay. Start with DeRez 0.19 for one frame. Repeat four frames at 1 and six at 0.19 for 32,768 cycles. | 0.884 | below 0.000000074 |
| kCathedral3 | Same DeRez sequence | 0.975 | below 0.000000106 |
| kPlate140 | Return after reversing polarity and raising Regen to maximum, as described below | 0.976 | 0.03691 |
| kPlate240 | Same test | 0.954 | 0.00223 |
| NonlinearSpace | Last right sample after 4,096 frames alternating ±0.125 in opposite channels followed by 36,864 silent frames with Treble down | −0.09756 | 0 |
| NonlinearSpace | Left impulse at frame 2 with SmpRate at 96K, 73,200 silent frames at 16K and 8,192 frames back at 96K | 0.02102 | 0 |

The original Biquad2 sweep first exceeded 0.99 on cycle 1,927. A separate test checked all 16 Type transitions at 44.1 and 192 kHz in both VST3 precisions. At fixed settings, 22,062,384 stereo frames matched the earlier VST3 bit for bit across four types, five Freq and Q pairs and six rates. The fixed cases stop at Freq 0.94. At the very top of the range Highpass and Notch now retain one averaging tap.

For the two plates, feed −0.1 on the left and +0.1 on the right for 63,999 frames at zero Regen. Raise Regen to maximum, reverse the signs and use 0.25 for 16,000 frames. Feed silence for 180,224 frames and measure the next 65,536. Set Input, DeRez and Wetness to 1 and Predlay to zero throughout. The bias can now decay at maximum Regen. Real reflections remain.

For all six plates, subtract a render of silence from a unit impulse at minimum predelay. Set the second control to zero and all remaining controls to 1. Wait 131,072 silent frames and measure the next 36,864 at maximum predelay. Peaks ranged from 0.000653 to 0.008924 before the change. All six now stay below 0.00000021. A short pause of 300 frames preserved the impulse response in every plate, with peaks above 0.0098.

In the NonlinearSpace size test the remaining controls were 0, 0.5, 1, 0.5 and 1. A short visit of 300 frames to the smaller room retained a peak of 0.01667. The [processor test](plugins/nonlinear_space/src/lib.rs) compares the packed history masks with independent timestamps.

With fully wet silence and Regen at maximum, CreamCoat and CrunchCoat previously averaged −0.0000341 and −0.0000668 on the right over the last 16,384 of 1,048,576 frames. After the same silence, turning Livenes down in NonlinearSpace gave a peak of 0.0000507 in the next 8,192 frames. All three tests now give zero. A 0.125 impulse still starts a sustained return.

Two fixed-setting comparisons matched the previous build bit for bit in both VST3 precisions. The halls, six plates and NonlinearSpace matched for 34,562,916 stereo frames, with peaks up to 2.26. A second run across CreamCoat, CrunchCoat and NonlinearSpace matched for 17,946,144 frames, with peaks up to 2.48.

## Overload recovery and quiet channels

The offline [feedback](validation/host/tests/recovery/feedback.rs), [room](validation/host/tests/recovery/reverb.rs) and [quantizer](validation/host/tests/recovery/quantization.rs) tests check the native formats separately from the raw processors. All stress signals stay in memory. Here are measurements from separate 44.1 kHz VST3 renders. Control values are normalized. Channel5 uses float, the others use double.

| Plug-in | Probe | Before | Now |
| --- | --- | ---: | ---: |
| BrightAmbience2 | Peak over 32,768 silent frames, alternating Length between 0.185 and 0 each frame at full feedback | 2.823 | 0 |
| BrightAmbience3 | Peak after a 0.25 impulse and one second at zero Feedback, then 49 seconds at maximum | 1.635 | 0 |
| Infinity | Peak on silence with Damping alternating every three frames for 524,289 frames | 0.121 | below 0.000000046 |
| Infinity2 | Same Damping pattern over 65,538 frames | 1.567 | below 0.000000043 |
| Infinity2 | Peak after 15,840 frames in the smallest room, then returning to full Size with Feedback off | 0.0458 | below 0.000000035 |
| ADT | Peak on silence after moving Headrm from 0.00000001 to 1 after 64 frames | 1.287 | 0 |
| Echojam | Mean of the last 131,072 of 1,048,576 silent frames at full Regen | −0.00000315 | 0 |
| Console5Channel and Console5DarkCh | Left after 32,768 frames at +4 and 65,536 silent frames | 0.850 | below 0.00000003 in magnitude |
| Console5Buss | Same test | −0.00114 | below 0.00000003 in magnitude |
| Channel5 | Left after 65,536 frames of alternating pairs at ±1 and 65,536 frames muted | −0.000665 | 0 |
| Dark and Beam | Peak in the last 1,024 of 65,536 frames after one 0.125 sample at DeRez 0.75 | 0.125 | 0 |
| Monitoring3 | Peak near the end of 65,536 silent frames after a single 512 sample in Out24 | 255.998 | 0 |
| Monitoring3 | First silent sample after switching from Out24 to Out16 after 196,608 frames of a 7,350 Hz cosine at 1/32 scale | −0.99997 | 0 |
| Righteous4 | First sample after returning to 16 bits after clipping and 65,536 silent frames at 32 bits | 0.6773 | 0 |

At 192 kHz, a 0.25 impulse at frame three with BrightAmbience3 Start at 0.03125 and Length at 0.185 left a residual after one second with Feedback off. Raising Feedback to maximum then gave a peak of 1.49 over 13 seconds. Both that case and a 44.1 kHz change of Start from 1 to 0.006 now give zero in double precision. The single-precision peaks were below 0.000000055. With Feedback up from the start, a 0.000001 impulse could still sustain a drone.

At maximum feedback BrightAmbience2 still passed a 0.000001 impulse through the same Length moves, with a peak of 0.000000263. The [DitherFloat test](plugins/dither_float/src/lib.rs) uses a positive draw that pushed the step just below the largest float to infinity. The host used to replace that sample with silence. It now receives the largest finite float.

The three Console5 processors matched the previous build bit for bit on 27,608,544 stereo frames of continuous audio with input peaks up to 3.9. Channel5 intentionally changes float rounding. Its [residual test](plugins/channel5/src/lib.rs) checks that the error stays within one rounding step.

### Moving a room

For the Damping tests, start at 1, alternate with 0, set Size to zero and turn Filter and Dry/Wet fully up. Infinity2 has Allpass off and Feedback at maximum. A 0.000001 impulse in Infinity2 gave a peak of 0.000000109 after the fix. For the Size test, place a unit impulse in the last of 48 frames at full Size. A separate test with an 80-frame opening and only 40 frames in the small room preserved the recent echo with a peak of 0.379686.

Both processors matched the previous VST3 builds bit for bit on 6,881,520 stereo frames at fixed Size and Damping, including peaks up to 2.27. During automation, another 18,405,696 frames matched a version that tracks delay history on every sample. Both comparisons cover six rates and both precisions.

### Quantizer error

At 44.1 kHz, Monitoring3 can round the same phase of a six-sample waveform up on every cycle. Over 262,144 frames of the cosine above, the peak error fell from 43,690 steps to 17 in Out24 and from 256 to 17 in Out16. The [raw tests](dsp/src/quantize.rs) check the old two-accumulator formula inside that range. The bound applies to the correction. The audio can exceed full scale.

In a 12,582,912-frame comparison across 44.1, 96 and 192 kHz at both word lengths, a 997 Hz sine, a two-tone signal and noise within five steps matched the earlier build exactly. White noise and some fades changed when the correction reached its bound.

After 24,576 frames of the same cosine pattern at 192 kHz, switching from Out24 to MonoRat or MonoLat produced 221 nonzero samples on the unused speaker in Monitoring3 and 38 in Monitoring2. Both now return zero there. Across all 17 modes of each Monitoring edition at 44.1, 48, 88.2, 96, 176.4 and 192 kHz, the last 8,192 frames of a 266,240-frame impulse response were zero in both VST3 precisions. The impulse pair was ±0.125.

In the three Mastering editions, nine silent frames in Bypass followed by a −0.125 impulse in Dark at maximum Drive left a one-step offset on the left channel. The [native test](validation/host/tests/recovery/quantization.rs) checks silence on both channels at 44.1 and 192 kHz after the attack.

At 16 bits and DeRez 0.75, noise from Drive on an empty track produced 65,529 nonzero samples in RawGlitters, 65,543 in RawTimbers and 7,768 in NotJustAnotherDither over 65,536 stereo frames. Some steps reached 0.125. All three now returned zero on that input and still passed an impulse.

## Feedback without a source

The [offline tests](validation/host/tests/recovery/feedback.rs) compare the AU and VST3 float outputs sample by sample. They also render the VST3 at double precision. The table shows measured peaks in the last second of separate 44.1 kHz double-precision renders. All three tests start with digital silence and only return the wet signal.

| Plug-in | Controls | Elapsed | Before | Now |
| --- | --- | ---: | ---: | ---: |
| PitchDelay | Time and Regen 1, Freq and Pitch 0.5, Reso 0 | 5 s | 0.61169 | 0 |
| BrightAmbience3 | Start 0.006, Length 0.326, Feedback 1 | 10 s | 1.63237 | 0 |
| MV and MV2 | Depth 0, Bright 0.5, Regen and Output 1 | 10 s | 0.005296 | 0 |

The record path now ignores the input noise guard even while feedback is down. The dry branch and final dither still use the same seeds. With a single left input sample of 0.000001, BrightAmbience3 still reached a peak of 1.6258 in the tenth second. PitchDelay regenerated on the left while the right stayed at zero. In continuous-input comparisons, these four effects and TapeDelay2 matched the previous build bit for bit over 46,014,240 stereo frames. The comparison used six rates, both VST3 precisions, changing settings and peaks up to 5.69.

The [filter test](dsp/src/biquad.rs) and [MV stage test](dsp/src/reverb/mv.rs) check the end of a decay after removing the guard. Both filter residuals must be small before they reset together. The stage test follows a single impulse for 1,100 echoes.

## Quiet channels and short returns

The [native history tests](validation/host/tests/recovery/history.rs) let automation bring a stage back briefly between 1,024-frame gaps. At 44.1 kHz the first return of ConsoleHPre’s Low band still peaks at 0.09338. After 64 returns, it fell from 0.03392 to below 0.0000001. ConsoleX2Pre’s Bass band went from 0.22343 to below 0.0000001 at the same point. At 96 kHz a 0.5 probe with More enabled used to return a sample near ±0.808 from the earlier input. Reversing the polarity of that input now leaves the probe within 0.00001 of a silent lead-in.

The same tests keep one channel active through a pause on the other. Eight preamps have to preserve the first short tail and clear the residual signal by the 16th return. Air2 and Energy2 get one detector update at a time across four sample rates. For each of the 44 combinations of band and rate, all eight returns must stay quiet. In both tests the live channel has to match a separate instance sample for sample.

## Grain length and linked gain

At 44.1 kHz [PitchNasty](validation/host/tests/recovery/automation.rs) gets 512 frames at ±0.25 with Grind at zero, then 65,538 silent frames at maximum Grind. Opening the longest grain previously returned 0.234375 on the first sample. The peak now stays below 0.000000051. A [processor test](plugins/pitch_nasty/src/lib.rs) also raises the rate from 44.1 to 192 kHz after 2,048 silent frames. Only new samples can extend the available history.

The [Overheads test](validation/host/tests/recovery/dynamics.rs) starts at maximum Compr. After turning it to zero and waiting 65,536 frames, a ±0.125 probe now comes back at full level instead of 0.002085. At Compr 0.05, a ±0.00125 probe after the pause rose from 0.00004038 to 0.00125031, matching a fresh instance. The [processor test](plugins/overheads/src/lib.rs) keeps the gain down while one side is still active.

## Feedback and gain recovery near silence

The [PitchNasty test](plugins/pitch_nasty/src/lib.rs) starts the shortest grain with silence at 44.1 kHz. With Feedbck at maximum the last block of a 65,536-frame pause used to peak at 0.00019044. The double-precision wet signal now stays at zero. Feedback still sustains a nonzero input signal. The [Overheads test](plugins/overheads/src/lib.rs) holds one channel at a single 24-bit step and checks that the linked gain stays down. With both channels below that level the detector starts to release on frame 2,049. The audio still passes.

At full Voicing in [Aura](plugins/aura/src/lib.rs), a steady input of `2^-30` during a 65,536-frame pause kept an earlier 0.25 impulse ringing. Returning from dry to wet gave a peak of 0.00519444. The peak is now below 0.000000001. Returning from 1% wet gave 0.00474238 and now stays below 0.00000019. In separate VST3 renders at six rates and both precisions, the three plug-ins matched their previous builds bit for bit across 27,608,544 stereo frames. These used fixed Aura settings and continuous signals under automation for PitchNasty and Overheads, including peaks above full scale.

## First sweep and long-running clocks

The [automation tests](validation/host/tests/recovery/automation.rs) check AutoPan at five rates of modulation. At the default settings with a constant 0.25 input and a 44.1 kHz sample rate, the largest jump between samples at startup fell from 0.04697 to less than 0.000000054.

For Slew4, a signal alternating between ±0.125 cancels at Compres 0.375. A separate double-precision VST3 render at 44.1 kHz reached frame 619,315,201, where the previous build produced a spike of −0.12356. The updated build stayed at zero. The [clock test](dsp/src/slew.rs) checks each window against its own period for 10,080 steps. A second test holds a constant input until the curvature detector reaches zero.

## Aura feedback under automation

The [offline AU and VST3 test](validation/host/tests/recovery/filters.rs) switches Voicing between 1 for four frames and 0.5 for three at full wet. At 44.1 kHz with silent input, the previous double-precision build reached 173,931 by the end of cycle 129. With the fix, the peak stays below 0.000000054 over 513 cycles. A second case holds Voicing at 1 and alternates five wet frames with 57 dry frames. A third moves Voicing while fully dry. The [processor tests](plugins/aura/src/lib.rs) inspect the filter before mixing, since a dry output can hide a growing signal.

A 0.25 impulse followed by 65,536 silent frames at maximum Voicing and full dry used to return at 0.01798 when the mix went wet again. The peak is now below 0.00000008. A separate check keeps the other channel active. With five fixed settings and gaps shorter than 2,048 frames, 9,202,848 stereo frames across six rates and both VST3 precisions matched the previous build bit for bit.

## Compressor recovery and strip automation

The [native compressor tests](validation/host/tests/recovery/dynamics.rs) drive the two channels at −0.25 and +0.25, then play a quiet probe at ±0.00125. At 44.1 kHz the two ButterComp versions get 65,536 driven frames and 262,144 silent frames. The two channel strips get 8,192 and 16,384 with CompSpd at maximum. The table shows the magnitude of the first left sample in double precision.

| Plug-in | Fresh | After silence, before | After silence, now |
| --- | ---: | ---: | ---: |
| ButterComp | 0.00170491 | 0.00088441 | 0.00170491 |
| ButterComp2 | 0.00170491 | 0.00135091 | 0.00170488 |
| CStrip | 0.00149171 | 0.00073162 | 0.00149170 |
| CStrip2 | 0.00147679 | 0.00072430 | 0.00147679 |

Both channels and both alternating gain banks must return within 0.0000001 of a fresh instance. A separate overload at ±4 with a 32,768-frame pause checks that the detector still holds gain reduction when it should. The tests compare AU and VST3 float output sample for sample and exercise VST3 double precision. The [CStrip](plugins/c_strip/src/lib.rs) and [CStrip2](plugins/c_strip2/src/lib.rs) tests also check a closed gate and a slow LowCap tail directly in the processor.

The [filter test](validation/host/tests/native/idle_stages.rs) drives the strips and EQ for 1,024 frames and then alternates 1,024 bypassed frames with a one-frame return on silent input. Before the fix, reopening Bass for a full block on the 64th return produced a peak of 0.19414 in EQ and CStrip and 0.20973 in CStrip2. Across all 15 filter settings the last return now peaks below 0.0000003. The other channel, driven continuously, matches a separate instance exactly. The same sequence with the CStrip gate used to pass a 0.00125 probe below threshold after 16 returns. The gate now stays closed.

## Moving crossovers

The [offline crossover test](validation/host/tests/recovery/filters.rs) feeds a bipolar signal at ±0.125, switches all controls between opposite extremes and keeps switching after the source stops. The first 32 blocks vary from one to 1,024 frames. At 192 kHz the old SmoothEQ peaked at 314.59 while the input was active and still reached 105.38 after another 100 silent blocks. The corresponding peaks fell to 1.09 and below 0.000001. SmoothEQ2’s first 16 silent blocks peaked at 111.19 before the fix and 0.86 after it.

A separate case boosts Bass, then turns LMidF and BassF down together when the input stops. SmoothEQ2 previously held a DC offset of 1.0 with both controls at zero. At 0.015 the late peak still reached 0.97. Both now fall below 0.000001. The tests compare AU and VST3 float output and check VST3 double output separately. The two processor crates also check the tail directly, before host conversion. Across six rates and both precisions, 18,405,696 frames with fixed controls outside the near-DC region matched the previous build bit for bit.

## Brief filter returns

The [native test](validation/host/tests/native/idle_stages.rs) holds the right channel at −0.125, silences the left after 256 frames and reopens the filters one frame at a time. Each of the 64 gaps lasts 1,024 frames. The last return stays open for 1,024 frames. The table gives absolute left-channel peaks. The right channel matched a separate continuously driven instance sample for sample.

| Plug-in | Rate | Third return, after | Last return, before | Last return, after |
| --- | ---: | ---: | ---: | ---: |
| BiquadHiLo | 192 kHz | 0.033 | 0.058 | < 0.00000005 |
| SlewSonic | 44.1 kHz | 0.0040 | 0.055 | < 0.000003 |
| Channel9 | 48 kHz | 0.000013 | 0.00057 | < 0.00000004 |

A fixed decay rate would shorten the third return of BiquadHiLo by more than three orders of magnitude. Each section uses the slower pole at its last active cutoff. All 27,608,544 comparison frames with shorter gaps matched the previous build across six rates and both precisions.

The same test takes Poles to zero in one frame and holds it there for the remaining 1,023 frames of each gap. A full-block ramp spends most of the gap filtering and hides the problem. At 44.1 kHz the old final peaks were 0.0133 for ZBandpass2, 0.0017 for ZHighpass2, 0.0039 for ZLowpass2, 0.0044 for ZNotch2 and 0.823 for ZRegion2. All five now stay below 0.000000001. ZRegion2 also stays below 0.000002 at 192 kHz. Another 46,014,240 frames of fixed controls and automation with short gaps matched the previous build.

## Reverb filter bypass

The [room filter test](validation/host/tests/native/delay_history.rs) feeds kCathedral4 and kGuitarHall2 a steady signal at 0.25, raises Filter to maximum for 131,072 silent frames and then lowers it. With Regen at zero, the old peaks after reopening were 0.061 and 0.123. Even a one-frame return every 1,024 frames left peaks of 0.016 and 0.053. Both versions of the test now stay below 0.000001 in both precisions at 44.1 kHz.

[Filter tests](dsp/src/reverb/render.rs) cover the restart boundary at 2,048 reverb ticks and verify that a silent channel can release without changing the active channel. All 10,157,496 frames in the fixed-setting comparison matched the previous build.

## Timing and silence in the three SoftClocks

The [clock tests](validation/host/tests/native/clock.rs) start the three clocks at 120 BPM with the tone off until one frame before the two-second mark. The numbers below give the onset relative to that last quiet frame. The correct index is 1 in both precisions. Before the fix, rounding each period up and restarting it at zero lost the remainder on every pulse.

| Rate | Tuple 4 | Tuple 7 | Tuple 11 | Tuple 13 |
| --- | ---: | ---: | ---: | ---: |
| 44.1 kHz, before | 5 | 8 | 10 | 6 |
| 48 kHz, before | 5 | 6 | 9 | 6 |
| Both rates, after | 1 | 1 | 1 | 1 |

With accent depth at maximum, a one-frame visit to Count 4 before Count 0 left a pulse where a fresh instance was quiet. The old peaks were 0.176, 0.154 and 0.033 in version order. The renders now match the fresh instances exactly. A [separate test](dsp/src/clock.rs) follows the silent oscillator through both sides of its envelope until it stops, checking for subnormal samples and increments.

The [C++ clock cases](validation/src/reference.rs) run for 69,999 frames each. The old 4,463-frame inputs ended before the first downbeat at the default settings. At 240 BPM, Tuple 13 produces 13 pulses in the space of four quarter notes. All four fixed sample rates give fractional periods at that setting. At 44.1 kHz, the first difference from the unmodified reference appeared on frame 44,100 in all three clocks in both precisions.

Calculating only the current beat matched the corrected table over 50,521,896 frames at six rates. The [SoftClock3 tempo test](plugins/soft_clock3/src/lib.rs) checks the new calculation against the original for every integer BPM from 40 through 240.

In ten paired trials at 96 kHz, changing Tempo and Count on every block took SoftClock3 42% less time at one frame and 26% less at 32 frames. With fixed controls and 512 frames, SoftClock and SoftClock2 took about 6% and 5% more time than the drifting versions. SoftClock3 stayed within 1%. These are local medians averaged over the two precisions.

## Ultralight predelay

At 48 kHz the [predelay regression](validation/host/tests/native/delay_history.rs) plays one left impulse, closes Predlay for 65,536 frames, then opens it fully. Against an unstruck instance the old peaks were about 0.125, 0.422 and 0.110 in version order. The new renders matched the unstruck control in both precisions. All 11,594,880 frames at fixed settings matched the previous build.

The all-pass sections keep their special read behind the cursor on a shrink. The [tap test](dsp/src/reverb/history.rs) compares every position with a model that clears expired samples. The [zero-length test](dsp/src/reverb/ultralight.rs) covers a separate Rust API panic. A line with a maximum of zero now passes through the input before and after reset. The plug-ins allocate larger lines.

## Modulated rooms

At 44.1 kHz the [modulated-room test](validation/host/tests/native/delay_history.rs) sends a left impulse at frame 1,023, holds the room size at minimum for 65,536 frames and restores the maximum. MatrixVerb returned a peak of 0.097 and Reverb returned 0.071 relative to an unstruck instance. Both now stay below 0.000001.

Left and right share the same write position in each of the 13 delays. Each read still follows its own phase. The stereo layout matched the independent-channel fix for 13,808,184 automated frames and matched the old fixed settings for 6,183,936 frames across six sample rates and both precisions.

## Quiet position changes

The original kCyberCity, kRockstar and kRockstar2 waited until one pair of taps and both inputs were quiet before clearing and retuning that pair. An earlier optimization muted the old lap until it had been overwritten. Neither approach allowed Position to change on a sustained quadrature tone.

Version 0.2.0 [reads two positions](dsp/src/reverb/mod.rs) from each running delay and crossfades at the actual network rate. Feed a 150 Hz sine and cosine at level 0.25, fully wet, at 44.1 kHz. After 16,384 frames, move Position from 1 to 0. Compared with holding 1, the largest left-channel differences over the following 16,384 frames rose from zero in all three effects to 0.362, 0.213 and 0.182 respectively. During the first four frames all three stayed within 0.002 of the unedited render. The [native test](validation/host/tests/native/sweep_steps.rs) checks both the transition and the resulting change.

The following performance comparison describes the earlier optimization. Both precisions matched the previous build for 47,589,696 frames across six rates. In ten paired runs at 96 kHz, alternating the two ends of Positin on silent 32-frame blocks took 59–76% less time. With a fixed position and 512-frame blocks, the median change averaged across precisions stayed within 1% for each plug-in. These timings describe the local test machine.

## Listener position after silence

The [position test](validation/host/tests/native/delay_history.rs) plays a left impulse on the last of 480 frames at 44.1 kHz. With Regen at zero, Positin moves from maximum to minimum for 65,536 silent frames, then returns to maximum. The previous output differed from an unstruck control by 0.0072 in kAlienSpaceship, about 0.039 in kCathedral5, kGuitarHall2 and kStation, and 0.375 in kWoodRoom. All five comparisons now cancel in both precisions.

With fixed controls the five rooms matched the previous version for 13,135,800 frames. Four rooms with fixed early reflections use their full buffers without tracking. kBeyond, kCathedral, kCathedral4 and kChamberAR matched 13,802,976 automated frames against the previous version.

## Room size after silence

The [room tests](validation/host/tests/native/delay_history.rs) send an impulse through a large room, set the room size to zero for 65,536 frames and restore it. At 44.1 kHz the old Chamber, Verbity and Verbity2 returned peaks near 0.375, 0.125 and 0.162 respectively. The updated plug-ins matched the unstruck instances in both VST3 precisions.

Using the longest line for the whole room keeps short reflections available through quick changes. The first version, which aged each line independently, changed 36 standard renders. The shared span changed six, all in Verbity2. The [timing test](dsp/src/reverb/history.rs) compares with timestamps stored per slot. A separate signed build that tracked every tick matched the version that skips tracking at fixed settings over 68,004,000 frames at six rates.

Chamber2 deliberately recalls stored audio when Thick returns to zero. Its existing signal path and Galactic’s Bigness behavior stay intact.

## Predelay after silence

The [predelay test](validation/host/tests/native/delay_history.rs) sends an impulse at frame zero with predelay and regeneration set to zero, then processes 131,072 silent frames at 44.1 kHz. With the predelay open, the old plug-ins returned peaks from 0.008 to 0.018 compared with an instance fed only silence. All six corrected outputs matched the controls in both VST3 precisions.

A line can still play recent history during a short size change. Every completed lap has written a prefix of the ring. The processor tracks the longest such prefix in each buffer span, measured in internal delay ticks. It keeps this span and the previous one. No audio callback scans for old slots or allocates a timestamp array. The offline C++ comparison instead tags individual slots and clears expired data. Fixed delay lines keep their original cost.

## Fractional reverb taps

The [GalacticVibe regression](validation/host/tests/native/modulation.rs) uses a three-frame impulse at full wet. After Drift changes from 0.5 to 0.036, the right tap is just below 254. Adding the cursor first rounds the position to 257. The interpolation weight still favors the next sample, so the impulse appears on frames two and three. In both VST3 precisions the corrected version plays it once on frame three. The [tap test](dsp/src/reverb/delay.rs) covers the representable values immediately below and at 254.

## Input noise at high gain

The [high-gain test](validation/host/tests/native/silent_filters.rs) sends 4,096 silent frames through each effect, then sends a short signal. At the tested settings Edge reached 0.000591, MultiBandDistortion reached 0.000122 and both ConsoleX2 input stages exceeded 0.00007 on silence. With a lower denormal guard the peak stayed below 6e−24 for all eight additional effects. The test covers both VST3 precisions at 44.1, 96 and 192 kHz.

To isolate the guard, a separate run used only inputs above its threshold and kept the tape head correction in both DubSub2 versions. All 12,367,872 stereo frames matched at six rates with fixed and automated settings.

## Tape head frequency

The [head frequency test](validation/host/tests/native/tape_decay.rs) runs two passes with positive and negative constant input. Both start at 200 Hz with HeadBmp at maximum. After 8,192 frames, one stays at 200 Hz and the other moves to 25 Hz. The tape decks run without flutter.

At 44.1 kHz, DubSub2 went from near zero to 1.75 on a constant 0.125 input. With input at 1/64, all six ToTape7–9 plug-ins deviated by about 0.445 from their steady output. Clearing the filters would still introduce a transient. The maximum difference after transferring both integrators was below 2e−16 across 44.1, 96 and 192 kHz, both VST3 precisions and both channels. At fixed settings 17,366,160 stereo frames matched the preceding binaries bit for bit before the separate input noise change.

## VST3 activation

The [native VST3 host](validation/host/src/vst.rs) sends Madoggy a parameter-only change while inactive, followed by audio with the opposite setting. Rejecting the audio used to change the reported latency from zero to 84 samples. Both precisions must keep the latency from the parameter-only call.

The [queue tests](vst3/src/processor.rs) cover duplicate offsets, an unreadable queue after the first point, and a bypass value just below 0.5 that would round up in single precision. The native check schedules an invalid point and two writes at the same offset. The final write must win.

The [bypass tests](vst3/src/engine.rs) compare two dry intervals with a direct render. A control change on frame 12 must still reach the wet processor during bypass. The next block is fully wet. Rendering and stopping together allocate nothing in either precision. The bus test passes the largest and smallest normal doubles through a delayed bypass, with both signs. Zero, subnormal, infinite and NaN inputs must return positive zero.

## Audio Unit render lifecycle

The [render tests](au/src/render/tests.rs) count source pulls when two clients ask for the same timestamp. A zero-frame call or a rejected automation offset between requests used to force a third pull instead of two. The tests also check a setup conflict and a processor panic. The latter must deliver a post-render notification with a readable error. A short property read must leave the error available.

The [kernel tests](au/src/kernel.rs) interrupt a reset and check that neither a pull nor direct processing can reuse the partially cleared processor. They also run three bypass blocks with a rate-dependent two-sample delay. The latency function runs once at initialization.

After the last automation boundary, a batch with offsets 0 and 3 must update the immediate value and reach the next block. After a skipped pull, the old event at offset 7 must disappear before a four-frame pull, even if a conflicting write temporarily prevents cleanup. The direct change at offset 1 must survive.

## Fast filter changes on silent input

The [silent filter tests](validation/host/tests/native/silent_filters.rs) alternate between controls for 512 cycles in both VST3 precisions. At 48 kHz, switching Channel9 between two models every two and seven frames produced a peak above 10¹¹⁷ in double precision. Sweeping SlewSonic across its range every frame at 44.1 kHz clipped 1,005 of 1,024 silent frames. Retuning the two remaining filter contributions before each cutoff change kept both tests below 0.00001. SlewSonic keeps the previous actual output for its first difference.

The SlewSonic bypass test moves Mute while Bright is zero, then returns both controls to their previous positions. The first attempt to correct an active sweep also retuned the paused filters. It changed the first returning sample from 0.001995 to −0.000520. The test requires identical output with and without the dry excursion at three depths.

At maximum drive and resonance, alternating between 0.25 and 0.875 on the first frequency control took BiquadStack and Parametric to 15.67 on silence. Sweeping Exciter at maximum boost reached 0.998. The ConsoleXChannel and ConsoleXPre bass sweeps reached 0.343 and 0.362. The maximum after the change was below 0.000002 over 27,216 silent VST3 cases, including ConsoleXBuss. A separate short input checks the timing of BiquadStack's ramp against Parametric's immediate change. All 14,885,280 stereo frames at fixed settings matched the previous binaries bit for bit.

At 48 kHz, MidBump produced an 8.0 peak on silence with HighF alternating every three frames. ConsoleR and ConsoleRMono reached the same peak with their middle frequency alternating every 192 and 128 frames. The [regressions](validation/host/tests/native/silent_filters.rs) cover those cases and the low band at 384 and 64 frames. With each band's history transferred when its actual tuning changes, the worst silent peak stayed below 0.000002 in the six-rate test.

A separate input at 0.00125 followed by simultaneous changes in frequency and Q produced tail peaks of 0.167, 8 and 8 in MidBump's three bands. Accounting for makeup gain in the resonator and its smoothing taps reduced those peaks to 0.000534, 0.000578 and 0.001034. The dry signal, level control and input used for oversampling retain their original behavior.

The middle resonator also has a test that cancels both pole delays with a three-sample input. Its remaining smoothing taps peak at 0.000042 after the switch. This isolates the gain change from the transfer of the pole history.

ConsoleR and ConsoleRMono smooth the level separately and calculate makeup gain from the current frequency and Q. With Smooth at zero, moving MidF from 1 to 0 and MidQ from 0 to 1 drove a 0.00125 tone to 1.24, even from silence. Both versions now peak at 0.00976 or below. A low-band sweep as an input at 0.00125 decayed peaked at 0.174 before the change and 0.00107 afterward. At fixed settings 5,254,320 stereo frames matched the preceding binaries exactly.

The high-pass and low-pass filters in ConsoleXPre and ConsoleXChannel bypass at zero. The [cutoff test](validation/host/tests/native/silent_filters.rs) keeps them active by alternating 0.01 and 1. At 96 kHz the high-pass schedule holds each setting for 384 and 56 frames. Silent input reached peaks of 23.6 and 17.0. At 44.1 kHz the low-pass schedule holds 1 for four frames and 0.01 for 24. Peaks reached 3.46 and 2.22. Transferring the history at each change kept all four peaks below 0.000000037 in both VST3 precisions.

## Cabinet changes during silence

The [envelope tests](validation/host/tests/native/envelopes.rs) compare a fixed setting with the same patch after changing CabSize or Color during a 512-frame gap. The old Cabs response differed by 0.000861 at sample 10 of the probe response. BussColors4 differed by 0.000378 on sample 2. In both host precisions the differences are now below 0.000001. The level detector adjusts by the change in the mean of its history. It still discharges and limits once per processed sample.

At 192 kHz Cabs updates once every four frames. A second test moves CabSize between updates and requires exactly the same output as a stationary control. The [Cabs unit tests](plugins/cabs/src/lib.rs) also compare the reconstruction against the original two integrators and read the last tap of the longest speaker after recording at zero Intense.

## Cabs bass resonance

With CabSize at zero and Intense, Rm Loud, OffAxis and Output at maximum, the signed VST3 produced a 0.01446 peak from silence at 44.1 kHz. A fixed DC correction could push a small negative value above zero. Both bass paths now use the same tapered correction as FathomFive. A separate test checks that the original correction is unchanged on larger signals. The [host regression](validation/host/tests/native/envelopes.rs) checks silence and opposite polarities below the slew limits at 44.1, 96 and 192 kHz in both precisions.

## Intermittent filter depth

The [filter test](validation/host/tests/native/console_filters.rs) holds the right channel at 0.125 while the left goes quiet. It restores full depth for one frame every 1,025 frames. This restarts the 2,048-frame idle timer before it can clear the filter history. After 64 cycles ConsoleX3 could still return 0.134 through the low-pass or 0.073 through the high-pass. AngleFilter could reach 0.167 with its Poles control. AngleFilter and both versions of ConsoleX3 now stay below 0.000001 and pass the next input.

The first 2,048 quiet frames keep their original tail. After that, skipped poles lose 1/128 of their state per quiet frame. Rust accumulates quiet time and applies the gain when the depth changes. The C++ comparison applies it once per frame. A unit test splits a 2,047-frame gap into 17 and 2,030 frames, reopens one pole and checks that the deeper pole expires on the next frame.

## ConsoleX3 control smoothing

The [filter tests](validation/host/tests/native/console_filters.rs) compare minimum and maximum LowpasQ with the cutoff at 1.0. Rounding in the smoother could move a stationary cutoff just below 1.0 and engage the filter. Both depths must now give identical samples at 44.1 and 192 kHz in both precisions. A separate unit test checks that a fader returning to its starting point still follows the intervening peak.

## Compressor startup and release

The [native tests](validation/host/tests/native/control_levels.rs) check the first sample at 44.1 and 192 kHz in both host precisions. Dynamics3 and Dynamics4 used to return zero for the first 0.125 input at full compression. Both now return about 0.1247, including in the mono versions.

A separate test drives Dynamics3 and ConsoleX3 with 256 samples at 0.875, puts the compressor in bypass, then sends 0.00125 with inverse compression. After 2,047 silent frames at 44.1 kHz, the old output was 1.077 in Dynamics3 and 0.630 in ConsoleX3. Both now agree with the quiet control run to within 0.000001. At 128, 256 and 512 frames the test also checks that the old gain releases gradually.

With full inverse compression, Thresh at 0.25, Attack at zero and Release at maximum, driving one channel at 0.875 could send the silent side to 0.000315. Both mono variants reached the same level after a 256-frame signal stopped. At 44.1, 96 and 192 kHz the worst peak is now below 0.000000000001 in both host precisions. Another 23,189,760 stereo frames of nonzero input matched the previous input guard bit for bit.

## ConsoleX3Mono compressor polarity

With Thresh, Attack and Release at zero, Inv/Wet at 0.75 and Cha/Bus centered, a constant −0.5 input reached +21.21 after 8,192 frames at 44.1 kHz. The following 0.001 probe came back at 1.033. The mono detector had allowed a negative level into the gain calculation.

The [native test](validation/host/tests/native/control_levels.rs) feeds opposite polarities to the two mono instances in both host precisions. Both channels now settle near 0.194 in magnitude with the correct signs. The probe comes back at 0.000388 on both. ConsoleX3's linked stereo detector was already using magnitudes. Its standard renders stayed bit-identical.

## Noise before high gain

With both inputs silent, ZAcidLowpass and ZOutputStage reached 0.000573 at maximum drive and GrindAmp reached 0.000220. All nine affected processors now use the existing low-noise input guard. Their random draws and output dither keep the same order.

The [high-gain test](validation/host/tests/native/silent_filters.rs) checks each processor at 44.1, 96 and 192 kHz in both precisions. Every sample stays below 0.0000001 on silence, and the initial signal still passes. The prior and updated builds matched exactly on 27,908,820 stereo frames with nonzero input across six rates.

## A closed reverb filter can hold a DC offset

A half-scale pulse with Chamber's Liteness at 1, followed by Liteness at 0 and silence, left the output at −1 with Longness at zero. Closing Darkness on the first reflection held 0.125 instead. Reducing brightness to zero in Galactic or Galactic3 held an offset of about 0.003 or 0.00135 after 65,536 frames.

The [native test](validation/host/tests/native/delay_history.rs) checks a smooth first step and a peak below 0.000001 in the last 1,024 of 8,192 quiet frames. The [shared filter](dsp/src/reverb/galactic.rs) uses the existing release near zero. The room feedback and delay lengths are unchanged. A separate test across six sample rates matched the previous builds bit for bit on 15,234,336 stereo frames outside the release region.

## Desk detector timing

Desk4, TransDesk and TubeDesk wrote the first two frames to the same history slot at each wrap. Only one of the two levels would leave the detector. With two equal pulses one detector window apart, shifting one channel by a frame changed the second pulse by up to 0.0672 in Desk4, 0.00228 in TransDesk and 0.00023 in TubeDesk. The [native test](validation/host/tests/native/envelopes.rs) checks agreement within 0.000001 at startup and on two later wraps.

These three effects and PowerSag now use one stereo history with independent levels. The [unit test](dsp/src/sag.rs) compares it with two mono detectors at every window length in a small ring, with a changing window and after resets. The supply still loses a fixed amount each frame. PowerSag and Desk4 account for changes in the averaging window before applying the next discharge. They keep the original weight of each recorded sample and exclude the one due to leave. TransDesk and TubeDesk keep their fixed windows.

The [supply tests](validation/host/tests/native/envelopes.rs) compare the response to a single sample at ±0.125 after a gap at ±2⁻³⁰. Each test compares the shortest and longest detector windows during the gap. The gap lasts 4,096 frames in PowerSag and 2,048 in Desk4. Previously the probe output fell from 0.12488 to 0.02345 in PowerSag and from 0.12476 to 0.05946 in Desk4. Each pair now agrees within 0.000001. A separate test puts the largest finite float at the first tap outside the new window. Including it even briefly used to change the next PowerSag output by 0.00108.

Direct sums check all 4,096 history lengths around wrap. The two plug-ins store a stereo sum for each group of 64 frames. Each window measurement reads at most 64 sums and 63 individual frames. The C++ comparison reads each frame independently.

## Square roots and silent inputs

With a full-scale input on one side and silence on the other, LRConvolve2 at minimum Soar produced peaks of 0.0132 on **both** sides. SweetWide at minimum Soar and Un/Wide reached 0.0066 on the silent side. A fully driven SquareRoot reached 0.00178 with no input at all. Each processor used to take a square root after adding a small positive signal to silence.

The [native tests](validation/host/tests/native/automation.rs) alternate positive and negative pulses with zeros, exchange channels and check both precisions. The quiet side stays below 0.0000001. Both convolution effects require two nonzero inputs and preserve the sign of their product. A separate comparison across six sample rates matched the previous builds exactly on 14,330,736 stereo frames with both inputs active.

## Ring modulation at silence and at a carrier boundary

Both ring modulators used to turn the input noise floor into peaks around 0.00022 at maximum Soar and full wet. The [native tests](validation/host/tests/native/automation.rs) now require the silent channel to stay below 0.0000001. They also check that the response to the next input is identical after 128 frames of silence, dry monitoring or active processing.

At 48 kHz, grouping a steady double-precision input into seven-frame buffers changed one sample from 0.07106 to 0.08182. A small change in phase swapped which amplitude received the Soar bias. Buffer size no longer affects that decision. A second probe covers both formats at a fractional rate. A separate three-rate comparison of active signals and exactly representable control steps preserved all 1,633,584 stereo frames.

## BitGlitter holds

The [capture test](plugins/bit_glitter/src/lib.rs) checks that crossing a clock boundary blends the two raw samples. The next frame uses the newly rounded pair. A separate comparison against the previous signed VST3 build covered six rates, both precisions, one-frame changes, fixed settings and automation. All 6,889,752 stereo frames were bit-identical.

## TakeCare at zero Depth

One tick at full Depth followed by zero used to leave a tiny modulation value stuck below the normal range after about 70,000 ticks. The [unit test](plugins/take_care/src/lib.rs) tracks 80,000 ticks and checks that the phase and random speed changes continue through the release. At zero depth all nine taps read from the same two indices. They now calculate that position once.

The signed comparison with the clock fix alone matched all 24,375,960 stereo frames across six rates, including long holds at zero and changes back to full depth. A separate release and recovery comparison against the corrected C++ processor matched 2,273,286 stereo frames in the two precisions.

## Capture timing at a fixed setting

The [automation tests](validation/host/tests/native/automation.rs) compare one-frame renders with groups of 3, 12, 28 or 30 frames. Interpolating a fixed step used to change its last bit. At a phase boundary that could select a different input sample. The largest differences in the original probes were 0.00132 for DeBez, 0.362 for DeRez3 and 0.501 for Pockey. TakeCare moved the first return from frame 14,358 to 14,359 after a rate change. At a cutoff of one sixth of a cycle, ZAcidLowpass differed by 0.265. Both sample formats now agree across these partitions. Moving controls still follow their block ramps.

DeBez and DeRez3 reuse the quantizer while the resolution stays fixed. ZAcidLowpass reuses the interpolation trim while its cutoff stays fixed. A separate six-rate test compared those optimizations with the timing correction alone. All 27,608,544 stereo frames matched bit for bit.

## TapeDelay2 after overload

Flutter advances with the square of the incoming sample. With a single input of 2³¹, subtracting one turn from the phase could no longer change it. In the [offline test](validation/host/tests/native/delay_history.rs), 32 frames of silence and 32 frames at full scale produced the same echo at frame 3,214. Reducing a multi-turn advance to one cycle put the two echoes at frames 3,387 and 3,254. The right channel was unchanged at 3,287. The ordinary one-turn calculation is unchanged.

During the burst, the C++ comparison lacked the limit on the two stored samples of each record and playback filter. The corrected C++ host now scales each pair together above 16. Both signed delays then matched the corrected renders across 984,672 stereo frames in twelve overload and recovery cases per processor and precision. These tests never send audio to speakers.

## PitchDelay and TapeDelay2 between updates

At 192 kHz the tape moves on every fourth frame. The [delay test](validation/host/tests/native/delay_history.rs) changes Freq and Reso for the three frames in between and restores both before the next movement. Retuning on every block in a trial build changed the resulting pulse by up to 0.0145 in PitchDelay and 0.0286 in TapeDelay2. Waiting for a block that actually advances the tape preserved every sample.

A separate signed VST3 comparison at six rates covered stationary and moving heads, switches into and out of zero Regen, changes of direction and one-frame control updates. Sharing the PitchDelay taps and skipping unused sine calculations preserved all 22,086,384 stereo frames in that run.

## PurestGain and PurestFade endpoints

The [native tests](validation/host/tests/native/control_tails.rs) return from boost, cut, mute and a combined move. The old ramps could stop short of unity. After 204,800 frames, a silent channel still peaked at 5.07e-8. A muted float channel could produce 5.45e-8 when the signal rounded to zero before dithering. Both now reach exact silence. The live channel still passes through the ramp.

Five additional schedules included long fades, one-frame changes, a very quiet signal on one side and a new gain change after settling. Both signed processors matched the corrected C++ renders across 4,132,012 stereo frames after applying the host’s subnormal policy. The [unit tests](dsp/src/purest.rs) also compare whole blocks with single steps and check that both noise generators advance through a mute.

## Hall sub-bass overload

The [native reverb test](validation/host/tests/native/cathedral.rs) drives kCathedral, kCathedral2 and kGuitarHall at ±4,096 for 8,192 frames, then gives each one 49,152 silent frames. This is an offline overload test. The host can replace nonfinite output with silence, so both channels must still carry a tail in the final block. The [sub-bass test](dsp/src/reverb/hall.rs) also checks overload and recovery before conversion to a host format.

With the gain bound removed from a temporary build, the previous test passed even though all six tails were silent in both precisions. Both new checks failed on that build and passed with the bound in place.

## Brief pole changes in Holt and Holt2

The [native test](validation/host/tests/native/idle_stages.rs) opens the filter for one frame in every 1,024. That pattern keeps every pole alive, even through silence. After 16,384 silent frames Holt used to return 0.23885 and Holt2 returned 0.17005. Both now keep the first two pulses and return less than 0.000001 from the fourth pulse on. The other channel matches a separate, continuously driven instance at every pulse.

The [C++ comparison](validation/src/corrections/retuning/holt.rs) applies the release one sample at a time. Rust applies one gain per block to the idle poles. The largest difference across six additional pulse schedules was below 1e-16. A separate sweep of 17,067,888 stereo frames confirmed that moving the mix to the final active pole preserved the output exactly.

## Distance after a shallow setting

FastDistance, Ultralight and Ultralight2 reuse each stage's running average during brief changes in distance. Previously, raising Distance could bring back the last input even after 8,192 frames at zero. A stage that has missed 2,048 host frames now starts at the level passing through it, just as it does at first use. Frames between internal updates count toward that limit.

The [native test](validation/host/tests/native/idle_stages.rs) keeps the right channel at −0.25 while switching the left from 0.5 to silence. At 44.1 kHz the old tail still plays after 2,047 frames. After 2,048 frames at either 44.1 or 192 kHz the left peak stays below 0.000001 and the right channel stays level. The reverb controls select the direct path.

## PhaseNudge at the ends of the dial

A full sweep changes the delay by 1,501 positions. A startup shortcut used to skip interpolation on this one transition. After a 0.5 impulse at full delay and 8,192 frames at zero, reopening the tap produced a 0.29634 peak at frame 1,500. The [native test](validation/host/tests/native/delay_history.rs) checks opposite polarities on the two channels, starts at full delay or one control step below it, and verifies that an eight-frame visit to zero still returns the tail. After the long gap the peak stays below 0.000001.

## Compresaturator at maximum Expand

The [native check](validation/host/tests/native/envelopes.rs) gives the detector 40,000 frames at full Expand with Clamp off. It then raises Clamp and feeds in two 0.75 samples in separate buffers. Both used to give 0.68163876. The second sample now gives 0.68142540 in double precision as the first peak starts to reduce gain.

The [window tests](plugins/compresaturator/src/lib.rs) exercise growth, shrinkage, full-width replacement and reset in place. On shrinkage the detector must subtract two outgoing taps before it overwrites the first one. The corrected C++ comparison delays the mirrored write. Rust uses one copy of the history.

## Trigger and clip tails

- [LRConvolve3](validation/host/tests/native/envelopes.rs) used to hold the highest trigger indefinitely. With Smooth at maximum and a 0.5 carrier at 44.1 kHz, a single full-scale trigger left the output at 0.5 throughout the following silence. The gate now follows the decaying envelope. Its magnitude stays below 1e-10 after 128 silent frames with either input muted. The tests cover channel reversal and a host block boundary.
- [ADClip7](validation/host/tests/native/delay_history.rs) used to hold the first bass tap at −0.00010227 in Clips mode with Enhance off. The test checks the initial fade, both filter states after 8,192 frames, and the return to Normal mode at 44.1 and 192 kHz. A separate impulse test still checks the active treble response across a wrap.

## DeBess and DeEss

The [native checks](validation/host/tests/native/de_essers.rs) put a 0.5 sample through both phases, close the filter for 8,192 frames and raise Intense when the signal returns. At 44.1 kHz the first output used to be 0.49908 in DeBess and 0.24950 in DeEss. Both phases now match a fresh input to within 0.000001 at 44.1 and 192 kHz. DeEss uses the Freq setting to detect a closed filter. Peaks above unity can still reverse the filter weight.

The [DeBess detector test](plugins/de_bess/src/lib.rs) recalculates every slope from 40 samples while the active width changes. The rolling version must match exactly. The native tests also check a falling Sharp on a flat input and a return to full width after silence. Only the first sample of the flat pair has a new edge.

## DeRez4 and DeRez5

In the [native tests](validation/host/tests/native/de_rez.rs), reopening the sample clock, Bright or Bassis after 2,048 idle frames used to replay an earlier 0.5 impulse. Peaks reached 1.0 in DeRez4 and 0.5 in DeRez5. All six paths now stay below 0.000001. Both sides retain their previous response at 2,047 frames. A separate test keeps DownRez at 0.01 for 4,096 frames and confirms the deliberately held sample survives.

DeRez5 tracks the direction of the dry input during bypass. It restarts the capture interval separately. On the test input of 0.25 followed by 0.125, the first two outputs are now zero and 0.25. All 24 automated comparisons first differed at block 56, after a 2,048-frame interruption. Disabling expiry restored all earlier renders exactly. The 24 C++ comparisons of these two plug-ins passed with zero error.

## Air2 and Energy2 resonators

The [band tests](validation/host/tests/native/resonators.rs) open one band on a 0.5 impulse, turn it back to center for 2,047 frames at 44.1 kHz, then reopen it on silence. The original processors suspended their accumulators indefinitely. The previous Rust timeout still replayed 1.618 peak on Air2 and 0.249 on Energy2 one frame before expiry. In 0.2.0 all eleven bands advance at 44.1 kHz even at zero gain. Their tails play during the first part of the mute. Reopening after 127, 512, 1,024, 2,047 or 2,048 ticks must stay below 0.00001. Include both odd and even phases, split callbacks and edits between design ticks.

Set Air2 Air to 0.85, Silk to zero and Dry/Wet to full. At 44.1 kHz play two sine waves at 0.25 amplitude, one per channel with periods of 480 and 320 samples. Sweep Hiss up and down in 2,048 samples, twenty times. The original abrupt switch between one and two banks produced a 0.221 peak step. Following both banks continuously and fading for 2 ms brought the step below 0.0002, including edits every 32 frames. The [sweep tests](validation/host/tests/native/sweep_steps.rs) include the mix control and both precisions.

Above 44.1 kHz each side of the [converter](dsp/src/resample/parallel.rs) waits for 24 design samples, rounded up to an integer number of host frames. The dry path has the same total delay without any filtering. The plug-ins report 0, 54, 96, 106, 192 and 210 frames at 44.1, 48, 88.2, 96, 176.4 and 192 kHz respectively. Check both inactive and reactivated bands beyond twice that delay to include the entire filter response.

For the [treble test](validation/host/tests/native/rates.rs), play 18,170 Hz at level 0.07. Start from the defaults, set Air2 Dry/Wet to 0.75 and raise just Hiss to 0.85. Over twelve rates the old response varied from −7.76 to +8.32 dB. The new response stays within 0.03 dB of +8.32 dB. Repeat with Glitter alone and with the first two Energy2 bands. An independent 30 kHz input check verifies that the converter rejects ultrasonic content before the resonators. The [C++ comparison](validation/reference.hpp) keeps full input histories and selects controls by absolute frame index.

## Intermittent speaker and EQ cutoffs

The [cutoff pulse test](validation/host/tests/native/idle_stages.rs) drives both channels at 44.1 kHz and silences only the left. One frame in every 1,024 reopens a fourth pole. The first two pulses retain history. At the 24th pulse, the largest old response was 0.229 in AngleEQ and 0.227 in ChimeyGuitar. Both precisions now stay below 0.000001 in all 12 cutoff cases. The right-channel output at each pulse matches a separate continuously driven instance exactly.

Depth and the reciprocal of the fractional stage count are constant for each block. The normal per-pole path no longer tests the cutoff for extra near-DC damping. In ten alternating trials of the signed VST3 plug-ins at 96 kHz and 512 frames, the default AngleEQ took 6.3% less time in float and 7.8% less in double. The 1-frame comparisons varied in both directions. The 60 standard renders of these five plug-ins matched bit for bit.

## Gate attacks, compressor recovery and a growing tape loop

The [gate](validation/host/tests/native/control_levels.rs), [compressor](validation/host/tests/native/idle_stages.rs) and [delay](validation/host/tests/native/delay_history.rs) checks failed on the previous signed VST3 plug-ins. These values were measured offline at 44.1 kHz.

- A positive 0.01 attack in DigitalBlack used to produce zero in double precision. It now passes at 0.01. A 12-frame attack in PointyGuitar and PunchyGuitar now passes with matching magnitudes for both signs, including a polarity change on the last sample. A separate test holds +0.044 at Gate 0.5 for 80 samples and checks the first negative sample for a dip.
- With the gate open and the first seven controls at maximum, 100 frames at −0.25 followed by silence produced a peak above 0.028 in both guitars. After the first ten frames of the tail the new peaks were below 0.00000003 in both precisions.
- After 8,192 frames with Compres zero, ChimeyGuitar reproduced a fresh attack at 0.2474 instead of 0.000028. ChimeyGuitar2 recovered to 0.8171. The regression tests both sides of the 2,048-frame boundary.
- TapeDelay returned a stored 0.25 after the delay shrank by one sample and grew again, even with Feedbak off. Initializing each newly exposed slot prevents this and lets reset clear only slot zero in the delay line. The tone filter still resets its own history.

## Filter banks across bypass

The [idle-stage checks](validation/host/tests/native/idle_stages.rs) failed against the previous signed VST3s and passed after the changes. Switching Channel9 from Mackie to Neve at 44.1 kHz bypasses both ultrasonic filters. On returning after 2,048 silent frames, the peak from a 0.25 impulse fell from 0.0883 to below 0.000006. Restoring personality after the same gap left peaks below 0.00000006 in all eight responses. A 2,047-frame gap retained the original tails.

Highpass2 and Lowpass2 alternate filter banks every sample. On a 0.5 impulse followed by 2,048 silent frames, one active frame in the opposite bank let the old impulse return at magnitude 0.125. The two banks now count missed visits independently. Tests cover both initial phases and both precisions. A [kernel test](dsp/src/adaptive_cut.rs) splits the first restored pair across two calls.

## Reset, storage and host processing

The [native Rust comparison](validation/README.md#comparing-rust-revisions) matched all 6,840 renders before and after the reset, history and adapter changes. The comparison includes 570 processors, six sample rates and both precisions. The largest local stack reservation observed in the optimized arm64 VST3 reset functions fell from 16,448 bytes to 3,120. This measures the individual function on this build. Total thread stack use also depends on the caller and its callees.

The mono AU test counts frames across automation, bypass and reset. The [float boundary tests](validation/host/tests/float_boundaries.rs) exercise the two adjacent values at the normal boundary, invalid inputs, overflow, underflow and contamination of the opposite channel. In a separate negative check, replacing the input normality test with a finiteness check in either adapter caused the subnormal test to fail.

The [VST3 verifier](validation/host/src/vst.rs) switches bypass within a block and, for processors reporting latency, again at the start of a later block. It uses separate float buffers and in-place double buffers. A full check now also exercises nonzero dry audio from previous calls, including SampleUndelay’s 9,600-frame delay at 192 kHz.

## Channel strips, Weight and the Ultralight rooms

Six new native tests failed against the previous signed VST3s and pass on these builds. The [compressor](validation/host/tests/native/control_levels.rs), [filter](validation/host/tests/native/silent_filters.rs) and [room](validation/host/tests/native/delay_history.rs) checks use both sample formats. The peaks below are absolute sample values measured offline.

| Signal | Earlier build | Updated build |
| --- | --- | --- |
| 648 polarity changes through CStrip and CStrip2 with Compres active | 284 peaks above 2 | Maximum below 0.306 |
| Weight on silence at 44.1 kHz, alternating Freq between 1 for 60 frames and 0 for 400 frames, 120 cycles | Above 10¹⁵ | Below 0.00000006 |
| Ultralight at RT60 zero, all high-pass filters on, no low-pass filters, 0.125 impulse on the second frame, 21 seconds at 48 kHz | Above 112,000 | Below 0.058 |
| Ultralight2 and Ultralight3 with the same impulse, 20 ms in the room, then Damping zero until 20 seconds, then Damping 1 | Reopening peaked above 207 and 810,000 respectively | Both below 0.000005 on reopening |
| FastDistance2 and Ultralight3 with a 0.25 signal followed by 8,192 silent frames at Distnce 1 at 48 kHz or 0.99 at 192 kHz | Held 0.25 | Below 0.000001 during the last block and on reopening |

Weight uses the same trend conversion as Holt, with all eight poles engaged and its original unshifted tuning. CStrip and CStrip2 share ButterComp’s minimum detector target. The two ButterComp effects kept identical output across 192 additional polarity tests.

Ultralight still sustains reflections indefinitely at RT60 zero with the wall filters and furnishing disabled. In that setting the impulse still produced peaks above 0.016 after 20 seconds. An active high-pass filter can amplify the top of the spectrum by 48/47, so this mode applies the reciprocal gain on each affected return. The other two versions let the hidden room decay during predelay monitoring.

All three soften the signal entering each feedback delay above 0.5. The final wet mix can still exceed full scale. With 0.125 constant input and no wall filtering, the first version peaked at 1.65 instead of 22.6 in a three-second hold followed by a second of silence.

## Compressor polarity and ambience returns

The [level tests](validation/host/tests/native/control_levels.rs) change polarity after a sustained signal. The [ambience tests](validation/host/tests/native/delay_history.rs) align the delay taps and close then reopen the feedback. Five of the six new tests failed on the previous signed builds. The dry recording test passed both versions.

| Signed VST3 check | Earlier build | Updated build |
| --- | --- | --- |
| 192 reversals through ButterComp and ButterComp2 after 131,072 to 1,048,576 frames of one polarity | 114 peaks above 2. With 0.25 input and full compression at 44.1 kHz, both exceeded 230. | All peaks below 0.72. |
| 160 Dynamics3Mono renders with opposite polarities on the two channels | 96 differed in magnitude by more than 0.00001. Worst peak above 90. | No such differences. Peak below 1.41, as in stereo Dynamics3. |
| BrightAmbience at maximum Sustain and mix, minimum Decay, constant ±0.5 | A change of 127.88 in one frame reversed polarity. | No polarity reversal. Largest change below 0.126. |
| BrightAmbience2 reopened after 65,536 silent frames at zero Feedbck | Peak 0.595. | Peak below 0.00000016. |
| Verbity at full Darkness immediately after the first reflection | Held 0.125 on silent input. | Below 0.00000006 at the end of the hold. |

The ButterComp detectors keep the reciprocal-square gain request at or below four. Dynamics3Mono tracks magnitude like the stereo version, so both polarities drive the detector equally. BrightAmbience still truncates between banks. It now sums all 657 taps in 64 bits, then softens only the wet contribution above magnitude two. That contribution can still approach four. The delay keeps recording at zero mix.

These are offline signal checks. Leave headroom when monitoring, particularly with sustained material and high wet levels.

## Tape feedback and Chimey input noise

The [native regressions](validation/host/tests/native/silent_filters.rs) start the delay in silence, check a real echo, move an impulse across the history boundary, and drive both Chimey models at 192 kHz. All three tests failed on the previous signed VST3s. The updated builds pass. The sweeps below used 44.1 and 96 kHz in double precision and 48 and 192 kHz in single precision.

| Signed VST3 sweep | Earlier build | Updated build |
| --- | --- | --- |
| 1,800 silent TapeDelay settings | 496 reached the internal limit of 4. | Peak below 0.00000006. |
| 480 TapeFat and TapeDelay impulses at 15 starting positions | 288 gave the wrong number of taps. All 480 gave the wrong amplitude. | All taps arrived once. Maximum amplitude error below 0.00000006. |
| 800 constant signals through both effects, up to ±16 | 448 missed the expected level by more than 0.000004. | Maximum error below 0.000002. |
| 576 silent ChimeyGuitar and ChimeyDeluxe renders | 349 peaked above 0.00001. ChimeyGuitar reached 0.559. | Peak below 0.00000006. |

TapeFat and TapeDelay count the current sample in the divisor, use a wider sum and keep 128 distinct history slots. This changes the sound of existing settings. At minimum Depth, full Fat now averages four samples equally. Full Lean removes a constant input after the filter fills. TapeDelay still permits regeneration from real input because Feedbak multiplies the stored signal by up to 1.3.

The Chimey effects use a lower input noise floor below the denormal threshold. Both still advance the generator and apply the same output dither.

## Guitar depth and ToTape5 head delay

Briefly opening a stage every 1,024 frames used to keep old audio alive even when the rest of the channel had been silent for seconds. The [native regressions](validation/host/tests/native/idle_stages.rs) exercise a silent channel alongside a live one. All three new tests failed on the previous signed builds and passed after the changes.

| Signed VST3 sweep | Earlier build | Updated build |
| --- | --- | --- |
| 132 guitar depth schedules with input at or below 0.0001, followed by about 131,072 silent frames | 28 exceeded 0.00002 after 65,536 silent frames or on reopening. ChimeyGuitar2 reached 1.4514. | None exceeded 0.00002. The highest return was below 0.000003. |
| 76 ToTape5 schedules alternating Fatter and restoring it after silence | 48 returns above 0.000001. Maximum 1.33271. | No such returns. Maximum below 0.00000006. |
| 84 pairs of identical inputs with one render split into blocks of at most 53 frames | Three ChimeyGuitar pairs differed at 192 kHz in double precision. | All pairs matched bit for bit. |

The guitar stack counts skipped samples separately for each channel after the first 2,048 silent frames. Only the bypassed stages receive that extra decay. ToTape5 measures the age of the actual write to each slot. A change in Fatter can leave a slot unread even while it lies within the selected delay.

At fixed settings, five guitar processors matched over 8,372,160 stereo frames across six rates and both precisions. In ChimeyGuitar, holding Speed exactly changed rounding in 153 of 288 renders. The maximum difference over 1,674,432 stereo frames in an isolated comparison of that change was below 0.0000000000000025. High Compres in ChimeyGuitar2 and high Fatter in ToTape5 can still amplify live signals past full scale.

## ADClip9 and Pockey on quiet input

All three new [clipper](validation/host/tests/native/clip_timing.rs) and [quantizer](validation/host/tests/native/automation.rs) tests failed on the previous signed builds. A separate ADClip9 sweep covered 10,368 combinations of rate, drive, mode, Noise, input and control movement. Each run lasted 256 frames with the last 128 silent. The right channel received only silence.

| Native VST3 check | Earlier build | Updated build |
| --- | --- | --- |
| Peak above 0.1 during or after an input of at most 0.001 | 1,968 of 6,912 runs | None. Maximum 0.008219 at 18 dB drive. |
| Silent right channel above 0.001 | 2,592 of 10,368 runs | None. All zero. |
| Drop Match from +18 to 0 dB after a 0.001 sample | 0.007943 | 0.001 |
| Switch from +18 dB Boost to 0 dB ClipOnly after a 0.7 sample | Absolute output above 4.8 | Below 0.61 |

ADClip9 preserves the one-frame delay. Match and ClipOnly use the drive that produced the queued sample. The maximum lift from that driven level follows [ClipOnly3’s threshold and ceiling](dsp/src/clip.rs). The ceiling alone could make a nearly silent input loud when Noise brought the threshold close to zero.

At six rates in both precisions, 1,080 renders at the default Noise and Ceiling matched exactly, including clipped peaks. Of 4,320 fixed ADClip9 renders, the 1,944 that changed all used lower Noise. With nonzero input Pockey matched across all 17,694,720 stereo frames. The earlier quantizer turned the guard signal into an offset as high as 0.006743 on silence.

## Filter sweeps, intermittent bypass and reverb tails

Nine [native regressions](validation/host/tests/native) failed on the previous signed builds. The new plug-ins passed them in both precisions. A separate sweep covered 1,628 silent schedules across 17 processors at 44.1 and 192 kHz. Previously 103 produced peaks above 0.001, including six in ZLowpass and ZNotch from the noise floor alone. None did after the changes.

| Test | Earlier builds | Updated builds |
| --- | ---: | ---: |
| XHighpass tails above 0.1 after a low-level signal and rapid Nuke changes, 2,464 runs | 110 | 0 |
| XRegion and ZRegion tails above 0.5 after a signal below 0.1, 987 runs | 411 | 0 |
| Late peaks above 0.00002 with intermittent Nuke or Poles, 784 runs | 132 | 0 |

The [depth tests](validation/host/tests/native/driven_filters.rs) briefly re-enable a filter as rarely as once per 1,024 frames. They check the tail after 131,072 silent frames. The highest remaining peak in the longer sweep was 0.00000758. The early ring is still audible. Several low bands in series can still push live input into clipping.

With audio already in the reverb, changing Filter and returning it to its original position reduced the largest peak during the change from 1.593 to 0.074 in Infinity, 2.827 to 0.132 in Infinity2 and 0.426 to 0.238 in MatrixVerb. Across 360 runs the late RMS level after reopening stayed within 0.14% of the earlier value for tails with measurable energy. Reverb's shorter range of cutoff adjustments kept all 240 renders identical.

With settings fixed, 131,861,520 stereo frames matched exactly at six rates in both precisions. The original Z filters and both Region processors used nonzero input because their silence guards changed. The [ZHighpass check](validation/src/corrections/tests.rs) distinguishes the guard on both paths from the duplicate trim found only in double precision.

## Y and Z2 filters and amplifier models

The [native tests](validation/host/tests/native/silent_filters.rs) play silence through rapidly changing cutoffs and tone controls. All four regressions failed on the previous signed plug-ins. A separate sweep at 44.1 and 192 kHz alternated control values in short, uneven buffers. These counts measure how often **digital silence** produced a peak above 0.001.

| Family | Previous count | Previous maximum | New count |
| --- | ---: | ---: | ---: |
| Eight Y filters, including YNot | 165 | 1.954 | 0 |
| ZBandpass2, ZHighpass2, ZLowpass2 and ZNotch2 | 14 | 11.991 | 0 |
| Six guitar amps and CrickBass | 22 | 0.819 | 0 |

All 2,860 silent schedules passed. A further 4,972 cutoff and Tone schedules included maximum gain and resonance controls at 44.1, 48, 96 and 192 kHz. Their peaks stayed below 0.0005. CrickBass combines its inputs, so both received silence.

In 8,208 separate runs the controls moved once after a 1,024-frame input. Of the 7,644 runs that started below 0.01, 432 previously produced a peak above 0.1 after the input stopped. None did after the fix. In FireAmp and LeadAmp the preamp still runs with Tone at zero. Opening the power stage now takes up to 8 ms. An immediate move down and the initial setting are unchanged. At six sample rates in both precisions the opening produced identical audio in one 1,024-frame block and six uneven blocks.

With controls held fixed, 59,651,640 stereo frames matched bit for bit. Z2 used nonzero input because its high input gain now gets a quieter silence guard. BigAmp and GrindAmp still exceeded 0.1 in 21 of 154 repeated automation tests across the seven amps with a live 0.00125 to −0.0025 input. FireAmp at high Gain and Output can still exceed full scale. Leave headroom.

## Moving biquads and delay filters

Five [native tests](validation/host/tests/native/silent_filters.rs) failed on the old signed builds. One changes BiquadNonLin's Type while the filter is ringing. Another turns a low-level signal into a delay repeat before changing the tone. At 44.1 and 192 kHz a separate sweep alternated 0.00125 and −0.0025 on the left, then fed silence. The right channel received only silence. These counts include the tail.

| Processor | Schedules | Previous left peaks over 0.1 | New left maximum | New right maximum |
| --- | ---: | ---: | ---: | ---: |
| BiquadPlus | 506 | 50 | 0.01304 | 4.12e-7 |
| BiquadNonLin | 506 | 108 | 0.01358 | 7.03e-7 |
| BiquadHiLo | 22 | 2 | 0.00385 | 6.96e-8 |
| TapeDelay2 | 88 | 39 | 0.00918 | 8.28e-8 |
| PitchDelay | 88 | 28 | 0.00454 | 5.45e-8 |
| ZRegion2 | 66 | 15 | 0.01730 | <1e-10 |

In 3,456 separate renders the controls changed once, as the input stopped. The worst BiquadPlus tail fell from 7.633 to 0.01355. In 525 ZRegion2 cases that started below full scale, 64 tails exceeded it before the change and none after. Wide spacing and high Poles can still overload ZRegion2 on a quiet input at fixed settings. For example, spreading First and Last to opposite ends of the dial with Poles at maximum drove a 0.00125 tone above full scale.

The [feedback tests](dsp/src/filters/feedback.rs) check that changing the poles cannot increase stored energy or the sum of squared outputs on silence. The [C++ check](validation/src/corrections/retuning/feedback.rs) uses angles instead of the Rust algebra. At fixed settings the previous and new builds matched bit for bit over 62,791,200 stereo frames. This check used nonzero input for ZRegion2 because it now feeds much less noise into high gain on silence.

## Dattorro, Donut and Suzan

The [silent-channel tests](validation/host/tests/native/silent_filters.rs) alternate short buffers at widely separated settings. The left input switches between 0.00125 and −0.0025, then stops. The right input is silent from the start. All three tests failed before the correction.

A separate sweep covered 2,808 schedules per processor at 44.1 and 192 kHz. These counts measure how often the silent channel exceeded 0.001. Donut used neutral envelope modulation.

| Processor | Previous count | New count | New maximum |
| --- | ---: | ---: | ---: |
| Dattorro | 130 | 0 | 1.034e-6 |
| Donut | 130 | 0 | 1.034e-6 |
| Suzan | 603 | 0 | 2.595e-6 |

With both channels silent, switching Freq from 1 for one frame to 0.5 for three frames at full resonance produced peaks over 497 in Dattorro and 537 in Suzan. Alternating BaseRes at full cutoff in Donut produced a peak over 245. The new signed builds stayed below 0.001 across all 374 silent schedules. With fixed tuning, no envelope modulation and only Output moving, 3,139,560 stereo frames matched exactly across six rates and both precisions. High resonance and Donut's envelope modulation can still boost a live signal.

In Dattorro and Suzan a closed filter could hold DC and replay it on reopening. In 36 tests, the peak after 2,048 silent frames and on reopening after 3,072 stayed below 1e-7. The [filter tests](dsp/src/filters/svf.rs) check the energy before and after each tuning change and silent step, including the damping compensation. Suzan's last low integrator uses the second band's current sample, so it needs a separate check for alignment.

## Holt and Holt2

One [native test](validation/host/tests/native/retuning.rs) closes the cutoff immediately after an impulse. A [second test](validation/host/tests/native/silent_filters.rs) alternates long and short forecasts. Both tests failed on the previous build. In Holt at full resonance a 0.00125 impulse followed by a Freq change from 1 to 0.1 reached 0.851 on silence. The corrected peak was below 0.00169. With 0.125 input, 203 of 2,864 cutoff or resonance changes that started below 0.4 produced a tail above 0.79 in Holt. None did in the corrected build. At fixed settings, strong resonance can still drive the output into saturation.

A separate automation sweep used 1,920 schedules per processor. The left input alternated between 0.00125 and −0.0025 before going silent. The right input stayed silent throughout. On the right, the old maxima were 0.851 for Holt and 64 for Holt2. The new maxima were below 6.1e-7 and 8.4e-8. With tuning held fixed and only Dry/Wet moving, 8,372,160 stereo frames matched the previous build bit for bit over six rates and both precisions.

The [forecast tests](dsp/src/filters/holt.rs) measure the response to independent sample and trend values. Across 10,302 tunings the one-frame map of a single stage reduces energy on silence in normalized coordinates. A [C++ calculation](validation/src/corrections/retuning/holt.rs) solves the recurrence for a sinusoid to check the gain of the later stages. The Rust implementation uses squared magnitudes and updates only when the tuning changes.

## Changes to internal signal levels

The [native tests](validation/host/tests/native/control_levels.rs) change Saturate or Cheapness in Coils2, Distance in Distance and Freq in DarkNoise. All three failed on the previous build. At fixed settings with Dry/Wet moving, 12,558,240 stereo frames matched that build bit for bit in both precisions over six rates.

For Distance and Coils2, each case supplied a 1,024-frame input followed by 8,192 silent frames. The sweep used alternating samples, sines at two frequencies, a single impulse or a constant. Both precisions ran at 44.1, 96 and 192 kHz.

| Control change | Trials | Old tails at or above full scale | New tails at or above full scale | Largest old peak | Largest new peak |
| --- | ---: | ---: | ---: | ---: | ---: |
| Coils2 Saturate | 4,320 | 354 | 0 | 2.081 | 0.261 |
| Coils2 Cheapness | 5,760 | 10 | 0 | 1.227 | 0.269 |
| Coils2 both controls | 5,760 | 524 | 0 | 2.092 | 0.269 |
| Distance | 1,440 | 56 | 6 | 8.887 | 1.043 |

All six remaining Distance peaks followed an output that had already exceeded full scale. In a separate 96 kHz Coils2 regression, reducing Saturate after a constant input of 0.0001 used to produce a peak above 1.61. It now stays below 0.00021.

DarkNoise generated its own input at 44.1 kHz. Of 336 downward Freq changes, 188 produced at least one sample at or above full scale in the next 16,384 frames. The new count was zero and the highest peak fell from 22.49 to 0.627. For the 96 sweeps to the lowest setting, the largest absolute channel mean over the following 65,536 frames fell from 0.227 to 0.00147. The [reservoir test](plugins/dark_noise/src/lib.rs) checks the running sum through repeated changes and exercises the maximum random value.

## Driven X and Z filters

The [native tests](validation/host/tests/native/driven_filters.rs) change Freq after an impulse and check that both channels keep a quiet tail. They also run XBandpass at maximum Nuke on digital silence. Both tests failed on the previous build. At 96 kHz, an impulse of 0.125 followed by a sweep from Freq 1 to 0 produced a peak of 32.62. The corrected peak was 0.131 or less. With silence throughout, the old peak was 0.366. The corrected output was zero in double precision and below 5.45e-8 with single-precision dither.

A separate VST3 sweep used 1,024 frames of alternating samples, a sine, an impulse or a constant, followed by 8,192 silent frames. Of 14,400 cases at 44.1, 96 and 192 kHz, 12,480 changed the cutoff. When the output before the change peaked below 0.5, 844 of 11,850 tails reached full scale in the old build and none did in the new build. Four tails still exceeded full scale across the entire sweep. All four had already exceeded full scale while the input was active.

At fixed tuning, 33,488,640 stereo frames matched the old build bit for bit at six rates in both precisions with Dry/Wet or Output moving. For XBandpass this comparison used nonzero inputs because its silence handling changed. The [reference host](validation/src/corrections/retuning/driven.rs) checks both reconstructed delays against an independent solution before processing the next block. In the high-pass filters it also fixes the rounding order because a last-bit change before hard clipping grew to 0.00015 in the 96 kHz test.

## Biquad retuning

[Native tests](validation/host/tests/native/retuning.rs) switch from low-pass to notch on silence in Biquad, BiquadDouble, BiquadOneHalf, BiquadStereo and BiquadTriple. They also raise Q between blocks in a three-stage high-pass. Both regressions failed on the previous build. The [state test](dsp/src/filters/retune.rs) checks changes between 36 settings, including both frequency extremes, in all four modes.

In a separate sweep, each input lasted 1,024 frames at 44.1 kHz. A three-block silent tail followed. Of 28,800 cases, 25,360 changed a filter control. The old build reached its output ceiling in 5,558 of those cases. The new build did so in 615, all of which also clipped before. When the output while the input was active stayed below 0.4, the number fell from 4,540 to zero in 23,911 retunings. A high-Q cascade can still clip with the controls held fixed.

With only the wet mix moving, 7,200 renders at six rates and both precisions matched the preceding build bit for bit over 20,930,400 stereo frames. In the corrected C++ comparison the maximum double error was below 5e-14. The single-precision and original AU cases matched exactly.

## Preponderant

The [retuning test](validation/host/tests/native/retuning.rs) plays a tone at the center of each band, then changes frequency or resonance at the start of silence. A separate sweep used 2,048 frames of sine and cosine at 0.125 peak followed by 8,192 frames of silence. Six rates, both precisions, three bands, six frequencies, three resonance settings and five transitions gave 3,240 cases. Before the fix, 1,008 tails exceeded full scale, with a maximum of 121.72. The largest corrected tail was below 0.697. Hotter inputs can still exceed full scale.

With gain balancing removed, a single band could still amplify the stored signal after retuning. The [filter tests](dsp/src/filters/integrator.rs) check that changing the tuning on silence cannot increase the sum of the squared integrator values. They also compare fixed settings against the original biquad. A separate C++ implementation steps both integrators for each sample. The Rust kernel prepares the update once per block.

## Dry signal timing

The [dry signal tests](validation/host/tests/native/dry_paths.rs) check the first frames after changing Dry/Wet, keep the effect running during dry passages and verify SampleUndelay against the latency it reports. All three failed with the previous build.

In separate signed renders, six amps and both doublers received impulses at every phase of the internal clock. At 88.2–192 kHz, 480 of 720 dry impulses disappeared and the others returned with the wrong timing or amplitude. The new build passed all 720 and all 80 checks at 44.1 and 48 kHz. The maximum error was below 6e-8 after accounting for Output. All 320 fully wet renders matched bit for bit. The largest difference in the amp automation schedules at 44.1 and 48 kHz was 4.45e-16.

SampleUndelay passed 2,700 checks at nine rates, including 46,560 Hz. Each case exercised two impulses across a buffer wrap with one of five mix settings. The previous build failed all 1,620 checks with a dry contribution. At 46,560 Hz it also returned the fully wet zero offset one frame early. The maximum corrected error was below 6e-8.

## GlitchShifter and TripleSpread

The [pitch tests](validation/host/tests/native/pitch.rs) check centered impulses, retuning into silence, overload and splice timing. All five failed before the correction and passed afterward. In a separate sweep, 48 of 48 centered impulses produced a second attack above 0.1 in the previous build. None did after the fix. After 68,000 silent frames at maximum Tighten, widening the window replayed old audio in 96 of 144 trials. The new maximum was 5e-8.

On alternating input at 44.1 kHz with feedback off, the former output reached ±4 in 36 of 240 trials at 0.125 and 134 of 240 at 0.9. Maximum levels including the return to silence were 0.149 and 1.068 in the new build. These are measured peaks for the tested signals.

A 220 Hz sine at 0.25 tested all 25 Note positions, Trim endpoints and opposing Spread voices. In 1,056 steady sections at six rates in both precisions, the frequency from rising zero crossings was within 0.00002 Hz of the target. The largest step during the later part of those renders fell from 0.363 to 0.046. Short windows still produce the intended audible splices.

## Pitch splices and feedback

The [modulation tests](validation/host/tests/native/modulation.rs) check delay timing, read-head changes, alternating input and maximum feedback. At 44.1 kHz with Detune centered, a 0.25 impulse used to produce two peaks, 0.244 at frame 1 and 0.264 at frame 2,300. The new reader produced one peak of 0.218 at frame 1. In 360 Doublelay checks with independent delays, every first attack stayed on time. The largest peak from 1,800 internal frames after each attack to the end of the render fell from 0.2643 to below 1e-7.

On a sine peaking at 0.25 with a period of 250 internal frames, the largest single step fell from 0.4685 to 0.00644. Both doublers were tested in both precisions at six rates. The timing checks also cover the extra interpolation period at higher rates.

A separate sweep applied a half-second signal at 0.125 and measured Doublelay for five seconds. The 972 cases included DC, a single impulse, tones from 20 Hz through 10 kHz and an alternating input at 44.1 kHz. The previous maximum exceeded 2,000 during silence. With a 5 Hz low cut and a soft knee on the return, the largest peak was 0.835. Feedback can still sustain pitched echoes at maximum.

Across the nine effects sharing the pre-emphasis filter, the largest peak in the first 1,024 silent frames after a control change fell from 13.642 to 0.503 in 4,608 checks. Different input levels or settings can produce higher peaks.

## DeCrackle timing and polarity

The [native tests](validation/host/tests/native/decrackle.rs) track the first impulse, change Window between uneven blocks and check for audio left in the buffer. The old build reported zero delay, lost 52 of 216 initial impulses and played later ones anywhere from 0 to 434 samples late. Both impulses now match the reported delay in every case. The delay is 99 samples at 44.1 kHz, 108 at 48 kHz, 199 at 88.2 kHz, 217 at 96 kHz, 399 at 176.4 kHz and 434 at 192 kHz. At a given rate only the detector moves.

I compared runs with and without an input at 0.1, followed by 16,384 frames of silence. Restoring Window, Surface or Dry/Wet previously recalled audio in all 120 cases. The worst difference is now below 1e-12. At maximum Window the old envelope step was zero. It could ignore an isolated click or stay stuck on an earlier one. At 44.1 kHz the clicks-only monitor now returns about 0.396 for an isolated 0.8 test click. Playback after leaving the monitor matched uninterrupted playback on all 36 switches.

On a 0.125 sine, the Surface volume estimate used the larger signed sample. Inverting both channels and summing the two outputs left a peak of 0.1875 and revealed a DC bias up to 0.0794. With the larger magnitude, the peak residual stayed below 3e-8 in 576 checks across six rates, two precisions, four frequencies, three stereo balances and four Surface settings.

## Filter sweeps and changes in drive

The [native control tests](validation/host/tests/native/control_tails.rs) change one setting as the input stops. The left channel switches from a sine to alternating samples at 0.125. The right channel ends on a different sine. Each control in a separate sweep of 20 processors took 12 steps at six rates and both precisions, for 34,848 cases. These are the largest absolute samples in the first 1,024 frames of silence for each control.

| Control | Before | After |
| --- | ---: | ---: |
| Isolator2 Freq | 455.087 | 0.171 |
| Isolator3 Q | 0.955 | 0.174 |
| ConsoleXBuss Highpas | 5.347 | 0.115 |
| ConsoleXBuss Top dB | 266.753 | 0.084 |
| ConsoleXPre Top dB | 158.214 | 0.050 |
| Discontinuity Top dB | 248.517 | 0.079 |
| ConsoleHPre More | 1.082 | 0.248 |
| Baxandall2 Bass | 17.931 | 1.854 |

The worst old Baxandall2 step, from 0.000051 to 1, now peaks at 0.123. The largest remaining tail followed a 1.955 peak with Bass at +24 dB and almost no change in that setting. Real EQ boosts can exceed full scale.

At steady settings, 1,122 of 1,440 paired renders matched bit for bit. The largest absolute difference was `6.4e-12` in double and `7.46e-9` in float. The [integrator tests](dsp/src/filters/integrator.rs) also compare both pass types to the direct biquads and check that a silent stage cannot gain energy as its poles move. The [delay test](dsp/src/propagation.rs) reads two taps written at different gains across a wrap.

## BezEQ2 band levels

The [delay tests](validation/host/tests/native/delay_history.rs) change Mid from just above the original division threshold to full gain. I also checked 72 switches with a 0.125 alternating input followed by silence, six rates and both precisions. The largest absolute sample on raising Mid fell from 5,446.596 to 0.250431. Setting Mid to zero still passes highs. The first sample now survives with both crossovers at their shortest delays.

After an input at 0.1 and 16,384 silent frames at shorter delay settings, 48 crossover changes previously replayed that input. In the new builds every return matched a silence-only render. Both precisions matched the corrected C++ reference exactly. Before 0.2.0 the combined delay at 44.1 kHz ranged from zero to 4,094 samples. In 0.2.0 the flat path instead keeps the duration of 4,094 samples at 44.1 kHz. At the session rate, round that duration to the nearest frame and add the conversion delay reported by the plug-in. Sweep both crossovers with equal gains and check for one unchanged delayed impulse.

## Clipper timing and dry paths

The [timing tests](validation/host/tests/native/clip_timing.rs) send different controls on successive frames, switch clipping depth after the signal ends and compare whole blocks to three-frame chunks. ADClip8 previously reported zero latency. Its actual delays in menu order were 1, 1, 0, 2, 3, 4, 5 and 6 frames. After an input at 0.2 in Apothes and 32,000 silent frames in Normal, returning to Apothes replayed five frames at 0.19551. The rebuilt output matched the silence-only control.

Pop2 used to split a 0.125 impulse into two samples of about 0.0625 at half mix with Compres at zero and Drive at one. At these settings the dry and wet paths now agree. The test checks every sample of an alternating signal across five mix settings.

All 108 impulse comparisons in both precisions at six rates agreed with host latency. After alignment, all 216 double-precision renders at fixed controls matched the old audio exactly. The 48 float renders without a timing shift also matched exactly. The other 168 use a different point in the float dither sequence. On the overdriven test signal the largest difference was 0.00000191. The [corrected C++ comparisons](validation/README.md#auditing-behavior-changes) passed all 24 cases with a peak difference of 2.23e-16 or less.

## Quantizer and monitor switches

The [mode tests](validation/host/tests/native/mode_changes.rs) compare both channels across all 36 StudioTan transitions. With an input of 0.0125 the first output on switching from ST 24 to ST 16 reached 1.0. The pending sample now keeps its level. All six modes deliver the previous frame. With a constant 0.5 input for 524,288 frames, DMT 16 ended at 0.55499 before the feedback correction and 0.5 afterward. The tests also check steady signals and 20 Hz, 440 Hz and 22.05 kHz tones against the original delayed input.

For Ditherbox I rendered all 625 pairs of menu choices in both precisions at six rates on digital silence. Of 7,500 switches, 24 reached full scale and 24 more exceeded 0.01. The new maximum was 0.00006104, two 16-bit steps. The three Monitoring versions also passed all 10,404 silent switches below 0.0001. Monitoring previously replayed a peak of 0.5666 when I sent audio through Subs, switched modes for a long silence and returned to Subs. The regression checks for peaks below 0.00001 in the first 2,048 frames after returning.

All 984 fixed-setting renders for Ditherbox, the three Monitoring versions, SlewOnly and Silhouette matched the baseline sample for sample. This included ring wraps and resets. StudioTan intentionally changes the error feedback and NJAD timing. Both precisions of all seven processors matched the [corrected C++ hosts](validation/src/corrections/listening.rs) exactly.

## Host buffer checks

With a short final output channel, the original [PurestGain](plugins/purest_gain/) and [ToTape9Mono](plugins/to_tape9_mono/) AUs called a deliberately unavailable input callback. The [native host](validation/host/src/au/native.rs) received `-10863` from the source instead of the expected format error `-10868`. Both rebuilt AUs returned the format error without reading input.

The [AU tests](au/src/render/tests.rs) count source calls for malformed destinations and automation outside a shorter block. They also change an output header during the callback. The [VST3 tests](vst3/src/processor.rs) check misaligned addresses from the bus table down to a single channel, then process a valid block to check the dry history. The [DeRez quantization check](validation/host/tests/native/float_range.rs) runs through the native float interface.

## Shared plug-in declaration

All 546 stereo and 24 mono crates kept their original kernel types and metadata when adopting [`plugin!`](dsp/src/descriptor.rs). Compiling [Balanced](plugins/balanced/src/lib.rs) with the opposite channel layout or an extra parameter still failed at compile time.

I compared all 1,140 signed executables with the previous build on the same Mac. Every file kept its size and every machine instruction matched. The only differences in the Mach-O sections were 1,518 source line numbers for diagnostics. Each pointed to the same file, source text and column after the change. The build UUIDs and signatures changed.

## Standalone library migration

The metadata-only catalog produced the same 411,554 bytes of JSON as `c0a54b34e`. Neither the documentation exporter nor the packaging tool depends on a processor crate. Each of the 570 AU libraries and 570 VST3 libraries had only the expected [compiler inputs](packaging/src/build.rs) and [exports](packaging/src/bundle.rs). Both archives matched the staged binaries.

I first checked eight processors spanning fixed and variable latency, mono and stereo, clipping, gain, silence and controls with discrete choices. I then compared all 570 AU and VST3 bundles to the previous Rust implementations. The [schedule](validation/src/schedule.rs) exercised 64 blocks per rate at 44.1, 48, 88.2, 96, 132.3 and 192 kHz, followed by reset and replay. All 10,260 streams matched the previous processors at the host boundary. In the 6,840 VST3 streams, the existing adapter converted 2,025,224 negative zeros and 32,562 subnormals to positive zero. This explained every difference from the raw Rust sample bits. Reported latency matched on every block.

Each [processor test executable](validation/src/checks.rs) also compared the signed bundles with its own Rust kernel. All 1,140 checks passed. The [float comparison](validation/host/tests/formats.rs) found identical AU and VST3 sample bits before and after reset. The [native tests](validation/host/tests/native/) passed the seven-rate automation sweep and 512-block stress run. Apple’s `auval` passed all 570 installed Audio Units. These are offline checks and do not measure listening quality or DAW callback deadlines.

Both the debug libraries and the signed release bundles passed the [C++ audio comparison](#c-audio-comparison).

## Silence and retuning in the console strips

The [console tests](validation/host/tests/native/console_history.rs) exercise flat EQ, tape bypass, crossfades, frequency steps and digital silence on one or both channels. In a separate set of 320 renders at 44.1 and 192 kHz in both precisions, one instance received audio and another received silence. After 65,536 silent frames the largest difference as controls returned fell from 10.489 to below 0.000000056. The largest absolute peak during that return was below 0.0000008. A further 48 cases set both low frequency controls to 0, 0.00001 or 0.005. The largest difference on reopening fell from 3.449 to below 0.000000001. An audible cutoff still allows the filter to ring.

At positive Crush settings, rounding down even a tiny negative sample can produce a whole quantizer step. The [Crush bank](dsp/src/filters/crush.rs) checks the original input separately for each channel. Once the signal drops below the input guard, it waits 256 frames and fades the quantized drive over 512 frames. The output resonator finishes ringing. The first real sample immediately restores the full drive. Low-level noise on a recording can still become loud.

With zero input, switching frequency between endpoints every 1 to 32 frames produced a peak of 224.15 in HipCrush. With blocks from 1 to 128 frames the X2 crossovers reached 15.86 in ConsoleX2Pre. The new worst peaks in the same tests were below 0.00000012 and 0.000004 respectively. With a 0.9 impulse ConsoleX2Pre still reached 11.16. The two filter tests also compare 12,000 samples of retuning against independent trapezoidal integrators based on [Andrew Simper’s derivation](https://cytomic.com/files/dsp/SvfLinearTrapezoidalSin.pdf).

Against the previous build, 84 of 6,840 optimized renders changed, confined to HipCrush, ConsoleHChannel, ConsoleHPre, ConsoleX2Channel, ConsoleX2Pre, ConsoleX2Buss and X2Buss. Latency and reset checks passed throughout. The separate flat-EQ test also exercises ConsoleHBuss.

## Tape controls across pauses and changes in drive

The [tape tests](validation/host/tests/native/tape_decay.rs) send audio, turn a stage off for 65,536 silent frames and restore it with silence still coming in. In a separate render at 44.1 and 192 kHz I compared both precisions against an instance that received silence throughout.

| Control restored | Largest difference before the fix |
| --- | ---: |
| Flutter | 0.790 |
| HeadBmp | 0.555 |
| Bias | 0.314 |
| DecAmt on ToTape7 and ToTape7Mono | 0.221 |
| EncAmt on ToTape7 and ToTape7Mono | 0.192 |

All 112 off-and-on comparisons matched the silent control for the next 4,096 frames. At zero Flutter the delay keeps recording, with its phase and random sequence paused. After 2,048 inactive frames Bias and HeadBmp discard their stored audio. The split-band filter releases its low end even with HeadBmp at zero.

At minimum Bias each stage could hold a small DC offset as the new sample's weight fell toward zero. Below one 16-bit step the blend now follows the input more closely. In 336 comparisons of the six tape processors and TapeBias, I varied Bias, rate, precision and the input level after a loud passage. After 65,536 frames the difference from an unprimed processor fell from 0.000114 to below 1e-12 on silence and on a 0.00001-peak signal. Stronger signals can still exhibit the long decay of underbias.

The [gain regression](validation/host/tests/native/precision.rs) compares the left channel of ToTape9 and ToTape9Mono with Flutter and HeadBmp off. Only the upstream mono AU applied Input a second time after hysteresis. With a 0.001-peak signal at 48 kHz, removing that stage changed RMS level by +27.96 dB at 0.1, +12.04 dB at 0.25, 0 dB at 0.5 and −12.04 dB at 1. These are signal-dependent changes. Across 360 mono and stereo comparisons of versions 7–9, the largest difference after the fix was below 5.45e-8.

## Bass and tape filters after automation

The [subsonic tests](validation/host/tests/native/subsonic.rs) cover sustained signals, clearing and reopening controls, and the transition from loud to quiet input. The 26 filter memories now decay with the resonators as the input envelope drops below one 16-bit step. FromTape also releases nearly closed filters while audio passes through. ToTape5 ages unused head delay slots after 2,048 frames.

For the 192 kHz cases below I compared 16,384 frames of stereo audio followed by 131,072 silent frames against a silent run with identical controls. The tones peaked at 0.8 on the left and 0.66 on the right.

| Change during silence | Previous peak difference from silence |
| --- | ---: |
| BassAmp, restore Dub and Sub | 1.091 |
| Deckwrecka, restore Wreck | 0.053 |
| FromTape, keep Weight at maximum | 0.921 |
| FromTape, keep Softer at maximum | 0.252 |
| ToTape5, restore Fatter | 0.720 |

Across 80 comparisons at 44.1 and 192 kHz, both precisions and five settings per effect, the difference was below 1e-12 over the last 4,096 frames of the pause and the following 8,192 frames. In a separate 192 kHz test at maximum settings, ToTape5's output on a 0.00001-peak tone after a loud signal fell from 0.0666 to 0.00184. The same quiet tone without the preceding loud signal peaked at 0.00183. Extreme settings still need headroom. With a 0.9-peak signal ToTape5 reached 12.19 both before and after the change.

All 240 comparisons across five buffer sizes, six rates and two precisions matched exactly. The 48 optimized renders that changed all belonged to these four processors. No latency changed.

## Bass resonance after the input stops

The [bass tests](validation/host/tests/native/bass.rs) cover sustained bass, raising the output as the input stops, quiet opposite inputs and closing both FathomFive inputs. I also compared a 32,768-frame signal followed by 262,144 silent frames with an otherwise identical silent run. Each processor ran with seven control patterns, two levels, two rates and both precisions.

- **BassKit** could get louder during the pause. At 192 kHz the 0.9-peak signal played at the defaults. On the first silent block I set Drive, BassOut and SubOut to maximum and Voicing to minimum. The peak during the pause fell from 13.25 to 3.26. All 56 runs matched the silent comparison from frame 16,384 of the pause. The highest peak across all settings was 4.60.
- **FathomFive** stepped past zero each time the DC correction exceeded the remaining signal. At 44.1 kHz and maximum controls, a silent run still produced a peak of 0.000614 in the last 16,384 of 524,288 frames after a 16,384-frame lead-in. Tapering the step and clearing tiny filter histories brought that peak to zero. The largest difference from the silent comparison after 16,384 frames in the 56 runs was below 0.000000005.

In 6,840 optimized renders, only the 24 BassKit and FathomFive cases changed. DubSub and DubCenter stayed bit exact with the shared octave divider, gate and oscillator. All latencies stayed the same.

## Control behavior at single and double precision

Six [precision tests](validation/host/tests/native/precision.rs) and a [bass release test](validation/host/tests/native/bass.rs) failed on the previous code. I also compared the output of both precisions on the same float inputs in 257-frame calls, with 11 settings, six rates and two levels per processor. Of 1,188 comparisons, 636 previously differed by more than 0.00001. None do now. The largest remaining absolute difference was 0.00000128. DustBunny matched bit for bit. Highpass2 and VerbThic were included as checks on the shared code.

| Processor | Symptom | Change |
| --- | --- | --- |
| DubSub | In double precision the three output levels were squared and could never invert. At the default the wet output peaked at 0.68 in the 48 kHz test. | Apply the same signed gains as DubCenter. At center the double output is zero. The float path retains its dither. |
| Lowpass2 | With cutoff at zero, Sft/Hrd could pass a peak of 0.869 in double precision. | Both methods pass the selected cutoff to the cascade. |
| VerbTiny | At 48 kHz the fully wet output peaked at 3.207 in single precision and 1.603 in double precision. | Use the original AU and float wet gain for both. |
| Compresaturator | Expand displayed 1,250 samples and used 625 in the float path. | Apply the same square law and 50-sample minimum to processing and display. |
| DustBunny | Widening a float leaves zero bits under the mask in the low word of a double. | Inspect the original float word for both the input and the interpolated sample. |
| Tape | The float path left the residual and head bump at full level when cutting Slam. | Follow the AU and double path. Cut before filtering and boost inside saturation. |

In 432 additional tests of DubSub and DubCenter, I compared a signal followed by silence with a silent run using the same controls. At 192 kHz with 0.9 peak input, both Voice controls at zero and all other controls at maximum, DubSub reached 90.48 in the float path. During the last 65,536 of 262,144 silent frames it still differed from the silent run by 22.37. The corrected peak was 10.88, with no difference over the final 65,536 frames. Across the sweep the difference after 4,096 silent frames was at most 0.000000055. These processors can still exceed full scale.

Only 54 of 6,840 optimized renders changed across the seven affected processors. All latencies matched.

## Repeat timing and decay

[The continuity tests](validation/host/tests/native/continuity.rs) compare a render in 1,024-frame calls with splits of 1, 31 and 257 frames. The first differences before the fixes landed at frame 2,536 in NonlinearSpace, 3,417 in kCosmos and 21,965 in PitchDelay.

For longer tests I rendered two tones per channel followed by silence for a total of 65,536 frames. Each processor ran at six rates, six settings and both precisions. The table gives the largest absolute difference when only the buffer size changed.

| Processor | Reference buffer | Other buffers | Differences above 1e-7 before | Peak difference before | After |
| --- | ---: | --- | ---: | ---: | ---: |
| PitchDelay | 1 | 32, 127, 512, 2,048 | 224/288 | 0.712 | 0 |
| TapeDelay2 | 1 | 32, 127, 512, 2,048 | 0/288 | 0 | 0 |
| NonlinearSpace | 256 | 1, 32, 127, 512, 2,048 | 300/360 | 3.800 | 0 |
| kCosmos | 256 | 1, 32, 127, 512, 2,048 | 360/360 | 0.512 | 0 |

After reset, all 432 NonlinearSpace renders matched the old 256-frame render bit for bit. With the other controls at default and Nonlin fully positive, the final 16,384 frames at 44.1 kHz measured 0.103 RMS. The old one-frame and 2,048-frame results were 0.042 and 0.227.

Across 6,840 optimized renders, 19 changed in PitchDelay, NonlinearSpace and kCosmos. All reported latencies matched. A separate 570-processor sweep found 37 remaining differences above 1e-7 in ConsoleR, ConsoleRMono, Dynamics4Mono and Meltdown. Those processors measure the peak of the host block. Their behavior is unchanged.

## Delay history under automation

The [delay tests](validation/host/tests/native/delay_history.rs) check what happens at zero offset, at a change of direction and when a short delay grows again. In Golem I switched between microphones and moved away from zero Offset. In Wider I moved Center away from Width. The controls after the switch matched a second instance that had used the new delay all along. All 1,728 comparisons at six rates and both precisions now match exactly. Previously, Golem could read the opposite channel or lose buffered audio, and Wider could lose a side transient. The largest differences were 0.405 and 0.476 respectively.

With ChorusEnsemble fully wet and Range at 0, 0.015 or 0.04, a 0.25 click repeated near sample 8,175 in all 540 checks. The largest late peak fell from 0.2443 to below 0.000438. Another 360 cases at 0.1 and 0.5 had no such repeat in either build.

I compared pairs of renders with and without an earlier signal in Golem, Wider, StereoEnsemble, Disintegrate and TakeCare. After 65,536 silent frames, 360 of 528 pairs had differed by more than `1e-7`. All now match exactly. Reopening Buffer in TakeCare after 1,048,576 silent frames with Regen off previously returned up to 0.4621. All 48 cases now match the silent control. At maximum Filter, Disintegrate still holds the first sample, then releases its output. A 0.5 test signal previously stayed at 0.5 through 131,072 silent frames.

The optimized comparison found 64 changed renders across these six processors. The other 6,776 matched bit for bit, including the related changes in ADT, Chorus, CStrip, Ensemble, StereoChorus and Vibrato. Latencies matched throughout. The C++ comparison keeps the original write directions and independent delay arrays where the Rust code uses one stereo history.

## Bass gain and reactivated stages

The [SubTight regression](validation/host/tests/native/idle_stages.rs) raises Steep from minimum to maximum at the end of a 54 Hz tone with Trim at its default. At 44.1 kHz in double precision, a 0.0001-peak tone left a peak of 1.109 in the silence that followed. The new peak is below 0.000026. At 0.1 input the peak fell from 4.0 to 0.0272 or less. Each additional stage doubles the small-signal gain at DC. The input already accounts for the selected slope. Stored audio now loses a factor of two for each added stage.

I compared 2,592 runs at six rates in both precisions with blocks of 1, 7, 32, 127, 512 and 1,024 frames. The control stayed at maximum, alternated endpoints, swept or jumped to pseudorandom settings. All 648 fixed runs had identical peaks and energy. At default Trim with 0.1-peak input, 192 of 216 moving runs exceeded full scale before the change and none after it. The new maximum was 0.2893 or less. At maximum Trim, 50 of 216 moving runs still exceeded full scale. Both fixed and moving settings reached 2.928 in this test.

Across 1,440 [depth and window comparisons](validation/host/tests/native/idle_stages.rs) in 14 processors, I compared the same render with and without a preceding signal. After 16,384 silent frames, 1,408 differences exceeded `1e-7`. The new maximum is below `5.42e-8`. All 288 separate [BiquadHiLo comparisons](plugins/biquad_hi_lo/src/lib.rs) now match exactly. The previous peaks were 0.5636 for the high-pass and 0.4807 for the low-pass. A short bypass still clears just the first of the three sections.

The shared bass filter clears its remaining state before reaching subnormal values. In the optimized ClearCoat comparison, 64 samples at 192 kHz in double precision changed from at most `3.17e-321` in magnitude to zero. The console and plate renders matched bit for bit. In total, 181 of 6,840 renders changed across 16 processors. Latencies matched throughout.

## Smoothing and inactive filter stages

I compared one uninterrupted call per control change against calls of 1, 32, 127 and 512 frames. The signal and automation were identical at six rates in both precisions. In Capacitor, Capacitor2, VoiceTrick and Tremolo, 48 of 192 starts and 576 of 672 later moves differed by more than `1e-7`. The largest difference was 0.08365 or less. All 864 comparisons now match exactly. The [continuity tests](validation/host/tests/native/continuity.rs) check both the loaded settings and later changes.

I also closed a cutoff while the input was still active and then rendered 131,072 silent frames. Across AngleFilter, the two Capacitors and VoiceTrick, all 288 cases previously held a peak above `1e-7` in the last 4,096 frames. The highest peak fell from 0.125 to below `5.45e-8`. In 72 additional [CStrip2 cutoff tests](validation/host/tests/native/closed_filters.rs), the largest peak fell from 0.29236 to below `5.45e-8`.

In the [idle history tests](validation/host/tests/native/idle_stages.rs), a stage can pause briefly and still resume with the same feedback. After 2,048 inactive frames, the stage discards its history on re-entry. Each stage has its own timer. ZRegion2 keeps interpolating its tuning even while a section is idle.

For the 15 X and Z filters, I compared runs with and without a preceding signal, varying the reduced depth, the first block length, the sample rate and the precision. Restoring full depth after 16,384 silent frames produced a difference above 0.001 in 1,406 of 1,440 cases. Now none exceed that level. The largest difference fell from 1.455 to 0.000525 or less. After 131,072 silent frames the maximum was below `6.70e-12`. The still-active DC blockers can ring longer than the bypassed stages.

In CStrip, CStrip2 and EQ, all 228 comparisons after a long bypass now match the run without the preceding signal. Switching CStrip2 compression back on during an EQ passage exercises a separate half-rate bank. That difference fell from 0.05835 to zero in 12 additional cases. The tests also check the first sample of each polarity above CStrip's gate threshold and the 700-frame delay after increasing TimeLag from zero.

Of 6,840 optimized renders, only the 276 cases for these 23 processors changed. All latency reports matched.

## Initial output with a loaded preset

The [startup tests](validation/host/tests/native/startup.rs) check 17 more effects at non-default settings. With Output at zero, Dattorro, Donut, Fracture2, Suzan and ZAcidLowpass could pass some of the initial audio. Galactic2 passed dry signal at full Wetness. The tests also check reset.

I rendered 1,024 frames of a 997 Hz cosine at 0.125 peak and compared blocks of 32, 127 and 512 against one-frame calls. Across six rates and both precisions, 1,656 of 2,016 comparisons exceeded `1e-7` before the fix and none after. The largest difference fell from 1.2432 to less than `1.25e-13`. The highest peak in 180 muted cases fell from 0.12443 to less than `5.45e-8`. The same check on the first 1,024 frames of 36 full-wet Galactic2 renders went from 0.09357 to less than `5.45e-8`.

Of 6,840 optimized renders, only 32 starts with 512-frame buffers at 88.2 kHz changed. The Rust snapshot uses a low compressor setting that leaves ChimeyGuitar's detectors inactive. The independent C++ preset exercises all 17 effects. In that test the old first-block behavior differed at 88.2 kHz for each effect in both available precisions. All other rates and all reported latencies matched.

## Console levels at playback start

The [console tests](validation/host/tests/native/startup.rs) cover 26 processors. A fader, input or master loaded at zero could pass audio for the duration of the first buffer. Repeating the test after reset exposed the same issue. The first level now initializes the ramp, and a later move from zero still takes a full block.

I compared one-frame calls with blocks of 32, 127 and 512 frames using a 997 Hz cosine at 0.125 peak. Four control sets, six rates and both precisions gave 3,744 comparisons. Previously 3,492 exceeded `1e-7`. The largest difference fell from 2.379 to `2.30e-14` or less. All 936 muted cases used to exceed `1e-6`. The largest remaining output was `5.45e-8` or less.

The original Mac AU and single-precision VST of [X2Buss](plugins/x2_buss/src/lib.rs) take a regular stereo mix. Only the double-precision VST applied a console decoder first. After 1,024 silent frames, a 0.25 click came back at 0.16289 in double precision and 0.25 in single precision. It now measures 0.25 in both at all six rates. The separate ConsoleX2Buss processor retains its decoder.

Of 6,840 optimized renders, only the 52 starts with 512-frame buffers for these processors and five other double-precision X2Buss cases changed. All reported latencies matched. The shared pan law retains its original rounded angle. The ConsoleLA limiter still clamps its stored output after calculating the signal. ConsoleMC and ConsoleMD use the unclamped previous output to measure the next change.

## First buffer of a filter

The [filter regression](validation/host/tests/native/retuning.rs) sends a click at the first frame after a reset. Previously the response depended on the first buffer length. At 44.1 kHz, a 0.125 click through YLowpass peaked at 0.02003 with one-frame calls and 0.00000272 with 256-frame calls. The output now peaks at 0.02003 in both cases.

A separate sweep tested Isolator2, Isolator3, the four smoothed Y filters and the five second-generation Z filters. It compared an impulse and a 997 Hz cosine with one-frame calls against blocks of 32, 127, 256, 512 and 2,048 frames. With default and alternate controls, both precisions and five rates, 2,100 of 2,200 comparisons exceeded `1e-7` before the fix. None do now. The largest difference fell from 0.7933 to `7.46e-9` or less. Interpolating equal coefficients can still round the last bit differently.

The previous Rust and C++ comparisons started every render with a single frame, which finished the unwanted fade immediately. All 5,700 Rust renders and the 110 original C++ cases for these filters matched at the old settings. Both tools now also start a fresh instance with 512 frames at 88.2 kHz and non-default controls. That case caught all 11 differences from upstream in each precision. The original five rates retain their existing schedules.

## Startup levels and console compression

The [startup regressions](validation/host/tests/native/console_filters.rs) check an immediate transient, the first transient after reset, and opening a fader that starts at zero. At 44.1 and 192 kHz a 0.125 click vanished on startup in ConsoleR, ConsoleX3, their mono versions, all four PurestConsole4 variants, Spiral3 and Weave. TapeHack3 passed the dry click even at full wet. With initial control histories set from the first block, the left channel of ConsoleR now starts at 0.1941 and ConsoleX3 at 0.1946. Both match the click after silence. Later fader changes still follow the smoothing clock.

A separate comparison gave ConsoleX3 and ConsoleX3Mono 16,384 silent frames, then a cosine at 0.92 peak. Identical signals and controls were split into blocks of 1, 32, 127 or 512 samples and compared with blocks of 2,048. The largest sample difference was 0.8092 with fixed controls and 1.0029 with automation. All 384 comparisons now match exactly at 44.1 and 192 kHz in both precisions. The detector, threshold and mix use the same per-sample control values. ConsoleR still uses the peak of each input block by design.

Only the 110 renders for these 11 processors changed in the 5,700-case optimized comparison. The remaining 5,590 renders and all latency values matched bit for bit. The [C++ host](validation/src/corrections/startup.rs) seeds the original three-point histories from the upstream control calculation. In ConsoleRMono at 48 kHz, full-level startup also reached the existing Rust limit on the console curve’s correction. Isolating that limit explained the entire 0.012315 peak difference. The comparison host now applies it in both ConsoleR variants.

## Preset changes during VST3 automation

[Steinberg's guidance](https://forums.steinberg.net/t/clarification-about-icomponent-setstate-and-icomponent-getstate/201878) allows the host to continue processing audio while the UI loads a preset. The [handoff tests](vst3/src/state/presets.rs) cover repeated loads, a failed load, saving before playback, and a preset arriving between two automation intervals. Another test races 4,096 loads against 4,096 reads of a multi-control preset. The audio thread takes a single preset for the block. Switching slots and rendering with the new preset caused no measured Rust allocation or free.

A local native host paused an offline BitShiftGain render while fetching the bypass queue for frame 53 of 257. It loaded a preset with four bits of gain and bypass enabled. The in-flight block still contained an echo of the old bypass value. Previously the left channel jumped from 0.125 to 2.0 and the right from −0.0625 to −1.0. The next block stayed amplified and a saved session had lost the bypass setting.

With the fix both blocks kept the original samples and the saved chunk matched the loaded bytes. The test covered separate 32-bit buffers and in-place 64-bit buffers at all five reference rates. Stream reads transferred up to three bytes and writes up to five bytes per call. It simulated one exact overlap without relying on a thread race.

## Almost closed filters

The [cutoff tests](validation/host/tests/native/closed_filters.rs) check a move from fully open to zero or a small positive value. The new cases exercise 44 control settings at two rates and both precisions. A separate sweep of 43 of these settings at eight positive values used 512 driven frames followed by 131,072 silent frames. In the final 4,096 frames, 696 of 1,376 cases exceeded a peak of 0.0002 before the fix and 94 after. Repeating those 94 cases with 2,097,152 silent frames left eight over threshold, all in Noise with sustained generation enabled.

To separate new noise from old filter history, two instances received the same signal and random sequence. One started with HighCut at 1 and moved to 0.01. The other stayed at 0.01. With maximum Decay, the difference after 131,072 silent frames fell from 0.043945 to less than 0.000000072. All five standard Noise renders match the C++ output exactly.

A regression test put a tone immediately after the control change. Comparing the left channel against an instance that had always used the low cutoff, the peak difference across the last 4,096 samples of the tone fell from 0.4293 to zero in AngleEQ at 44.1 kHz and from 0.3207 to zero in Hermepass at 192 kHz. The tone lasted 65,280 samples. In the optimized comparison, 212 of 5,700 renders changed across 22 processors, with no change in reported latency. Extreme cutoff moves can sound different.

At 132.3 kHz, the old C++ fixtures for ChimeyGuitar, ChimeyGuitar2, PointyGuitar and PunchyGuitar differed by up to 0.000000164. The [temporary reference correction](validation/src/corrections/cuts.rs) applies the same release to both coordinates in the original per-channel loops. The tolerance remains 0.0000001.

## Float range and feedback recovery

The [float tests](validation/host/tests/native/float_range.rs) check both channels in both host precisions during and after the largest finite 32-bit input. A separate offline check covered all 570 effects with four input and control patterns at 44.1 or 192 kHz. Each case ran for 96 blocks of 129 samples. The first two blocks included a spike or sustained overload, then silence and a 0.25 peak tone. Never route this signal to speakers.

Before this change, 321 effects returned nonfinite samples on the single-precision path and ten on the double-precision path. Five still returned invalid samples in block 96. All 4,560 cases now produce finite samples. Finite samples can still be far above full scale.

Eight processors with single-precision histories treat magnitudes above `f32::MAX / 65536` as silence on the affected channel. The limit leaves headroom for internal sums and recirculation. At the limit itself, 64 more runs of 512 blocks remained finite. The BitShiftGain regression also verifies that a valid double-precision result above the float range passes through unchanged.

The prime and complementary tap positions are now calculated at compile time. All 4,157 entries matched the previous five tables, including repeated entries across plug-ins. Ultralight2 and Ultralight3 share predelay timing with separate stereo and mono storage. All 5,700 optimized renders matched the previous revision bit for bit, including latency and reset replay. Both precision paths passed the unchanged C++ reference cases.

## Resonant boosts and nonlinear overload

The [overload tests](validation/host/tests/native/overload.rs) cover both precisions, including dry and half-wet comparisons and a 0.25 peak input below the nonlinear guard thresholds. An offline sweep used 257-frame blocks, seven control settings, six signals and rates of 44.1 and 192 kHz. These are the highest measured absolute samples with a full-scale input.

| Processor | Before | After | Worst trigger |
| --- | ---: | ---: | --- |
| Air3, Air4 | 311.55 | 15.79 | Two positive then two negative samples at 192 kHz |
| Stonefire | 291.35 | 15.78 | Same waveform at 192 kHz |
| ConsoleHPre | 183.14 | 15.65 | Polarity reversal at 192 kHz |
| Parametric | 148.66 | 16.57 | Polarity reversal at 192 kHz |
| BiquadStack | 65.21 | 16.00 | Polarity reversal at 44.1 kHz |
| ChromeOxide | 12.82 | 3.52 | Polarity reversal at 192 kHz |

**These outputs can still clip the next insert.** The two EQs limit only their parallel return. With an intentionally overloaded 256× input, peak output dropped from 211 million to 1,332 in ChromeOxide, from 2.1 million to 256 in Density3, and from 65,792 to 272 in Sweeten. The latter two retain their standard full-scale responses.

After 32 driven blocks and 992 silent blocks, the highest remaining peak through the next 1,048 silent blocks was below 0.000019 across these effects and ConsoleX2Pre. Returning to defaults for another eight silent blocks kept peaks below 0.000001. In the optimized comparison, 46 of 5,700 renders changed across Air3, Air4, Stonefire, ChromeOxide and Parametric. All latency values matched. The C++ reference cases stayed within tolerance without changing their source.

## Cutoff automation and idle poles

At 192 kHz, the [filter tests](validation/host/tests/native/console_filters.rs) feed a steady level, lower the cutoff and switch to silence or a tone. With Hipass at 0.001, Cabs2 still added −0.5 to a 0.125 peak tone after 65,536 frames. At Lowpass 0.01, the output stayed at +0.5. In a longer run of the same test across ten processors and both precisions, the largest silent peak in the last 2,048 frames was below 0.000000082. The largest offset on the tone after moving the high-pass control was below 0.000000001.

Raising LowpasQ or HipassQ after 16,384 silent frames in ConsoleX3 and ConsoleX3Mono could replay a peak of 0.677. The new peak was below 0.00000009. [Stage tests](dsp/src/filters/angle.rs) check that 2,047 idle frames preserve the history and 2,048 retire it.

The extra damping falls to zero at a filter coefficient of 0.00002. The RetroBass test compared eight-second, 0.5 peak sine waves across 26 coefficient settings at 44.1 and 192 kHz. The largest changes in final-second RMS were 0.086 dB at 20 Hz, 0.0281 dB at 50 Hz, 0.0108 dB at 100 Hz and 0.00018 dB at 1 kHz. With a separate 50 Hz input at 0.75 peak and Freq at 0.5, the strongest added harmonics were the third and fifth. Reversing polarity reversed the complete waveform exactly.

In the optimized comparison, 86 of 5,700 renders changed across nine processors. The other 561 matched bit for bit, including RetroBass, whose normal comparison settings stay above the release range. Latency matched throughout.

## Expansion and stacked gain

The [overload tests](validation/host/tests/native/overload.rs) cover the first transient, reset, moderate expansion, clean trim and returning to center for a single frame with either detector active. At 44.1 kHz, with a first input of 0.25, 0 dB trim, maximum Point and minimum Reaction Speed, Point produced 249.997 before the change and 0.999 after it. With the same input and maximum Trim, four EQ boosts, minimum Thresh, maximum Attack and maximum Fader, ConsoleX2Pre produced 1,152 before and 15.944 after.

The shared [curve](dsp/src/clip.rs) stays linear up to a positive knee, then approaches twice the knee with matching slope at the join. Point applies it to the detector ratio with a knee of 2. ConsoleX2Pre applies it to the signed output with a knee of 8. These are deliberate changes to high-gain sounds. **Neither guarantees output below full scale.**

In an offline stress test at 44.1, 96 and 192 kHz, blocks of 1 to 257 frames alternated control extremes or jumped between random values, defaults and endpoints. The input peaked at 0.25. Across both precisions Point's highest output fell from 841.07 to 3.83, ConsoleX2Pre's from 2,102.6 to 15.97. After 1,337,328 silent frames with controls back at defaults, peaks in the last 101 blocks were below 0.000000051. The optimized comparison with the previous revision changed 20 of 5,700 renders, all confined to these two effects. All latency values matched.

## Retuning across host buffers

ResEQ and PocketVerbs used to count host calls to update their response. In [the same passage](validation/host/tests/native/continuity.rs) played in one-frame and 1,024-frame blocks, the first differences occurred at offsets 3 and 4. All three new tests failed against the previous revision. Both precisions now match exactly with 1, 31, 257 and 1,024 frames, including Size moves during a pending change in each of the six reverb modes.

- [ResEQ](plugins/res_eq/src/lib.rs) updates two taps per sample and finishes all 59 in 30 frames. A unit impulse checks each active coefficient from startup through the final reflection. The cursor continues to rotate when the response is current.
- [PocketVerbs](plugins/pocket_verbs/src/lib.rs) initializes every delay before writing the first sample. Later changes visit one stage per sample from Z to A. The lookup table matches the original divisor search for every starting length in each stage. The [reverse allpass test](dsp/src/reverb/delay.rs) compares 80,000 frames of rapid changes and resets against physically clearing the samples already read. It includes repeated lengths, which preserve the full tail.

The table shows the median percentage of available render time over seven alternating runs at 192 kHz. Fixed holds every control at maximum. Switching alternates all normalized controls between zero and one on each call.

| Processor | Frames per call | Fixed before → after | Switching before → after |
| --- | ---: | ---: | ---: |
| PocketVerbs | 1 | 5.05 → 5.84 | 26.41 → 4.35 |
| PocketVerbs | 32 | 4.38 → 4.74 | 3.95 → 3.26 |
| ResEQ | 1 | 1.83 → 0.69 | 1.57 → 1.47 |
| ResEQ | 32 | 0.56 → 0.46 | 0.56 → 1.10 |

Only the 20 optimized renders of these two processors changed across five rates and both precisions. All other samples and all latencies matched, including MV and MV2, which use the same allpass.

## Block continuity

[These tests](validation/host/tests/native/continuity.rs) send two different tones to each channel with one silent block between test signals. After a common first block, they compare 1,024-frame buffers with chunks of 1, 31 and 257 frames at steady settings. All six processors now return identical samples in each precision. Genuine changes to Fracture2 Drive still ramp across the block.

In a separate 24-block comparison, switching from 1,024 frames to one changed Surge and SurgeMono by as much as 1.94 at 44.1 kHz and PurestWarm2 by 0.54 at 192 kHz. The first kCosmos difference above the C++ tolerance at 44.1 kHz fell on frame 15,503, beyond the old test. Its reference now includes 32,768 extra frames of decay.

Of 5,700 optimized renders at five rates, 46 changed across kCosmos, OneCornerClip, PurestWarm2, Surge and SurgeMono. Shape now shares the low-pass code with PurestWarm2 and matched bit for bit. Fracture2 needed a separate steady drive test with a 257-frame buffer to expose the rounding error. All reported latencies matched.

## Level detector windows

[Independent tests](validation/host/tests/native/envelopes.rs) check the recent input levels without relying on the C++ generator. Before the fixes, PowerSag2 at maximum Range and Inv/Wet returned a steady 0.5 input at 0.5. One step below maximum it returned about 0.0078. Now the longest window settles at 0.0078125. A Range change reads the new window on the first frame, including after overload.

[PowerSag2](plugins/power_sag2/src/lib.rs) keeps a tree of stereo sums. Writing one frame updates 14 ancestors. A direct sum test checks every width from 1 to 16,384 before and after wrap. Storage rose from 256 to 512 KiB. In a local optimized benchmark at 192 kHz, alternating all controls between their endpoints took 0.88% of the available time for one-frame calls, up from 0.43%. For 32-frame calls the median was 0.39%, up from 0.15%.

[BrassRider](plugins/brass_rider/src/lib.rs) now removes exactly what each reading added and limits gain at the output. A quiet probe of 0.001 after a dry passage previously returned −0.00262 with the detector disabled and the mix fully wet. It now stays below 0.0000001. PowerSag, Logical4, Cabs and BussColors4 use [leaky detectors](dsp/src/sag.rs) with their own window sizes and discharge rates. When Ratio bypasses a Logical4 stage, the compressor gains and detectors hold. The supply records zero demand, retires the old sample and discharges on every frame. In the [host test](validation/host/tests/native/envelopes.rs), restoring full Ratio after 31,937 or 31,939 quiet frames previously gave 0.10971 or 0.14458 on the same gain lane. Both results now agree within 0.000001. At 192 kHz the longest delay is ten samples. Each stage stores only those ten readings per channel. The C++ reference retains its 499-sample rings.

All four signal regressions failed before the changes and passed afterward. Only these six processors changed across 5,700 optimized renders. Every latency value matched. The 570-processor allocation test also passed during processing, automation and reset.

## Reflections and filter history

The [delay tests](validation/host/tests/native/delay_history.rs) failed in seven ways before these fixes. BrightAmbience returned no reflections when a click fell on its first frame or the old wrap point. Moving the click one frame later restored all 17 taps at minimum Sustain. The corrected processor returns 17 at each position. ADClip7 preserves the clipped attack for enhancement and keeps the Float32 second difference finite after maximum Boost. NodeDither subtracts the draw generated exactly 100 frames earlier at maximum Node and 44.1 kHz. At maximum Freq and 96 kHz, Hull counts the oldest sample once in its 2,001-frame average.

The two StarChild processors used to retune at each host block. On a 48,000-frame sine input at 44.1 kHz, the difference between 32- and 1,024-frame blocks peaked at 0.092 with Sustain at zero and Grain and Dry/Wet at maximum. The same comparison now gives zero. The tests also compare 31- and 1,024-frame renders in both precisions at 44.1 and 132.3 kHz, and follow the sweep through both turns.

In 5,700 optimized renders against the previous delay fixes, 50 changed across the six corrected processors. All latency values matched. BrightAmbience2 and BrightAmbience3 now share 488 stereo tap pairs, while keeping their original feedback, internal precision and clocks. All their samples matched bit for bit.

The generator now checks the two C++ processing methods separately. Before adding the six signal changes, all 2,214 files from the original and corrected profiles matched their earlier hashes. Neither the tolerance nor the input signals changed.

## Delay history and very quiet inputs

[Melt](plugins/melt/src/lib.rs) and [PurestEcho](plugins/purest_echo/src/lib.rs) each wrote one slot twice as the delay wrapped. With a unit impulse in the first frame, Melt at maximum Depth, minimum Range and full Output and Dry/Wet now returns 0.05 on frame two. The old output was zero. At maximum Time with only Tap 4 turned up, PurestEcho now returns 0.25 at offset 32,668 and 0.5 across the three samples of the echo. The tests cover both channels and both precision paths.

Melt could also turn attenuation into positive feedback. With the same settings and an alternating input of ±256, the first nonfinite output occurred at frame 8,585. A [regression](plugins/melt/src/lib.rs) drives the input at ±4,096, then feeds silence without a reset. Both channels stay finite and fall below 0.0001 in the last seven blocks.

Against `eb6fc24cf`, the optimized Rust comparison changed only Melt and PurestEcho in 5,700 renders at five rates. All latency values and the other 568 processors matched bit for bit, including SampleDelay and SampleUndelay, which also use the shared [history](dsp/src/delay/history.rs).

A separate sweep compared silence with the smallest positive and negative subnormal at each input precision. It covered 570 processors at 44.1 and 192 kHz with defaults, minimum, midpoint and maximum controls. Previously 24 cases differed by more than 0.000001, including a 0.217 step in DeRez. No cases exceeded that threshold after the [Rust entry points](dsp/src/processor.rs) adopted the same precision checks as the plug-in hosts. The [quantizer tests](validation/host/tests/native/catalog.rs) also check exact output bits.

## Window automation in PrimeFIR and Silken

The optimized [Rust comparison](validation/README.md#comparing-rust-revisions) against `275d9a210` matched all 570 processors bit for bit, including latency and reset replay. It covered 5,700 renders of 32,400 frames. All 3,321 corrected C++ cases passed at the existing `1e-7` tolerance. The [filter tests](dsp/src/sinc.rs) also check every window sample against its direct sine calculation, independent audio histories, the longest delay through wraparound and reset after retuning.

The table shows DSP time as a percentage of the available audio time at 192 kHz. Each pair gives the previous and revised medians on this Mac. The input was +0.25 on the left and −0.125 on the right in double precision, with Prime or Silken at maximum.

| Processor and controls | One frame | 32 frames |
| --- | --- | --- |
| PrimeFIR, moving Freq and Window | 128.6% → 79.1% | 16.0% → 13.6% |
| Silken, moving Freq and Window | 90.5% → 47.3% | 13.0% → 11.9% |
| PrimeFIR, all controls at maximum | 12.5% → 13.6% | 13.0% → 12.2% |
| Silken, all controls at maximum | 12.6% → 13.6% | 12.7% → 13.0% |

For block index `i` starting at zero, Freq was `(i % 991) / 990` and Window was `0.82 + 0.07 * ((977 * i) % 991) / 990` with floating-point division. Each build ran three times in alternation. Each run used the median of nine timed batches after one warmup batch, with 2,048 calls per batch for single frames and 512 for 32-frame blocks. These measurements exclude host overhead and do not establish a worst-case deadline. A frequency sweep with a wide window still takes substantial time.

The first instance builds a 3.8 MiB table in about 1.2 to 1.5 ms at setup. Other instances of the same loaded plug-in share it. The last instance releases the table. Render and reset reuse the table without locking, allocation or reference counting. Silken's stereo delay now occupies 32 KiB per instance, down from 128 KiB.

## Audio safety after the architecture changes

The optimized [Rust comparison](validation/README.md#comparing-rust-revisions) used `0bdaed344` as its baseline. At 44.1, 48, 96, 132.3 and 192 kHz, each precision processed 64 blocks (32,400 frames) and repeated them after reset. All 570 processors reproduced their own output after reset. Every reported latency matched the previous build. Of 5,700 renders, 593 changed across 61 effects. The remaining 509 effects matched bit for bit, including the new FIR and delay implementations.

Before refreshing the [corrected C++ fixtures](validation/README.md#auditing-behavior-changes), 27 double/AU cases and 26 single cases exceeded `1e-7`. The [comparison below](#c-audio-comparison) separates those corrections from the upstream profile. Neither profile covers every failure. The following regressions exercise the limits directly.

| Probe | Observed before the fix | Required result |
| --- | --- | --- |
| [Close a filter](validation/host/tests/native/closed_filters.rs) after 512 frames of a half-scale signal | Lowpass2 held 0.346 at an extreme tightness setting. XLowpass repeated an alternating 0.364 at 44.1 kHz. | The last 512 of 16,384 silent frames peak below 0.0002 on both channels at 44.1 and 192 kHz. |
| [Reopen a stage](validation/host/tests/native/idle_stages.rs) or [close a tape filter](validation/host/tests/native/tape_decay.rs) | Inactive poles could replay stored audio. Tape emphasis could keep the last low band audible. | A long pause retires dormant stages. Endpoint changes let stored samples decay. |
| [Start in silence, then drive the other channel](validation/host/tests/native/automation.rs) | Creature reached 0.997 on silence at maximum Drive and Depth. Distance2 produced a 0.123 offset at maximum settings. | The silent channel stays below `1e-7` in both precisions. |
| [Overload Thunder](validation/host/tests/native/automation.rs) and [Galactic2](plugins/galactic2/src/lib.rs) | Extreme input sent a cubic resonator or feedback filter out of range. | The internal histories stay finite and recover on silence. |
| [Repeat an AU value](au/src/kernel.rs) or [schedule VST3 bypass](vst3/src/engine.rs) during a BiquadPlus sweep | A future event shortened the smoothing interval and changed earlier samples. | The wet signal matches an uninterrupted render until an actual control change. |

The [allocation check](validation/src/checks.rs) covers first use, reset, menu changes and one-frame calls at 192 kHz. The [AU](au/src/render/tests.rs) and [VST3](vst3/src/processor.rs) tests also count allocations and frees on host render paths. These checks measure Rust heap activity on the calling thread.

In a local timing probe, repeated one-frame calls at maximum settings used 11% of one sample period for PrimeFIR and 12% for Silken, down from 128% and 138%. Changing both frequency and window on every sample still cost 88% and 71% respectively. Alternating extreme settings took Echojam from 133% to 2% and CreamCoat from 60% to under 1%. These are medians of batches at 192 kHz with no host overhead. They provide no worst-case deadline guarantee.

The processors can exceed full scale. Noise and test generators may intentionally produce output with no input. At maximum Offset and Dither, DitherFloat produced samples of 513 on silence. Use offline renders with monitoring muted for that experiment.

## Filter tuning and host controls

The optimized [Rust comparison](validation/README.md#comparing-rust-revisions) against `843e7c00f` matched all 570 processors bit for bit over 64 blocks per case. Each render covered 32,400 stereo frames at each of five rates (44.1, 48, 96, 132.3 and 192 kHz) in both precisions, followed by an identical replay after reset. Both C++ profiles passed all 3,321 cases at the existing `1e-7` tolerance.

Over 640 blocks (324,000 frames per case), 41 of 42 selected processors matched the same baseline. **Biquad2** first differed at 44.1 kHz in block 119, frame 1,966 (zero-based). Its largest sample difference across all ten cases was 0.00882. Changing only the condition for recalculating the normalization factor in the old code to include frequency changes reproduced every revised sample exactly.

The [Biquad2 regression](plugins/biquad2/src/lib.rs) holds Q at maximum while the filter settles for 64 blocks of 1,024 frames at 44.1 kHz. A jump from minimum to maximum Freq then drove the previous filter nonfinite during an 8,192-frame block at ±0.125. The revised filter stays finite and decays below `1e-5` on silence in both precisions. The normal C++ comparison signal never triggers this failure.

The [control tests](dsp/src/descriptor.rs) also exercise a three-choice menu whose middle bin occupies only `0.8..0.9`. Evenly spaced probes missed its 32-sample delay and reserved only four samples. The new reverse lookup reaches that choice for both text edits and bypass setup. This menu is a test fixture.

## Catalog-wide DSP refactor

Compared with `6526feccc` on the same Mac and toolchain. The [Rust comparator](validation/README.md#comparing-rust-revisions) ran both precisions at 44.1, 48, 96, 132.3 and 192 kHz. Each case covered 32,400 stereo frames and a complete replay after reset. Catalog order and metadata matched.

- **565 of 570** matched bit for bit. BiquadDouble, BiquadStereo, BiquadTriple, Isolator and Isolator3 differed when automated feedback reached the new limits. Removing only those limits in a temporary copy reproduced the original five renders exactly. The optimized build showed the same five differences.
- **80 longer cases** matched bit for bit over 324,000 frames each, including pitch splices, tape and amplifier histories, console filters and reverb tails. The [channel independence](validation/host/tests/native/independent.rs) and [allocation](validation/src/checks.rs) checks passed.
- **All 3,321 upstream cases** passed at the existing `1e-7` tolerance. Peak absolute error was `6.45e-10` or less across 567 double/AU processors and `2.99e-8` or less across 540 single-precision processors. These signals do not exercise every correction.
- The [seven-rate sweep](validation/host/tests/native/automation.rs) passed 159,600 combinations. The [retuning regressions](validation/host/tests/native/retuning.rs) also exercise half-scale input with 11-frame blocks and unequal intervals between cutoff changes. With the previous code, 28 processors returned nonfinite samples in the 11-frame test. These are numerical checks. The outputs can exceed full scale.

At 44.1 kHz, playing 88,199 frames with Time at zero and then one frame at a normalized `0.0005` stalled PitchDelay and TapeDelay2. Both now return on that frame. The [wrap test](dsp/src/delay.rs) checks the exact slots crossed when adding the delay length rounds up to the end of the buffer.

[NonlinearSpace](plugins/nonlinear_space/src/lib.rs) received 90 blocks of 251 samples at +4,096 on the left and −3,072 on the right, followed by 120 silent blocks. The old tail still exceeded `1e11` after 20,000 silent samples. Bounding the stored comb signal keeps that late peak below 1,024 in both precisions without resetting the room.

## DSP state and signal paths

The [hall regression](validation/host/tests/native/cathedral.rs) feeds 8,192 frames at ±4,096 into a fully wet processor at 44.1 kHz, followed by six silent blocks without reset. On `672df5072`, kCathedral, kCathedral2 and kGuitarHall produced nonfinite samples that persisted into silence. Bounding the gain in each sub-bass stage fixed all three in both precisions. This test uses an extreme overload.

After isolating those fixes, the [Rust comparison](validation/README.md#comparing-rust-revisions) matched the earlier implementation bit for bit across all 570 processors. Each precision and sample rate covered 32,400 stereo frames plus a replay after reset. The run checked reported latency and both output channels at 44.1, 48, 96, 132.3 and 192 kHz. Longer runs of 324,000 frames per case matched for 38 effects, including the detuners, consoles and reverb tails.

The [independence test](validation/host/tests/native/independent.rs) changed each input separately on all 24 mono processors and SampleUndelay. The opposite channel remained bit-identical through automation and silence. SampleUndelay’s impulse matched its reported delay at all five rates. The allocation test and the seven-rate automation sweep also passed.

## Plug-in crate migration

Compared all 570 processors with `8de4f87bb`, the last revision before the crate split. The exported catalog matched byte for byte. Each processor rendered three consecutive 257-frame stereo blocks at 44.1 and 96 kHz in both precisions. The first block used the defaults and the next two used different control values. Every output sample matched bit for bit. The separate [seven-rate sweep](validation/host/tests/native/automation.rs) also passed.

The clean Apple Silicon build produced 570 AUv2 and 570 VST3 bundles. Each compiler input list identified one plug-in crate and the requested format entry point. Every executable exported only the expected factory or bundle symbols and matched its copy in the ZIP. Both native hosts passed all 570 effects at 44.1, 48, 96 and 192 kHz. VST3 covered both precisions. The hosts loaded the builds without installing them.

## Realtime and overload checks

The [allocation test](validation/src/checks.rs) measured no Rust heap allocations or frees on the calling thread across all 570 processors. It starts after construction and covers the first block, both precision paths, control changes and reset. It does not measure host allocations, operating system calls or deadlines in a DAW.

The [signal regressions](validation/host/tests/native/automation.rs) switch Dirt’s cutoff every 11 samples and follow a sustained level with polarity reversals and silence. At 44.1 kHz the old Dirt output exceeded 10²⁶ times full scale in this test. The new peak was below 1.5. Console8, FatEQ and ToTape5 returned finite samples throughout the overload and subsequent silence.

[Distance](plugins/distance/src/lib.rs) stores the detector’s last sample and slope in units set by the Distance control. At 44.1 kHz the endpoints differ by a factor of 161. The automated 96 kHz comparison uses the [corrected detector and output gain](validation/README.md#auditing-behavior-changes). The earlier detector-only fix differed from upstream by up to 0.107 in both precisions.

An optimized comparison with `c7e4a1a20` covered [Pockey](plugins/pockey/src/lib.rs) and the [shared quantizer](dsp/src/de_rez.rs) in DeRez, DeRez2 and BitGlitter. All 3,854,112 stereo frames matched bit for bit across six rates, two precisions and blocks from 1 to 1,024 frames. The default Pockey setting skips up to 4,099 subtractions per channel. At maximum DeRez the old loop needed only a few iterations, and the new path took slightly longer in a local benchmark.

## Fork variants

Each variant was compared with a local reference render of the same design at matching settings. These measurements are separate from the comparisons with the upstream Airwindows processors. The 1202 reference is a software model.

| Variant | Local reference | Comparison |
| --- | --- | --- |
| rsClipOnly3Mod | VST3 | 675,600 stereo frames including abrupt polarity changes, moving-ceiling reversals, overloads and a 60 Hz tone. Float32 matched exactly. Maximum Float64 error was 3.34 × 10⁻¹⁶ or less. |
| rsMadoggy | AU | 160 renders with both inputs, all four oversampling choices, changing trim and pad, and reversals during input fades at 44.1, 48, 96 and 192 kHz. With controls matched, 18 of 3,840,000 Float32 channel samples differed. The largest absolute error was 1.39 × 10⁻¹⁷. |
| rsSlew4Mod | AU | 327,680 stereo frames across eight rates and five Compres values. Delays matched at all eight rates. The independent half-band filter changed some transients. The difference measured −74.88 dBFS RMS with a peak absolute error of 0.0181. |

For a 12,013 Hz tone with Compres at 0.87, the fundamental in rsSlew4Mod stayed within 0.01 dB of the reference. At 44.1 kHz and 0.02 peak input, the 8,061 Hz alias measured −172.52 dBFS in rsSlew4Mod and −149.23 dBFS in the reference. At 96 kHz and 0.06 peak input both produced a 36,039 Hz harmonic at −144.24 dBFS.

An optimized comparison with `83e5d4f4f` covered the 567 existing processors in their original order. Both precision paths matched bit for bit over 530,158,608 stereo frames at eight rates, including parameter changes and resets. IDs, channel layouts, control order, defaults, units, selected displays and latency matched. The [C++ checks](#c-audio-comparison) remain separate and require all upstream ports.

### Host checks for the new variants

Both the selection and full Apple Silicon ZIPs were extracted and tested without installation. All 570 Audio Units and 570 VST3s passed their native hosts at 44.1, 48, 96 and 192 kHz. The three new VST3s also passed pluginval at strictness 10. Ableton Live 12 Suite’s scanner enabled all 570 VST3s under `rsAirwindows` in a temporary database with distinct processor IDs. This checks discovery only. No Live project or physical mixer was used.

- All 1,140 signed executables matched the staged binaries. A search for the first four coefficients of each of the five oversampling filters found the three drive filters only in Madoggy and the two slew filters only in Slew4Mod. The cabinet and console table checks also found no unrelated responses.
- New Madoggy instances reported **1202** and **4×**. The AU host exercised both circuits at all four oversampling settings, including preset recall and bypass. At 1×, 2×, 4× and 8×, expected delays were 0, 64, 80 and 84 samples.
- The VST3 host queried latency from inside the controller’s restart callback before sending a parameter queue. A second instance kept its original latency. A rejected message preserved the previous selection. Separate regressions cover delayed queue updates, saved state and edits between automation segments.
- The full automation sweep covered 570 effects across seven rates, both precisions, ten parameter patterns and two input levels. All 159,600 runs passed. The release stress test also passed with 512 blocks per rate and precision.

### Installed Audio Units

After the [AU preset and scheduling fixes](https://github.com/robhanlon22/rsAirwindows/pull/6), Core Audio found all 570 components in a per-user installation on Apple silicon. Each registered once under the `rsAw` manufacturer. All 570 passed Apple’s `auval`. Each reported the same warning about the optional **Tail Time** property, which the [AU adapter](au/README.md) leaves unspecified.

## Shared DSP stages

### Remaining 347 effects

This pass covers the 347 effects outside the first group of 220. It also moves Dynamics to the same processor as DynamicsMono. Both editions retain their original channel linking. An additional rate sweep exposed a predelay failure in kChamberAR from the earlier group.

An optimized comparison against the unmodified Rust revision `2ad178945` used 48 blocks per precision and sample rate. Only Highpass, Lowpass, Logical4, Meltdown, Shape and SoftClock3 differed on those signals. A second comparison applied just the [six signal corrections](validation/README.md#auditing-behavior-changes) to a temporary copy of that revision. All 567 effects then matched bit for bit across 530,158,608 stereo frames. The comparison copy omitted the new overload guards and kept the old kChamberAR buffer size.

The longer run used 192 variable-length blocks per precision at 44.1, 48, 88.2, 96, 132.3, 144, 176.4 and 192 kHz. Inputs included silence, impulses, constant levels, asymmetric noise and peaks up to twice full scale. The run changed controls between blocks, exercised both endpoints and reset each instance. Catalog order, IDs, channel layouts, parameter names, defaults, units, selected display values and latency also matched.

An extended run on 42 effects, including the console strips, linked compressors, pitch shifters and long reverbs, matched another 422,946,720 stereo frames over 2,048 blocks per precision and rate.

A separate sweep of all 567 effects used 60 blocks per precision at 47,999.75, 48,000.25, 57,599.99, 57,600, 64,000, 88,199.99, 95,999.99, 153,600 and 191,999.75 Hz. The old kChamberAR buffer ran out of space at 57,599.99 Hz. For this sweep only, the comparison copy also expanded its two predelay buffers to 88,200 samples each. All 188,300,700 stereo frames matched.

| Regression | What the test checks |
| --- | --- |
| [Highpass, Lowpass and Shape](validation/host/tests/native/automation.rs) | The returned single-precision samples carry dither. Splitting a buffer at frame 23 keeps Shape's filter response continuous. |
| [Logical4](plugins/logical4/src/lib.rs) | The positive detectors in the third compressor stage track their own inputs. |
| [Meltdown](plugins/meltdown/src/lib.rs) | Each channel approaches its peak at a different frame. Silence around a peak of `1e-12` stays quiet, including in the next block. |
| [SoftClock3](plugins/soft_clock3/src/lib.rs) | Changing Flavor updates swing at constant tempo. |
| [Bass feedback](validation/host/tests/native/automation.rs) | BassKit, Deckwrecka and DubSub2 survive a transient and the following silent buffer in both precisions. |
| [ChannelX](plugins/channel_x/src/lib.rs) | Sustained overload leaves no runaway bass history. A 128× impulse at partial drive previously overflowed on the next single-precision sample. |
| [kChamberAR](plugins/k_chamber_ar/src/lib.rs) | The old predelay accessed frame 57,598 in a 48,015-frame buffer. The new tests check both precisions up to the rate transition, reset storage reuse and a wrap less than one floating-point step from the end. |
| [TapeDelay](plugins/tape_delay/src/lib.rs) | Extending the delay repeats the read position. Shortening it writes to both positions across a wrap. |
| [GlitchShifter and TripleSpread](dsp/src/pitch.rs) | Use wider arithmetic for 24-bit taps and bound the feedback sample before storing it. |

### First 220 effects

An optimized local comparison against `4eabb0546` matched all 567 effects bit for bit over 530,158,608 stereo frames. The comparison copy of the old Rust code had two corrections only. It advanced the Cabs speaker history through tap 87 and advanced the MasteringMono PaulDither seed after each draw. The same two changes are included in the [C++ reference corrections](validation/README.md#auditing-behavior-changes).

A separate pass against the unmodified Rust baseline found differences only in Cabs and MasteringMono. An extended run on 19 effects matched another 102,828,000 stereo frames against the corrected baseline.

The full comparison used 192 variable-length blocks per precision at each of 44.1, 48, 88.2, 96, 132.3, 144, 176.4 and 192 kHz. It exercised silence, impulses, fixed levels, asymmetric noise, defaults, control endpoints, automation and resets. It also checked catalog order, IDs, channel layouts, defaults, selected display values and latency.

The [automation regressions](validation/host/tests/native/automation.rs) also exercise the plate, quantizer and distance fixes through the public processing interface in both precisions. Separate tests isolate each stage.

| Regression | What the test checks |
| --- | --- |
| [Cabs](plugins/cabs/src/lib.rs) and [MasteringMono](plugins/mastering_mono/src/lib.rs) | Each speaker reaches its last tap after a model change. PaulDither continues to vary a steady quantized signal. |
| [Classic plates](plugins/k_plate_a/src/lib.rs) | Predelay retains its full half second at 64 kHz and just below the 88.2 kHz rate transition. |
| [Modulated plates](dsp/src/plate.rs) | Bass history stays finite during sustained overload. |
| [DeRez](dsp/src/de_rez.rs) | Extreme samples complete the quantizer with finite output. Ordinary bin boundaries retain the original repeated-subtraction rounding. |
| [Distance](dsp/src/distance.rs) | Same-sign float peaks can be averaged and opposite-sign peaks can be interpolated without overflow. |

The 220 effects built separately in the first pass matched their copies in that pass's full build.

### Standalone builds after both passes

The Apple Silicon build produced all 1,134 standalone bundles. The packager verified the signatures and single-effect compiler inputs. Each arm64 executable in the two full ZIPs matched its staged binary byte for byte.

Both native hosts passed all 567 effects at 44.1, 48, 96 and 192 kHz. VST3 covered both precisions. The AU host registered components in its own process. No plug-ins were installed. A separate binary check looked for the first four coefficient pairs of each of the 15 cabinet and console responses, including constants loaded directly into arm64 registers. The signatures appeared only in the models that use them.

| Format | Binaries | Smallest executable | Median executable | Largest executable |
| --- | ---: | ---: | ---: | ---: |
| AUv2 | 567 | 351,216 bytes | 351,328 bytes | 400,576 bytes |
| VST3 | 567 | 349,808 bytes | 349,888 bytes | 382,736 bytes |

## One-sample lookahead

The [timing regression](validation/host/tests/native/automation.rs) sends an impulse on the last frame of a block. In [27 effects](CHANGELOG.md#one-sample-lookahead) the processed impulse reached the next block while bypass advanced a sample early. Both paths now deliver the impulse on the first frame of the next block. The test covers both precisions and six rates from 44.1 to 192 kHz with tape flutter disabled.

## AU graph and ResEQ regressions

The [changelog](CHANGELOG.md) lists the behavior changes. The following checks reproduced all three review findings against the previous Rust build at `188277068`.

| Check | Previous result | Expected result |
| --- | --- | --- |
| Request the same Slew4 block twice at sample zero, 44.1 kHz | Different audio on the second pull | Identical audio for both consumers, with one advance of DSP history |
| Connect two instances at 48 kHz, set only the destination output rate, then try source bus 1 | The destination accepted a nonexistent output bus | Reject bus 1, keep bus 0 connected, initialize and render at 48 kHz |
| Compare ResEQ's default dry mix with host-compensated bypass | VST3 reported one sample of latency and bypass started with silence | Both paths return the current input sample |

The [AU cache tests](au/src/render/tests.rs) count upstream pulls and check retries, output ownership, automation, resets, source changes, frame counts and timestamp validity. The [connection tests](au/src/properties.rs) exercise incompatible formats, failed and short property reads, live replacement and disconnection. The [ResEQ regression](validation/host/tests/native/automation.rs) checks both channels at four sample rates.

## Host names

The [catalog test](catalog/tests/catalog.rs) checks that each plug-in name is exactly `rs` plus its upstream name, with no collisions across either spelling. The packager and both native test hosts rejected a selection containing both `rsSlew4` and `Slew4`. The [AU host](validation/host/src/au.rs) checks component names and the [VST3 host](validation/host/src/vst.rs) checks the factory vendor.

## Parameter ownership

The parameter migration moved 451 controls with explicit units or scales into 201 effect modules. At the time of this test, 2,204 controls included 182 with units and 52 named menus with 340 total entries. The [descriptor tests](dsp/src/descriptor.rs) move a gain and a menu between two unrelated effects, including positions 63 and 64 beyond the old fixed table. The [display tests](catalog/tests/display.rs) cover menu boundaries, decimal edits, invalid indices and the full set of integer SampleUndelay offsets.

A local comparison against the Rust baseline checked 780,643 displays and menu selections and 922,651 text edits. Only SoftClock3's Triplet control differed. At 0.4 the old display said `0` while the processor played triplets. Typing `0` could also enable triplets after conversion to single precision. The readout now follows the processor's original threshold. With that one correction in a temporary baseline, every probe matched, including the exact normalized values returned by text edits. The regression renders before and after an edit and fails on the previous build.

The processors before and after the parameter migration produced identical sample bits across 47,808,576 stereo frames in 168,192 blocks. The comparison covered all 567 effects, both precisions, changing control values and resets at 44.1, 48, 96 and 192 kHz. It also checked IDs, control order, names, defaults, channel layouts and latency.

## Three-frame reconstruction

At rates from 132.3 kHz to just below 176.4 kHz, these processors compute one new value for every three host frames. A rising signal from 0 to 12 used to produce 0, 8, 4, 12. The [interpolator](dsp/src/resample.rs) now produces 0, 4, 8, 12. It also keeps the last DSP output separate from the intermediate frames. Switching back to a longer period cannot bring back audio from the old ramp or the extra averaging stages.

The change applies to the following processors.

- Air2, Energy2 and IronOxideClassic2
- BigAmp, Cabs, CrickBass, FireAmp, GrindAmp, LeadAmp, LilAmp and MidAmp
- Doublelay, PitchDelay, StarChild2, StereoChorus, StereoDoubler, StereoEnsemble and TapeDelay2
- BrightAmbience3, Chamber, Chamber2, ClearCoat, CloudCoat, Galactic, Galactic2, MV2, Verbity, Verbity2, kCathedral, kCathedral2, kChamberAR and kPlateA through kPlateD

The [BrightAmbience3 regression](plugins/bright_ambience3/src/lib.rs) uses a single reflection, full wet, no feedback and 127-frame blocks. At 132.3 kHz with a 1 kHz sine, the 43.1 and 45.1 kHz images fell from −43.0 and −43.7 dB to −73.6 and −75.5 dB relative to the input. The 1 kHz output stayed within 0.03 dB of the input. The regression also covers 144 kHz, both channels and both precisions.

The optimized Rust comparison against `67f84392c` found exactly 70 differences in 5,700 renders. Only the 132.3 kHz cases changed for the 35 effects above. All reported latencies and the remaining 5,630 renders matched bit for bit.

## C++ audio comparison

The [reference harness](validation/README.md) uses deterministic seeds and initialized histories. It builds the original C++ in temporary test hosts with the documented corrections. Peak error is the largest absolute difference in sample value across both channels. An exact effect matched every sample in every tested case.

Both builds passed all 6,642 corrected cases at a tolerance of `1e-7`. The double and AU-only profile covers 3,402 cases and 21,735,534 stereo frames. The single profile covers 3,240 cases and 20,885,915 stereo frames. The [comparison paths](validation/README.md) include native AU outputs for all available float references.

| Build | Double and AU-only, exact out of 567 | Peak error | Single, exact out of 540 | Peak error |
|---|---:|---:|---:|---:|
| Debug | 456 | 6.7297e-8 | 376 | 6.7297e-8 |
| Release | 435 | 6.7297e-8 | 375 | 6.7297e-8 |

The tests cover 44.1 kHz with defaults, 48, 88.2, 132.3 and 192 kHz with fixed non-default controls, and 96 kHz with automation between blocks. The 88.2 kHz case begins with a 512-frame buffer.

A second comparison without the intentional signal corrections exceeded the tolerance on 296 effects in the double and AU profile and 282 in the single profile, 300 distinct effects in total. See the [correction table](validation/README.md#auditing-behavior-changes). Both baselines still guard the original out-of-bounds writes and undefined integer conversions. Some robustness fixes only affect conditions outside the comparison signals.

The [Mastering regression](validation/host/tests/native/display.rs) checks both channels in both precisions for Mastering, Mastering2 and MasteringMono. Each of the five dither modes produces 24-bit steps. Bypass retains values between those steps.

## Rust cleanup

A local comparison against the standalone baseline matched bit for bit across 42,860,664 stereo frames for all 567 effects. The test changed controls between variable-length blocks, reset each instance and used both precisions at 44.1, 48, 96 and 192 kHz. It also checked catalog order, names, IDs, layouts, controls, display strings and latency. A longer comparison of TakeCare, Pear and the ten effects with rewritten gain calculations matched another 27,942,912 stereo frames.

A separate [BitShiftPan regression](validation/host/tests/native/catalog.rs) exercises a value outside that comparison. At zero volume with pan set to `1e-12`, a right input of 0.5 previously produced 2.0 in the optimized build. The attenuation step count overflowed when combined with the volume setting. The [shared gain calculation](dsp/src/bit_shift.rs) now caps attenuation before the integer conversion. Both channels stay silent.

At the time of this cleanup, the workspace check reached 608 distinct Rust source files, including the macro-loaded DSP modules. In a temporary checkout, rustfmt caught formatting errors in an effect and a shared helper. Clippy blocked a Slew4 package build when a different effect contained `dbg!`. Declaring a three-control kernel with a two-control descriptor failed at compile time. The restored checkout passed.

## Bug fixes and stress tests

The [automation regression tests](validation/host/tests/native/automation.rs) reproduce failures in 25 processors from the previous standalone build. The stimuli include alternating full-scale samples, silence, DC, sine waves and noise. Rapid parameter changes include one-frame blocks. The targeted cases include 17 tests at full scale and eight at twice full scale, each run in both precisions. All 25 exceeded the test threshold on the previous build.

The additional full-catalog sweep (`cargo test --release --locked -p airwindows-host --test native -- --ignored`) covers 567 effects, seven rates from 44.1 to 192 kHz, both precisions, ten parameter patterns and two input levels. It runs 64 blocks at full scale and 96 at twice full scale. All 158,760 runs passed without a panic, a nonfinite sample or a peak at or above 262,144. This is a numerical stability check. The broad threshold allows for BitShiftGain's intentional 65,536× gain. Output can still substantially exceed full scale.

| Area | Changes |
| --- | --- |
| Models and units | EveryConsole now selects all twelve models. Menu labels use the same control precision as the processor. SampleDelay accepts zero and fractional offsets and SampleUndelay rounds the same way as its processor. |
| Stored levels | RawGlitters and RawTimbers retain unscaled samples and report one sample of latency. Disintegrate rescales delayed taps and output filter history when Top dB changes. |
| Overload | Huge, Pafnuty and Pafnuty2 restrict only the inputs to the harmonic polynomials to the Chebyshev domain. AngleFilter, DeEss, Fracture2, PointyGuitar and Verbity2 protect their nonlinear stages from excessive input. |
| Feedback | DubCenter, DubSub, Capacitor2 and TapeDelay constrain the level inside their feedback paths. MidBump, ConsoleR and ConsoleRMono attenuate overloaded resonator history as a unit. |
| Rapid filter changes | Edge, the ConsoleX and ConsoleX2 filters, both SmoothEQ versions, BiquadNonLin, BiquadStack, Parametric, Baxandall2, PitchDelay, TapeDelay2, Isolator2 and Preponderant limit stored filter energy. Each pair of integrator values is scaled together to preserve their ratio. The bounds allow more headroom for resonant and cascaded filters. |
| AUv2 | Preset restoration updates controls and bypass together. Invalid automation offsets and non-string control text are rejected. Post-render observers can read the current render error once, and invalid bus failures are recorded. |
| VST3 | State transfers handle partial reads and writes, and reject stalls. Invalid automation points no longer split a block. Indexed plain values round-trip through the menus. |
| Packaging | Checks for symlinks, unrelated files, mismatched bundle identifiers and incompatible archive inventories cover all selected formats before replacement. |

The guards act inside the affected processors. They can change loud or rapidly automated signals, including some signals below full scale. The corrected reference comparison covers the listed signals, while the stress tests look for runaway values and do not certify listening levels.

## Earlier DSP refactor comparison

Before the standalone packaging change, a separate local comparison used the initial Rust port with only two corrections applied. Twelve matrix reverbs now advance the right ZA and ZB delays once each. In PocketVerbs Room mode, both internal taps previously inherited the right channel’s gate. They now use the base wet level, with each channel applying its own gate at the output.

All 567 effects matched that corrected Rust baseline bit for bit across 42,860,664 stereo frames. The comparison used 36 variable-length blocks per rate and precision, changed parameters between blocks and reset the processors between runs. Rates were 44.1, 48, 96 and 192 kHz. A longer run on the 13 reverbs matched across another 3,783,936 stereo frames. Comparing to the original Rust port without either correction detected differences only in those 13 effects, including two that required the longer run.

The catalog comparison also checked effect order, IDs, names, mono flags, parameter names, defaults, units, display strings at six values per control and latency at all four rates. All matched.

## Regression coverage

- The workspace passed 78 regular tests in both debug and release. The release stress test ran 512 successive blocks per rate and precision for each effect at 44.1, 48, 88.2, 96, 176.4 and 192 kHz. It changes controls between blocks and checks for nonfinite audio.
- New regressions check stereo delay advancement, quiet retuning of reflections, PocketVerbs gate independence and noise sequence order. Both hosts exercise bypass changes with pending audio in the delay line.
- Focused tests cover independent channel detection in Slew4 and Compresaturator, Slew4 latency, AverMatrix DC gain, ConsoleX3 startup, SubTight, VariMu, both Infinity versions and kCathedral3 under sustained automation and fractional delays at maximum range. At 192 kHz SampleDelay and SampleUndelay now reach 100 ms plus the full fine control and one interpolation sample.
- The processors and shared DSP helpers had no third-party dependencies. The workspace passed formatting checks and Clippy with warnings denied.

The following stability fixes also cover inputs outside the reference signals.

| Area | Change |
| --- | --- |
| Infinity and Infinity2 | The feedback attenuator now stops at zero. Previously, a loud return could reverse polarity and increase the gain with every pass. The regression for Infinity runs for 3,200 blocks at 88.2 kHz. |
| kCathedral3, SubTight and related bass filters | The gain on the stored filter state stays at or below one. This prevents exponential growth under repeated changes. |
| VariMu | The envelope speed stays at or above one sample, keeping its smoothing weights nonnegative at high rates. |
| BassAmp, FathomFive, Dirt and FireAmp | Cubic stages stay within their stable range when driven hard or after abrupt control changes. |
| PunchyGuitar | The history has room for every stage, including the 16-stage setting. |
| SoftClock and Hype | SoftClock avoids division by a zero beat count. Hype updates the sample-rate-dependent filter spacing. |
| Delay lines | SampleDelay and SampleUndelay share an interpolating delay sized for 192 kHz. Circular buffers in the console and distance effects handle negative positions when wrapping. |

## Standalone build checks before the AU graph fixes

At the time of these checks, each generated crate imported the selected processor by path. The release build used full LTO, one code generation unit, optimization level 3 and dead stripping. The packaging tests rejected a missing effect, a different effect, any extra processor or the full registry in the compiler inputs. The [current packager](packaging/src/build.rs) builds the checked-in [effect crates](plugins/) directly.

An earlier clean source checkout built Biquad, Noise, PocketVerbs, Reverb, SampleUndelay and Slew4 for both formats, using paths containing spaces. All twelve bundles passed their native tests. A second build selected only Slew4 in each format. Both selection archives contained only that bundle and the accompanying notices.

To exercise mixed spellings in that source snapshot, extract it to a clean directory and run `cargo xtask package both rsSlew4 PurestGain rsEveryConsole rsSampleUndelay rsSoftClock3 rskCathedral3 rsuLawEncode`. Compare the fourteen bundle manifests with the corresponding full release entries.

The two plug-in ZIPs were unpacked and checked against the staged binaries. All 1,134 signatures verified after extraction. Each arm64 executable had exactly its own install name and only system library dependencies. Each AU exported just the factory. Each VST3 exported the three host entry points. Every AU manifest declared `rsAirwindows: rs<Name>` with the expected type, subtype and manufacturer code. All 1,134 bundle identifiers were unique.

A `.DS_Store` appeared in the temporary directory during final cleanup, causing packaging to report an error after publishing the ZIPs. The packager now retries that cleanup once if the directory became nonempty. A second full packaging run completed and every archived file matched byte for byte.

| Format | Binaries | Smallest executable | Median executable | Largest executable |
| --- | ---: | ---: | ---: | ---: |
| AUv2 | 567 | 351,136 bytes | 351,232 bytes | 433,248 bytes |
| VST3 | 567 | 349,808 bytes | 349,888 bytes | 415,488 bytes |

During the earlier parameter migration on arm64, a Rust descriptor shrank from 960 to 72 bytes and a parameter grew from 24 to 72 bytes. Both median executable sizes stayed the same. Together the 1,134 signed executables grew by 126,448 bytes (0.03%) in that migration.

## Native hosts

Both hosts check the text and parsing of every control at its default, both endpoints, 0.4, 0.5 and each menu choice. The AU host checks each component name, reads the prefixed name from the saved preset and restores the preset with both spellings. The VST3 host checks processor and controller names through both factory interfaces, factory and class vendors, and the titles and units exposed by the controller.

The Core Audio test host loaded each standalone AUv2 bundle and registered its component in its own process. All 567 components passed the render and control tests at 44.1, 48, 96 and 192 kHz. The VST3 test host also passed all 567 processor/controller pairs at those rates in both precisions. Each AU factory rejected the 566 other component subtypes. Each VST3 factory exposed exactly two classes and rejected the other 566 processor IDs and 566 controller IDs. The host tests compare wet output to the Rust processor and check bypass separately. The original C++ comparison is independent.

The fresh scan in Ableton Live 12 Suite used an empty database and a module limit of 1,000. It checked all 567 VST3 effects under `rsAirwindows` against the catalog, including each prefixed name and processor ID. The host tests and scanner used the unpacked ZIPs.

The native AU host registers components only in its own process. See [installed Audio Units](#installed-audio-units) for the separate per-user scan. These checks do not cover a system-wide installation, a Live Set or listening quality. Some long delay tails, timer cycles and possible parameter sequences exceed these tests.
