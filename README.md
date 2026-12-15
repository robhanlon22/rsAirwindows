# rsAirwindows for macOS

This Rust port contains **570 effects**. It includes all 567 effects from Chris Johnson's [Airwindows](https://github.com/airwindows/airwindows/tree/6d87013e5091dbc907af7d62ab9451c0afb44b6e) and three variants developed for this fork. Each effect builds as an independent AUv2 and VST3 plug-in. Each binary contains one processor and uses the host's parameter editor.

In your host, look for **rsAirwindows** and a lowercase `rs` before each effect name. For example, the Rust port of Slew4 appears as **rsSlew4**. The original Airwindows plug-ins can stay installed.

## Fork variants

These are separate plug-ins. Keep the earlier builds installed for projects that use them. Their presets and automation IDs belong to those builds.

| Plug-in | Based on | What to try |
| --- | --- | --- |
| [rsClipOnly3Mod](dsp/src/effects/clip_only3_mod.rs) | ClipOnly3 and Cinder Crest 1.0.1 | Leave **Moving Ceiling** off for the corrected clipper. Turn it on to lower the ceiling on fast transitions. The switch fades over 5 ms. |
| [rsMadoggy](dsp/src/effects/madoggy.rs) | Mackity and Madoggy 1.1.0 | Starts with **Input = 1202** and **4×** oversampling. Increase **In Trim** and reduce **Out Pad** to compare drive at matched levels. Select **Original** for Mackity’s low-end response. |
| [rsSlew4Mod](dsp/src/effects/slew4_mod.rs) | Slew4 and Velvet Slope 1.0.0 | Start with **Compres** at 0.5. Only the change to the signal is filtered. At zero the original signal passes through after the reported delay. |

Madoggy’s 1202 setting approximates the trim-dependent bass response of the MS1202 line input from its schematic. The hardware has not been measured. Change oversampling with playback stopped so the host can update delay compensation. At 1×, 2×, 4× and 8× the delays are 0, 64, 80 and 84 samples respectively. In Trim, Out Pad and Input support automation.

Build just these three in both formats with the following command.

```sh
./package.sh both rsClipOnly3Mod rsMadoggy rsSlew4Mod
```

## Build

Use macOS with Xcode Command Line Tools and rustup. The [toolchain file](rust-toolchain.toml) selects Rust 1.93.1 with Clippy and rustfmt. Every packaging command runs the [workspace checks](#verify) for formatting and lints before compiling the standalone effects. To build the full catalog, run this from the workspace root.

```sh
./package.sh
```

The full build links 1,140 native binaries. To build a smaller selection, pass the names shown by your host. The packager and native test hosts also accept the original case-sensitive names for compatibility with existing scripts.

```sh
./package.sh both rsSlew4 rsPocketVerbs
./au/package.sh rsSampleUndelay
./vst3/package.sh --out "selected plugins" rsPurestGain
```

The AU and VST3 scripts also accept no arguments for the full catalog in that format. The default output directory is `dist/`. Each format gets its own ZIP with only the selected bundles, installation notes and licenses. The packager checks existing output paths and bundle IDs before replacement, then publishes ad hoc signed and verified bundles. No installation or separate Airwindows or VST SDK checkout is needed.

## Install

Close the host and copy only the bundles you want into the corresponding folder. Open the host again and rescan if needed.

| Example bundle | Folder |
| --- | --- |
| `dist/au/rsSlew4.component` | `~/Library/Audio/Plug-Ins/Components/` |
| `dist/vst3/rsSlew4.vst3` | `~/Library/Audio/Plug-Ins/VST3/` |

**Upgrading from the combined Rust build** requires moving the old `rsAirwindows.component` or `rsAirwindows.vst3` out of the host's search path first. Both layouts use the same effect IDs. Keep a backup of the combined bundle until you have checked your old sessions. Removing a standalone bundle removes just that effect for that format.

The packaged binaries are arm64 with local ad hoc signatures. There is no Developer ID signature or notarization. Building from source is an option if your Mac blocks a downloaded copy.

## Isolation

The [Mac packager](macos/src/build.rs) creates a temporary Cargo workspace under `target/standalone`. Each effect has its own crate root with one processor module and the [shared helpers](dsp/src/shared.rs). Both formats use that same one-entry descriptor list. The full registry is available to development tools and test hosts.

The standalone release profile uses optimization level 3, one code generation unit, full link-time optimization and linker dead stripping. Control units, curves and menus are selected at compile time. The packager checks the transitive Rust compiler dependency list for exactly one effect source before [stripping and signing](macos/src/bundle.rs). The independent bundles each include their own runtime and adapter code, increasing the size of the full collection. There is no separate runtime bundle to install.

## Identity and compatibility

Both formats use the same [plug-in name](dsp/src/descriptor.rs). For example, AUv2 registers `rsAirwindows: rsSlew4` and VST3 reports `rsSlew4` under `rsAirwindows`. If you are upgrading a standalone Rust build, replace the matching bundles and rescan to refresh cached names. The rename preserves plug-in IDs, filenames, parameter order and saved state formats.

Catalog IDs add `rs` before the four-character effect code. VST3 uses `rsXXXX.audioProc` and `rsXXXX.paramCtrl`. AUv2 uses the fixed-width triplet `aufx XXXX rsAw`, with the prefix on the manufacturer so the full subtype fits. Bundle IDs use `rs.com.airwindows.audiounit.<Name>` and `rs.com.airwindows.vst3.<Name>`, where `<Name>` is the case-sensitive catalog name. Two upstream collisions need special handling. BezEQ4 uses its Mac subtype `bze4` to distinguish it from BezEQ3, and BiquadStereo uses `biqs` to distinguish it from Biquad2.

Keep the originals if old sessions use them. Both adapters support sample rates from 44.1 through 192 kHz and changes at sample offsets. VST3 provides stereo including independent processing for mono kernels. AU exposes the declared mono or stereo layout. The adapters preserve signal history through bypass and compensate for reported latency. See the [AU](au/README.md) and [VST3](vst3/README.md) notes for state formats, scheduling and tail handling.

## Changes that can affect saved sessions

See the [changelog](CHANGELOG.md) for the full list of fixes and upgrade notes. ResEQ now reports zero samples of latency so host compensation and bypass match its undelayed dry path. The mix itself is unchanged. ClipOnly and [26 other processors](CHANGELOG.md#one-sample-lookahead) now report one sample of lookahead.

SoftClock3's Triplet readout and text input now follow its playback threshold. For example, a normalized value of 0.4 plays triplets and now displays `1`. Existing normalized automation plays as before.

The standalone IDs are unchanged. BitShiftPan now stays muted at zero volume even when automation lands extremely close to hard left. EveryConsole now selects all twelve models, so presets using the formerly unreachable models can sound different. RawGlitters and RawTimbers now report one sample of latency. They and Disintegrate preserve the level of stored samples during changes in resolution or gain. Several processors also have overload and feedback protections. See the [test results](VALIDATION.md) for the conditions covered. Monitor at a conservative level when auditioning extreme settings. Some effects intentionally provide very high gain.

## Source map

- The [DSP crate](dsp/src/lib.rs) has no external dependencies and forbids unsafe Rust. The [catalog](dsp/src/effects/mod.rs) lists one module per processor. Each effect declares [its controls](CONTRIBUTING.md#declaring-controls), including units, scales and menus. Its [descriptor](dsp/src/descriptor.rs) derives the parameter count from the control array and checks the ID, defaults, linear ranges and menu shape at compile time.
- The [processor](dsp/src/processor.rs) validates blocks, normalizes parameters, handles precision and gives mono kernels independent state on each channel. The [display layer](dsp/src/display.rs) formats host text and parses edits using the selected parameter. Menu selection is shared with the kernel.
- [Noise and dither](dsp/src/noise.rs), [math](dsp/src/math.rs), [biquads](dsp/src/biquad.rs) and [fractional delays](dsp/src/delay.rs) provide reusable signal processing. The [reverb module](dsp/src/reverb/mod.rs) owns delay banks and rate conversion. Its [matrices](dsp/src/reverb/matrix.rs) and [render helpers](dsp/src/reverb/render.rs) support different reflection and feedback paths. All signal state belongs to an instance. Resets reuse delay storage.
- [Parameter ramps](dsp/src/ramp.rs) interpolate controls across each host block. The [interpolator](dsp/src/resample.rs) reconstructs audio between lower-rate processing steps. These have different timing rules.
- [Convolution](dsp/src/convolution.rs) owns the cabinet and console responses. [Cabs](dsp/src/effects/cabs.rs) drives each tap from a shared envelope. The [preamps](dsp/src/convolution/preamp.rs) use each delayed sample’s level instead. The [filter families](dsp/src/filters.rs) share biquad responses, coefficient ramps and crossover stages.
- The [console models](dsp/src/console.rs) share transfer curves, faders and filter stages. [MidBump and ConsoleR](dsp/src/mid_bump.rs) use the same three resonators and tuning curves. [ConsoleR](dsp/src/console/r.rs) and [ConsoleX3](dsp/src/console/x3.rs) each use one signal path for their mono and stereo variants. [Channel strips](dsp/src/strip.rs) combine EQ, filtering and compression.
- [Linked dynamics](dsp/src/linked.rs) separates shared detection from per-channel processing. [Pitch shifting](dsp/src/pitch.rs) handles delay reads and zero-crossing searches for GlitchShifter and TripleSpread.
- [Console8](dsp/src/console8.rs), [tape](dsp/src/tape.rs), [Mastering](dsp/src/mastering.rs), [plates](dsp/src/plate.rs), [MV](dsp/src/reverb/mv.rs) and [StarChild](dsp/src/grain.rs) keep related processing stages together. The effect modules select the stages and specify the tuning.
- [AU](au/src/lib.rs) and [VST3](vst3/src/lib.rs) own host interfaces, automation and preset management. Both use the same [bypass delay](dsp/src/bypass.rs) and [Mac packaging script](package.sh). The audio engines forbid unsafe Rust. The foreign interfaces and native test hosts use documented unsafe code for exported symbols, raw memory, callbacks and system or SDK interfaces.
- [validation](validation/README.md) compares the Rust code with the pinned original sources in separate test processes. The small C++ headers here are test adapters. No C++ processor is linked into either plug-in.

The initial translation used Clang's typed syntax trees, followed by Rust refactoring, corrections and audio comparisons. The Rust files are the maintained implementation. The 540 shared effects use the VST processing paths, including distinct single- and double-precision behavior. Another 27 come from the Mac Audio Units. This covers every name in both upstream Mac AU trees. The original platform-specific projects remain available in the parent Git revision.

## Verify

Run [`./check.sh`](check.sh) to check formatting without editing files and run Clippy with warnings denied across all workspace targets and features. Use `./check.sh --format` to apply formatting and then lint. The script also runs rustfmt on the shared DSP modules and catalog entries that Cargo's formatter misses behind macros.

The [macOS workflow](.github/workflows/rust.yml) runs once per pull request update and on pushes to `main`. A newer revision cancels an unfinished check on the same PR. CI caches Cargo dependencies and compiled workspace artifacts across runs. Local builds reuse the workspace and standalone Cargo targets under `target/`.

```sh
./check.sh
python3 -B -m unittest discover -s .agents/skills/airwindows-sync/scripts
cargo test --locked --workspace --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --all-features --no-deps
```

For a release, also run the longer DSP tests and load the built bundles in the native hosts.

```sh
STRESS_BLOCKS=512 cargo test --locked --workspace --release
cargo test --locked --release -p airwindows-dsp --test automation -- --ignored
cargo run --locked --release -p airwindows-au --example au_host
cargo run --locked --release -p airwindows-vst3 --example check_vst3
```

Build the bundles first for the two host tests. Neither host installs anything. [Validation instructions and corrections](validation/README.md) explain how to reproduce both the corrected and baseline comparisons. [Build results](VALIDATION.md) record the test scope and remaining limits.

[Airwindopedia](Airwindopedia.txt) and [the effect notes](what.txt) are the original author's listening and usage notes. See [LICENSE](LICENSE) and [third-party notices](THIRD_PARTY.txt).
