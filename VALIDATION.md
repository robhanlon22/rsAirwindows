# Validation for rsAirwindows 0.1.0

The native checks compare packaged plug-ins with their Rust processors.
The C++ checks compare the port with [Airwindows](https://github.com/airwindows/airwindows/tree/6d87013e5091dbc907af7d62ab9451c0afb44b6e)
using documented corrections. These tests cover specific signals and settings.
They cannot predict the output level or CPU cost of every preset.

## Native plug-ins

On Apple silicon running macOS 27.2.1, `cargo xtask verify all` checked
1,710 bundles across AU, CLAP and VST3. The six test rates were 44.1, 48,
88.2, 96, 132.3 and 192 kHz.

The [format comparison](validation/host/tests/formats.rs) matched Float32 output bit for bit across all 570 Mac AU, VST3 and CLAP test libraries at the same six rates. Each render uses blocks of 53, 1, 257, 17 and 64 frames, then repeats the sequence after reset. [Boundary tests](validation/host/tests/float_boundaries.rs) check that a bad sample on one channel leaves the other available for mid/side processing and that a large gain cannot bring subnormal Float32 input back into the signal.

## Native IDs and control readouts

The Audio Component registry resolved all 570 Audio Units under `rsAw`.
All 570 installed Audio Units passed Apple’s `auval` checks. The reported control names, endpoints, defaults and 567 menu choice strings matched the catalog. The validator also flagged the absence of the recommended Tail Time property.

A local sweep tested the [display and parser](dsp/src/display.rs) at 1,025 equally spaced positions per control, including both endpoints. All 2,265,250 formatted values with their units parsed back to the same text, including after conversion to Float32. Continuous controls returned the same Float32 value through the host automation conversions. All menu choices kept their labels.

The [catalog tests](catalog/tests/display.rs) cover distinct full and compact names, menu ordering, host ranges and specific readout boundaries. The rendered manual matched the catalog on all 570 pages, including 2,210 controls and 77 menus.

## CLAP validator

[clap-validator 0.4.1](https://github.com/free-audio/clap-validator/tree/0.4.1) reported the following exceptions on the same 570 Mac bundles.

- The varying-rate test starts at 8 kHz. Every plug-in rejected this unsupported rate. The supported range is 44.1–192 kHz.
- Both parameter event tests reported unchanged values on 56 plug-ins. Fifty expose only bypass. Six also expose a stepped control. Sending the current value again can leave every control unchanged. A trace of rsClipOnly3Mod confirmed that both events repeated zero. The catalog check uses values distinct from the current settings.
- The timing check for subnormal input warned on 39 plug-ins while the Mac was compiling. Three serial runs across the catalog flagged 24, 30 and 35 plug-ins. Only rsDubSub triggered the warning in all three runs. The [CLAP input path](clap/src/audio.rs) replaces subnormal input with zero before rendering.

The rsDubSub timing check used 512-frame Float32 blocks at 48 kHz with constant inputs of opposite polarity. Each of 12 runs per level began with a reset and 16 warm-up blocks, followed by 256 timed blocks. The input order rotated on each run. Median nanoseconds per stereo frame were 244.7 at zero, 242.4 at the smallest positive subnormal, 232.5 at 1e−8 and 98.9 at 0.125. Zero and subnormal input produced identical final blocks. The extra cost tracks the [oscillator’s filter decay](dsp/src/bass/resonance.rs) below half gate, including for normal quiet samples. Under the same conditions, rsBassKit took 152.8 ns per frame at zero and 153.4 ns with subnormal input.

## C++ audio comparison

The [reference harness](validation/README.md) uses deterministic seeds and initialized histories. It builds the original C++ in temporary test hosts with the documented corrections. Peak error is the largest absolute difference in sample value across both channels. An exact effect matched every sample in every tested case.

Both builds passed all 6,642 corrected cases at a tolerance of `1e-7`. The double and AU-only profile covers 3,402 cases and 21,735,534 stereo frames. The single profile covers 3,240 cases and 20,885,915 stereo frames. The [comparison paths](validation/README.md) include native AU outputs for all available float references.

| Build | Double and AU-only, exact out of 567 | Peak error | Single, exact out of 540 | Peak error |
|---|---:|---:|---:|---:|
| Debug | 456 | 6.7297e-8 | 376 | 6.7297e-8 |
| Release | 435 | 6.7297e-8 | 375 | 6.7297e-8 |

The tests cover 44.1 kHz with defaults, 48, 88.2, 132.3 and 192 kHz with fixed non-default controls, and 96 kHz with automation between blocks. The 88.2 kHz case begins with a 512-frame buffer.

A second comparison without the intentional signal corrections exceeded the tolerance on 296 effects in the double and AU profile and 282 in the single profile, 300 distinct effects in total. See the [correction table](validation/README.md#auditing-behavior-changes). Both baselines still guard the original out-of-bounds writes and undefined integer conversions. Some robustness fixes only affect conditions outside the comparison signals.

The [Linux comparisons](validation/README.md) run the two C++ precision profiles against VST3. The [Linux CI run](https://github.com/robhanlon22/rsAirwindows/actions/runs/50246181679) passed all 540 single-precision comparisons and 567 default comparisons across 42,621,449 stereo frames at a tolerance of 1e−7. On macOS the same commands also compare the native Audio Unit where a float reference exists. CLAP uses the direct Rust processor as its reference.

## Reproduce the checks

- [Build and verify the native plug-ins](CONTRIBUTING.md#full-catalog-checks).
- [Run the reference comparisons](validation/README.md).
- [Trace individual findings](validation/PROVENANCE.md) to the source, tests and [detailed measurements](https://github.com/robhanlon22/rsAirwindows/blob/4c9e19f21ef91e637fead87f7e8b8121b7cbec2a/VALIDATION.md).
