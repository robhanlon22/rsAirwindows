# rsAirwindows for developers

The [Rust processor API](https://robhanlon22.github.io/rsAirwindows/api/airwindows_processors/)
lets you run Airwindows effects on audio buffers in your own program.
It uses the same [signal processing code](https://robhanlon22.github.io/rsAirwindows/api/airwindows_dsp/)
as the six plug-in formats. You can render a file or build an effects
chain without installing a plug-in or opening an editor.

<h2 id="signal-path">Why a lower Time setting makes a longer echo</h2>

[TapeDelay2](https://robhanlon22.github.io/rsAirwindows/plugins/tapedelay2/)
models the distance between two tape heads. The **Time** control changes
the tape speed. Slower tape takes longer to cover the same distance.

1. Open [TapeDelay2’s control declarations](https://github.com/robhanlon22/rsAirwindows/blob/main/plugins/tape_delay2/src/metadata.rs).
   The first control reads 0–100% and reaches the processor as a
   fraction from 0 to 1. The [catalog](https://robhanlon22.github.io/rsAirwindows/api/airwindows_catalog/static.CATALOG.html)
   exposes the same [metadata](https://robhanlon22.github.io/rsAirwindows/api/airwindows_dsp/struct.Metadata.html)
   to Rust callers.
2. With **Flutter** off, the
   [processor](https://github.com/robhanlon22/rsAirwindows/blob/main/plugins/tape_delay2/src/lib.rs)
   sets the speed to `1 + 25 × time⁴`. At 100% it advances 26 positions
   per sample on its internal 44.1 kHz clock. At 68% it advances about 6.35.
3. The [tape loop](https://github.com/robhanlon22/rsAirwindows/blob/main/dsp/src/delay/transport.rs)
   holds 88,200 positions. A trip around it takes `2 / speed` seconds.
   That’s about 77 ms at 100% and 315 ms at 68%.

Keep one [Effect](https://robhanlon22.github.io/rsAirwindows/api/airwindows_dsp/trait.Effect.html)
instance per plug-in so the recorded sound survives from one buffer to
the next. Compensate only for the latency the processor reports. The
echo belongs in the music.

<h2 id="rust">Use the processor in Rust</h2>

The [Rust
guide](https://github.com/robhanlon22/rsAirwindows/blob/main/processors/README.md)
starts with a delayed impulse. Query a
[descriptor](https://robhanlon22.github.io/rsAirwindows/api/airwindows_processors/struct.Descriptor.html)
for the supported rates, controls, and latency before you allocate a
processor. For a repeatable offline render, select clean processing and check
whether the effect accepts a seed. Clean processing keeps intentional noise
and reverb tails.

See the [porting
notes](https://github.com/robhanlon22/rsAirwindows/blob/main/PORTING.md) for
sample-rate calibration, automation timing, and the distinction between
processor latency and audible echoes.

<h2 id="local-checks">Check a change</h2>

Follow [Get started](https://robhanlon22.github.io/rsAirwindows/start/) to set
up your computer. Each effect is a separate Cargo package. Its
[`plugin!`](https://robhanlon22.github.io/rsAirwindows/api/airwindows_dsp/macro.plugin.html)
declaration connects the kernel and metadata to the host adapters and the
shared tests. From the repository root, check TapeDelay2 and the tape
transport it shares with PitchDelay.

```sh
cargo check --locked -p rs-tape-delay2 --lib
cargo test --locked -p rs-tape-delay2 --lib
cargo test --locked -p airwindows-dsp --lib delay::transport
```

From a full Git clone, run rustfmt, Clippy, and the workspace tests. The
[display
tests](https://github.com/robhanlon22/rsAirwindows/blob/main/catalog/tests/display.rs)
check whether typing a value back into a control preserves the setting.

```sh
cargo xtask check
cargo xtask test
```

<h2 id="host">Test the packaged plug-ins</h2>

Build rsTapeDelay2 in the per-effect formats and load it in the native test
hosts. They read directly from `dist/`, so your installed plug-ins stay
untouched.

```sh
cargo xtask package all rsTapeDelay2
cargo xtask verify all rsTapeDelay2
```

On macOS 14 or later, build the complete AUv3 extension separately. The [AUv3
test
host](https://github.com/robhanlon22/rsAirwindows/blob/main/auv3/examples/host/check.rs)
checks every factory entry, compares the render blocks with their kernels and
opens the console editors without registering the app.

```sh
cargo xtask package auv3
cargo xtask verify auv3
```

On Linux, install the Lilv tools and run these commands with an X11 display.
The [LV2 test
host](https://github.com/robhanlon22/rsAirwindows/blob/main/lv2/examples/host/check.rs)
loads all 565 effects, compares the audio with the Rust kernels and opens all
13 console editors. Add `--i686` to both commands to verify the 32-bit build.

```sh
cargo xtask package lv2
cargo xtask verify lv2
```

The [Rack 2 build](https://robhanlon22.github.io/rsAirwindows/rack/#build)
uses a [C++
adapter](https://github.com/robhanlon22/rsAirwindows/blob/main/rack/src/bridge.cpp)
for the Rack SDK and a [Rust
processor](https://github.com/robhanlon22/rsAirwindows/blob/main/rack/core/src/lib.rs)
shared with Consolidated for polyphony and CV. The [SDK test
host](https://github.com/robhanlon22/rsAirwindows/blob/main/validation/rack.cpp)
loads all 565 models and exercises real audio, bypass, patch settings and
per-voice modulation.

When refactoring, record a VST3 baseline before editing the processor. Rebuild
the bundles and compare both processing precisions. AUv2, AUv3 and LV2 process
32-bit float audio. CLAP and VST3 support both 32-bit and 64-bit float audio.
For audio fixes, add a regression test and compare with the corrected C++
reference. The `--upstream` profile measures the difference from the original.
The [comparison
guide](https://github.com/robhanlon22/rsAirwindows/blob/main/validation/README.md)
covers both workflows. The [validation
record](https://github.com/robhanlon22/rsAirwindows/blob/main/VALIDATION.md)
lists the signals, sample rates, known differences, and limits of each
comparison.

<h2 id="contributing">Contribute</h2>

- Follow the [contributing
  guide](https://github.com/robhanlon22/rsAirwindows/blob/main/CONTRIBUTING.md)
  to add a processor or change controls while preserving existing sessions.
- [Compare two Airwindows revisions](https://github.com/robhanlon22/rsAirwindows/blob/main/CONTRIBUTING.md#sync-with-airwindows)
  to see which effects and [Plus variants](https://github.com/robhanlon22/rsAirwindowsPlus) need review.
- See the [manual build
  instructions](https://github.com/robhanlon22/rsAirwindowsDocs) to update a
  page or preview the site locally.

<h2 id="credits">Sources and credits</h2>

Chris Johnson wrote [Airwindows](https://github.com/airwindows/airwindows),
the
[Airwindopedia](https://github.com/robhanlon22/rsAirwindows/blob/main/Airwindopedia.txt)
and the original [plug-in articles](https://www.airwindows.com/). Paul Walker
created [Airwindows Consolidated](https://github.com/baconpaul/airwin2rack).
The [original
registry](https://github.com/robhanlon22/rsAirwindows/blob/main/manual/registry.tsv)
supplies categories, mono compatibility, and the Basic, Recommended, and
Latest collections. The [offline
browser](https://robhanlon22.github.io/rsAirwindows/api/airwindows_manual/struct.Entry.html)
and the [Rust catalog
exporter](https://github.com/robhanlon22/rsAirwindows/blob/main/manual/src/bin/export_catalog.rs)
share listening notes, control names, defaults, and timing with each effect
page.

See the [MIT license](https://robhanlon22.github.io/rsAirwindows/LICENSE.txt),
the [registry
license](https://robhanlon22.github.io/rsAirwindows/consolidated/LICENSE.txt)
and [third-party
notices](https://github.com/robhanlon22/rsAirwindows/blob/main/THIRD_PARTY.txt)
for the plug-ins. The site uses
[Inter](https://robhanlon22.github.io/rsAirwindows/Inter-LICENSE.txt) and
[Lucide icons](https://robhanlon22.github.io/rsAirwindows/Lucide-LICENSE.txt).
