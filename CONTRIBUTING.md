# Contributing to rsAirwindows

You can change a processor and check its sound without installing a
plug-in. Install the [build tools](README.md#build), then try the Rust
tests for TapeDelay2, a tape echo with variable speed.

```sh
git clone https://github.com/robhanlon22/rsAirwindows.git
cd rsAirwindows
cargo test --locked -p rs-tape-delay2 --lib
```

The tests check the processor and its state. The native comparisons are
marked `ignored` until you [build and verify the plug-ins](#test-the-packaged-plug-ins).
A source release also works for the Rust tests. Use a full clone for
Git history, upstream comparisons, and release rehearsals.

Run commands from the workspace root. The [porting notes](PORTING.md)
trace the same effect from its controls to the audio thread. To work
on a different effect, find its folder under [plugins/](plugins/) and
use the package name from its `Cargo.toml`.

[Check a change](#check-a-change) · [Build a format](#build-a-format) ·
[Add a processor](#declaring-an-effect) · [Local checks](#local-checks) ·
[Submit a pull request](#submit-a-pull-request)

## Check a change

Choose the closest test first. The [workspace checks](#local-checks)
include native test libraries for all 565 processors.

| Change | Focused check |
| --- | --- |
| One kernel | `cargo test --locked -p rs-tape-delay2 --lib` |
| Shared signal processing | `cargo test --locked -p airwindows-dsp` |
| Names, identities, or display values | `cargo test --locked -p airwindows-catalog` |
| Direct Rust API, timing, or noise | `cargo test --locked -p airwindows-processors` |
| Browser, articles, or presets | `cargo test --locked -p airwindows-manual` |
| Host integration | [Test the packaged plug-ins](#test-the-packaged-plug-ins) |
| Editor or meter tap | [Check console displays and gestures](VALIDATION.md#0100) with the editor open and closed |
| Guide or effect page | [Edit the manual](docs/manual/README.md) |

For a change to the sound, [record a baseline](validation/README.md#comparing-rust-revisions)
before editing. Compare both precisions on the same signals and block
boundaries. Include every caller of a shared stage. Cover the failing
input with a regression test and [record the difference](#document-a-correction).

The workspace uses Rust 2024 and [lints](Cargo.toml) adapted from
[BeautifulRust](https://github.com/morganlinton/BeautifulRust). Keep
rounding and quantization explicit. For a deliberate exception, use a
narrow `#[expect(..., reason = "…")]`. Explain ownership, lifetime, and
threading assumptions beside each unsafe operation. The kernels forbid
unsafe code.

## Linux build dependencies

On Ubuntu 24.04, install the compiler tools. The reference host tests
also need `clang++` with C++20 support and Python 3.

```sh
sudo apt-get update
sudo apt-get install build-essential pkg-config clang python3
```

For the X11 console editors and host checks, install these runtime
libraries, fonts, a virtual X11 display, and the Lilv discovery tools.
You can build a plug-in without a running display.

```sh
sudo apt-get install libx11-xcb1 libxkbcommon-x11-0 libxcb-cursor0 \
  libxcb-shape0 libxcb-xfixes0 libxcb-randr0 libxcb-xinput0 libxkbfile1 \
  libfontconfig1 libegl1 libegl-mesa0 libgl1 libgl1-mesa-dri libgles2 \
  fonts-dejavu-core xvfb xauth lilv-utils
```

For a 32-bit host, also install the [i686 libraries](#32-bit-hosts).
The [Rack SDK](#vcv-rack-2) has its own requirements.

## Build a format

Run `cargo xtask` to list the [workspace tasks](xtask/src/main.rs) or
`cargo xtask package --help` to see the [format choices](xtask/src/lib.rs)
on this machine. The [Cargo alias](.cargo/config.toml) runs the repository’s
own task runner with the locked dependencies.

Use exact, case-sensitive names with or without `rs`. The following
commands build just the named effects.

| Selection | Command |
| --- | --- |
| CLAP | `cargo xtask package clap rsSlew4` |
| VST3 | `cargo xtask package vst3 rsPocketVerbs` |
| AUv2 on macOS | `cargo xtask package au rsSlew4` |
| AUv2 and VST3 on macOS | `cargo xtask package both Slew4 TapeDelay2` |
| All per-effect formats on this platform | `cargo xtask package all rsClipOnly3 rsMackity rsSlew4` |

`all` means CLAP and VST3, plus AUv2 on macOS. **Omitting the effect
names selects every effect.** A bare `cargo xtask package` can produce
over a thousand binaries. The three catalog formats below always include
all 565 entries. Give each its own command with no effect names.

| Platform | Command | Local output |
| --- | --- | --- |
| macOS 14 or later | `cargo xtask package auv3` | `dist/auv3/rsAirwindows.app` |
| Linux | `cargo xtask package lv2` | `dist/lv2/rsAirwindows.lv2/` |
| Apple silicon or x86-64 Linux | `cargo xtask package rack` | A `.vcvplugin` in `dist/` after [SDK setup](#vcv-rack-2) |

Each desktop format gets its own directory and local ZIP containing
the current selection, [installation guide](INSTALL.txt), and notices.
Other effects built earlier can still be present in the directory.
To isolate a build, pass `--out` to both commands below. If the packager
refuses to replace unrelated files or symlinks, use a fresh directory.

## Test the packaged plug-ins

The verifier loads trusted local builds without installing them. Give
`package` and `verify` the same format, names, architecture, and output
directory. For example, isolate two VST3 plug-ins in `target/listen/`.

```sh
cargo xtask package vst3 --out target/listen rsTapeDelay2 rsSlew4
cargo xtask verify vst3 --out target/listen rsTapeDelay2 rsSlew4
```

For each selected [CLAP](clap/README.md), [VST3](vst3/README.md), and
[AUv2](au/README.md) binary, the verifier requires exactly one successful
comparison with its Rust kernel. It exercises both sample precisions where
available. A successful comparison checks the adapter. Use the
[reference harness](validation/README.md) to compare the sound with
Airwindows C++.

For the catalog builds, see [AUv3](VALIDATION.md#auv3-on-macos),
[LV2](VALIDATION.md#lv2-on-linux), and [VCV Rack 2](VALIDATION.md#vcv-rack-2).
AUv3 verification needs a logged-in desktop. LV2 verification needs X11
and the Lilv tools. Run these checks before moving any files out of `dist/`.

## 32-bit hosts

Build for the **host process**. The `--i686` flag selects 32-bit x86
CLAP and VST3 on Windows and Linux, plus LV2 on Linux. It also selects
a matching verification host. CLAP and VST3 accept both 32-bit and
64-bit float samples at either process width. LV2 uses 32-bit float.

On Windows, install the x86 C++ tools with Visual Studio Build Tools
and run `rustup target add i686-pc-windows-msvc`.

On x86-64 Ubuntu 24.04, add multilib support and the 32-bit editor
libraries alongside the native tools.

```sh
rustup target add i686-unknown-linux-gnu
sudo dpkg --add-architecture i386
sudo apt-get update
sudo apt-get install gcc-multilib libx11-xcb1:i386 libxkbcommon-x11-0:i386 \
  libxcb-cursor0:i386 libxcb-shape0:i386 libxcb-xfixes0:i386 libxcb-randr0:i386 \
  libxcb-xinput0:i386 libxkbfile1:i386 libfontconfig1:i386 libegl1:i386 \
  libegl-mesa0:i386 libgl1:i386 libgl1-mesa-dri:i386 libgles2:i386
```

Then build and load the plug-ins on the same operating system.

```sh
cargo xtask package all --i686 rsTapeDelay2
cargo xtask verify all --i686 rsTapeDelay2
```

The output goes to `dist/i686/`. For Linux LV2, replace
`all --i686 rsTapeDelay2` with `lv2 --i686` in both commands.
Keep the two architectures in separate scan paths. They use the same
plug-in IDs. See the [32-bit host checks](VALIDATION.md#32-bit-hosts).

## VCV Rack 2

Use a matching [Rack 2 SDK](https://vcvrack.com/manual/Building),
a C++17 compiler, Make, `jq`, `rsync`, and `zstd`. CI tests SDK 2.6.6.
On Ubuntu 24.04, add the SDK and display dependencies to the Linux tools.

```sh
sudo apt-get install jq rsync zstd libgl-dev libasound2-dev libjack-jackd2-0 \
  libpulse0 libx11-dev libxrandr-dev libxcursor-dev libxi-dev libxinerama-dev
```

Follow the [Rack build guide](rack/README.md#build) to set `RACK_DIR`
and load the staged package in the SDK. To check the voice routing, CV,
and processor bank without the SDK, run
`cargo test --locked -p airwindows-rack -p airwindows-rack-core`.

## Sync with Airwindows

To see which effects need review, compare two commits from Chris
Johnson’s [Airwindows repository](https://github.com/airwindows/airwindows).
Replace `BASE` with the last fully ported revision and `CANDIDATE` with
the revision you want to inspect. Both must be in your local Git history.

```sh
python3 -B .agents/skills/airwindows-sync/scripts/upstream_delta.py BASE CANDIDATE
```

The inventory reads the two Git trees without changing your checkout.
It lists changed VST and Audio Unit sources, related processors in
[rsAirwindowsPlus](https://github.com/robhanlon22/rsAirwindowsPlus),
and changes to the original documentation. Use the
[sync checklist](.agents/skills/airwindows-sync/SKILL.md) to plan a
full update or a single-effect backport. Make changes in rsAirwindows.

## Declaring an effect

Use [PurestGain](plugins/purest_gain/) as a template. Its crate compiles
the processor. The catalog reads the same metadata without constructing
audio state.

1. Create `plugins/<stem>/`. Use snake case for the directory
   (`purest_gain`) and hyphens in the package name (`rs-purest-gain`).
   Copy the [manifest](plugins/purest_gain/Cargo.toml) and change the
   package name. Keep the `cdylib` target and optional `au`, `clap`, and
   `vst3` features.
2. Define `METADATA` in [src/metadata.rs](plugins/purest_gain/src/metadata.rs).
   Supply the case-sensitive upstream name, ordered controls, and latency.
   Keep menu selectors and display mappings here. `Metadata::plugin_name()`
   adds the `rs` prefix.
3. Bind the kernel to its metadata with
   [`airwindows_dsp::plugin!`](dsp/src/descriptor.rs) in
   [src/lib.rs](plugins/purest_gain/src/lib.rs). Use `stereo` for
   `Kernel<N>` or `mono` for `MonoKernel<N>`. The macro defines
   `DESCRIPTOR`, the enabled entry points, and the shared test hooks.
4. Register the metadata module by path in the
   [catalog](catalog/src/lib.rs). Add its name once to `catalog!(...)`.
   Preserve the existing order. Add the same name as an empty feature
   in [processors/Cargo.toml](processors/Cargo.toml) for Rust callers.
5. Check the [direct processing profile](#direct-rust-processing), the
   [catalog tests](catalog/tests/catalog.rs), and the
   [manual entry](#update-the-plug-in-manual). Add an upstream name to
   [au-only.txt](validation/au-only.txt) if the reference comes from
   MacAU alone. Some stereo ports also use a MacAU reference.
6. Update `Cargo.lock` with `cargo check -p rs-purest-gain --lib`, using
   your new package name. Then run the locked checks.

For example, [Balanced](plugins/balanced/src/lib.rs) binds its
`Kernel<1>` implementation to a single control.

```rust
airwindows_dsp::plugin!(stereo, State, metadata::METADATA);
```

The compiler checks the control count. The processor checks the dynamic
host slice before `render` receives `&[f32; 1]` and the selected
`airwindows_dsp::Precision`. [Balanced’s metadata](plugins/balanced/src/metadata.rs)
shares its `shift` calculation with the kernel. For multiple controls,
destructure the array in catalog order as in [BitShiftPan](plugins/bit_shift_pan/src/lib.rs).

A mono AUv2 component uses [one kernel](dsp/src/descriptor.rs).
In a stereo layout, the native adapters and direct Rust processors give
mono kernels separate left and right histories.
[SampleUndelay](plugins/sample_undelay/src/lib.rs) uses `Dual` for a stereo
host with a one-channel kernel. Keep effect-specific tests with the kernel.
Use the [shared checks](validation/src/checks.rs) for reset, allocation,
and comparisons across formats.

Keep this catalog for Airwindows ports. Develop variants in
[rsAirwindowsPlus](https://github.com/robhanlon22/rsAirwindowsPlus).
Use `.variant_of("Parent")` there to identify the upstream name. Preserve
the parent’s ID and behavior. Update the [sync inventory](.agents/skills/airwindows-sync/scripts/upstream_delta.py)
when a new parent needs follow-up, and compare each variant against its own renders.

### Direct Rust processing

Each `plugin!` declaration binds the original double path and a
[clean rendering path](dsp/src/direct.rs). The [processor crate](processors/README.md)
compiles the selected kernels in catalog order. For a specialized path,
share signal stages with the native kernel, implement `CleanKernel<N>`,
and add `; clean = Clean` after the metadata or paired kernel.

Review the [capability profiles](processors/profiles.rs). Distinguish
intentional sources from incidental noise. Keep random state local and
advance it on its design clock. Check the [reference rate](validation/design-rates.csv),
output word grid, setup latency, and dry endpoint. Some mix controls affect
only part of the signal chain. Add a render to the
[consumer tests](processors/tests/) for each new capability.

## Plug-in identity

Pass the canonical name to `Metadata::stereo` or `Metadata::mono`.
For `PurestGain` the host name is `rsPurestGain` and the qualified ID is
`rsAirwindows.PurestGain`. The [identity code](dsp/src/identity.rs) computes
a 64-bit FNV-1a key over the qualified ID at compile time and stores it
in big-endian order.

| Format | Identity |
| --- | --- |
| CLAP | Qualified ID |
| VST3 | Processor or controller prefix followed by the eight-byte key |
| AUv2 | Last four base-36 digits of the key |
| AUv3 | Same four-digit conversion after extending the hash with `.AUv3` |
| LV2 | Source name in a URI such as `https://github.com/robhanlon22/rsAirwindows#PurestGain` |
| VCV Rack 2 | [Model slug](packaging/src/rack.rs) within the rsAirwindows package |

Both Audio Units use manufacturer `rsAw` and type `aufx`. Individual
macOS bundles append `.au`, `.clap`, or `.vst3` to the qualified ID.
All AUv3 entries share the extension `rsAirwindows.Suite.app.auv3`.
An LV2 console adds `-ui` to its plug-in URI for the editor.

Changing a canonical name changes the plug-in’s identity. A label change
leaves identity and automation order alone. Run the [catalog tests](catalog/tests/catalog.rs)
for duplicate names, keys, and subtypes. Preserve parameter order and
test state restoration in every affected adapter.

## Declaring controls

Put each label, normalized default, unit, and scale in the effect’s
metadata. Use the same mapping for the sound, host, and manual. Avoid
switching on an effect name or catalog position in shared code.

- **Labels.** Distinguish bands, stages, and channels. Use `.short("…")`
  for a VST3 title of at most 16 characters. Full and short titles each
  need to be unique within the effect.
- **Travel.** Use `Parameter::percent("Drive", 0.5)` for 0–100% or
  `.bipolar_percent()` for −100% to 100%. Prefer calibrated units when
  the mapping permits. A cutoff may use a percentage of Nyquist. Leave
  a ratio or Q unitless where appropriate.
- **Linear scales.** Use `.linear(min, max)` for an increasing range.
  [PurestGain](plugins/purest_gain/src/lib.rs) calls `GAIN.plain(x)` to
  read the declared dB value. LV2 uses physical endpoints and a matching
  [unit](https://lv2plug.in/ns/extensions/units) for linear controls.
  Keep CLAP event overrides local to CLAP. For example, BussColors4
  exposes ±25.71 dB in LV2 and ±18 in CLAP for its two trims.
- **Gain.** Use `.decibels()` when the normalized value is an amplitude
  and zero means silence. Use `.gain_db(maximum, exponent)` when the
  amplitude is `maximum * x.powf(exponent)`.
- **Curves.** Use `.curve(function)` for a monotone nonlinear or stepped
  readout. The parser inverts the curve and chooses the center of a
  plateau. [SampleUndelay](plugins/sample_undelay/src/lib.rs) shares
  rounding between the display and audio. Preserve arithmetic order
  and precision if an intermediate representation differs.
- **Menus.** Pass a constant menu to `.menu(...)` and use its
  `.index(control)` in the kernel, as in [EveryConsole](plugins/every_console/src/lib.rs).
  `Menu::new` uses the original VST bins. `Menu::indexed` rounds a
  one-based Float32 index. A `Menu::with_selector` implementation must
  visit each choice in order. Give each choice a distinct, nonempty label.
  Use `Metadata::menu_value` to convert back to normalized travel.

Check round trips with `cargo test --locked -p airwindows-catalog --test display`.
Exercise adjacent Float32 values at unusual thresholds, every evenly
spaced VST3 step, and typed values. The displayed setting should survive
a text edit. See the [host control conventions](PORTING.md#native-formats)
for each format.

### Report delay

Use `.with_latency(samples)` for fixed delay or
`.with_rate_dependent_latency` for delay that changes with sample rate.
For a non-automatable setup menu, use `.with_setup_latency` as in the
[setup fixture](validation/src/fixtures.rs). Compute the delay with the
kernel’s menu selector. Adapters reserve dry history at setup. CLAP
requests reactivation when the latency changes. Test the delay through
every adapter, including a bypass change partway through a block.

## Refactoring a signal path

Use `render` to show processing order. Compute mappings once per block
where the algorithm permits. Name each stage for what it does and keep
its history beside it. [Cabs](plugins/cabs/src/lib.rs) separates the
midpoint, cabinet response, and reconstruction. [Neverland](plugins/neverland/src/lib.rs)
changes the stage order for different models.

Check the single and double paths before sharing them. Preserve random
draw order, intermediate rounding, inactive delay histories, and the
start of parameter ramps. When converting a table, check both channels
and the final tap. CrickBass deliberately uses two different cabinets.
For standard dither paths, use `noise::Stereo::input` before processing
and `output` or `output_decorrelated` afterward.

### Keep the signal history

Allocate long histories at creation and clear them in place on `reset`.
Keep allocations, locks, GPU work, and host UI calls off the audio thread.
Choose explicitly whether a bypassed stage keeps running, freezes, or
clears its state.

- [PowerSag](plugins/power_sag/src/lib.rs) advances its clock after each
  frame. [Logical4](plugins/logical4/src/lib.rs) advances before the frame,
  even at an inactive stage. They share the [supply model](dsp/src/sag.rs).
- [ConsoleXChannel](plugins/console_x_channel/src/lib.rs) and
  [ConsoleXPre](plugins/console_x_pre/src/lib.rs) share a
  [strip](dsp/src/console/x.rs). Channel encodes the frame between the
  strip and its output filter. Buss has a different filter ramp and keeps
  a separate signal path.
- Keep [direct-form filters](dsp/src/filters/direct.rs) distinct from
  [transposed sections](dsp/src/biquad.rs). For moving poles, alternate
  unequal short blocks and sweep the controls. Check for ringing after
  the control stops, then measure the tail on silence. See the
  [retuning tests](validation/host/tests/native/retuning.rs). Fix a
  growing feedback term at its source.
- For a [delay](dsp/src/reverb/delay.rs), test the first impulse, wrap,
  retuning, and reset. Keep the cursor with the history unless several
  stages share a clock.

### Check the sample clock

Use `Descriptor::activate` at a fixed host rate. Reactivate when that
rate changes. The [activation tests](validation/src/checks.rs) compare
it with `Descriptor::create`, which computes each phase from a continuous
window as needed. Only activation builds a phase table for a known rate.
Forward `Preparation` to rate-dependent histories. A nested kernel
running at a design rate needs its own clock bounds.

The converter normally renders the first changed design tick separately.
Set `GROUP_TICKS` only when combining that tick with the following equal
controls preserves ramp endpoints, state updates, and noise order. A
local ramp may need `render_ticks` to consume the edit explicitly.
Compare grouped and single ticks at uneven block lengths, with signed
zero and both precisions.

## Document a correction

Keep an intentional signal change separate from a refactor. Include a
regression and the [C++ comparisons](validation/README.md). In the
[provenance ledger](validation/PROVENANCE.md) and [CSV](validation/provenance.csv),
reuse the ID for the same cause in another effect. For a new cause,
assign the next ID in its category and link a source, test, or pull request.
Keep coverage and totals current.

Describe the mechanism in the ledger and the audible effect in the
manual and [changelog](CHANGELOG.md). In tests and measurements, name
the signal, threshold, and observed result. For example, a filter can
replay an impulse stored before bypass. Reserve “note” and “hit” for
musical examples, named controls, and processors that use those events.

## Update the plug-in manual

Update [the guides and presets](docs/manual/README.md) alongside changes
to the plug-ins. Check the listening advice against the kernel. Each
effect needs a summary, listening notes, signal path, and category in
[the offline catalog](manual/README.md).

[rsAirwindowsDocs](https://github.com/robhanlon22/rsAirwindowsDocs) builds
the shared manual from a numbered source release of each product.
Use its local preview to try changes before a release.

## Console editors

Keep host window management in [airwindows-gpui](gpui/README.md), console
drawing and input in [airwindows-editor](editor/README.md), and automation
in the format adapter. Refer to the existing parameter indices. For
individual plug-ins, link the editor only through native format features.
The [panel interface](editor/bridge/src/lib.rs) lets the other effects build
without the renderer.

## Pre-commit checks

To use the [hooks](.pre-commit-config.yaml), install
[pre-commit](https://pre-commit.com/) and run these commands once per
clone. Linked worktrees share the hook.

```sh
pre-commit install --install-hooks --allow-missing-config
pre-commit run --all-files
```

The hook runs rustfmt on staged Rust files, Prettier on the manual, and
Ruff on Python. It checks JSON, TOML, YAML, whitespace, merge markers,
and filename case. If a formatter changes a file, review the diff, stage
the intended edits, and commit again. Use `cargo fmt` for the whole
workspace.

## Local checks

Run these from the repository root for workspace coverage.

```sh
cargo xtask check
cargo xtask test
```

- `check` runs rustfmt and Clippy on all workspace targets and features.
  Use `cargo xtask check --format` to apply formatting first.
- `test` runs Python sync tests and compiles the C++20 reference host
  tests with `clang++` on macOS and Linux. On every platform it builds
  each per-effect format in `target/native-tests/` and runs workspace
  tests, including the catalog exporter. The separate Rustdoc pass skips
  the `rs-*` crates because their only library target is a `cdylib`.
- For native tests invoked outside the task runner, set
  `RSAIRWINDOWS_TEST_LIBS` to the absolute directory containing
  `<format>/debug/`. Otherwise the host expects packaged bundles in
  `dist/`. To reuse trusted test libraries from the same build, run
  `cargo xtask test --prebuilt DIR`. CI uses `--exclude` to avoid repeating
  packages tested on separate workers.

Check the Rust API reference with warnings treated as errors.

```sh
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --all-features --no-deps
```

## Full catalog checks

Reserve this for a full native comparison. It builds every individual
plug-in, then exercises automation, long renders, and overload recovery.

```sh
cargo xtask package
cargo xtask verify
STRESS_BLOCKS=512 cargo test --locked --release -p airwindows-host --tests -- --include-ignored
```

The [integration tests](validation/host/tests/) load local binaries
directly. Use the [test processors](validation/src/fixtures.rs) to
exercise an adapter in isolation. Put effect-specific regressions in
the crate or [native host tests](validation/host/tests/native/).
Importing the whole effect’s `lib.rs` would register its tests twice.

## Numbered builds

Each verified push to `main` publishes a source release.
The tag `vN` points to the tested commit. `N` counts the commits along
its first-parent history, including itself. A merge counts once. The
projects number their builds independently.

Keep `0.0.0` in the development workspace. The
[release task](build/src/lib.rs) stamps the named source archive and
the disposable native build checkout. GitHub’s automatic source archives
contain the unstamped files.

| Where to look | Version |
| --- | --- |
| Release title, archive name, installation guide, CLAP and VST3 descriptors, macOS build number | `N` |
| Cargo packages and macOS short version | `N.0.0` |
| Audio Unit component version | `N` in the high 16 bits |
| VCV Rack 2 package | `2.N.0` |

### Releases

Run `cargo xtask release` in a full clone to rehearse from committed
`HEAD`. It checks an archive in a temporary directory and leaves the
checkout untouched. Use `cargo xtask release --stamp` only in a disposable
checkout, once before building. Keep generated versions out of Git.

Only the release job uses `--publish`. Rerun it on the original push to
resume an interrupted draft. The task checks the target, uploads the
source archive, and publishes the draft. Published releases are immutable.

### Publish the shared manual

The [manual repository](https://github.com/robhanlon22/rsAirwindowsDocs)
is scheduled to check all three projects for new releases every ten minutes.
It builds the site and Rust reference from verified source archives.
The [Pages workflow](.github/workflows/manual.yml) here checks for a new
manual on a separate ten-minute schedule. It verifies the release,
archive and site before deploying to the existing public URL.

Compare the [live manual version](https://robhanlon22.github.io/rsAirwindows/manual.json)
and [source builds](https://robhanlon22.github.io/rsAirwindows/sources.json)
with the [latest manual release](https://github.com/robhanlon22/rsAirwindowsDocs/releases/latest).
If a scheduled run is delayed, follow the
[publication checks](https://github.com/robhanlon22/rsAirwindowsDocs#publish).
To retry just the Pages check, run this command.

```sh
gh workflow run manual.yml --repo robhanlon22/rsAirwindows --ref main
```

## Updating GitHub Actions

Use full release tags in the workflows. [Dependabot](.github/dependabot.yml)
groups version updates weekly. For a manual change, install
[`gh-actions-lock`](https://github.com/github/gh-actions-lock) once with
`gh extension install github/gh-actions-lock`. After editing a workflow, run
these commands from the repository root.

```sh
gh actions-lock
gh actions-lock --verify
```

Review the changed commits in [actions.lock](.github/workflows/actions.lock)
and commit the lockfile with the workflows if it changed. For a quick
offline coverage check, run `gh actions-lock --verify-local`.

## Submit a pull request

[Report a bug](https://github.com/robhanlon22/rsAirwindows/issues) with
the plug-in name, build number, format, host, operating system, sample
rate, and steps to reproduce it. Include the control settings and what
you heard. A short test signal or minimal patch helps isolate the cause.

In the pull request, explain how to reproduce the change and name the
tests and platforms you used. Flag any differences in sound, timing,
state, or the Rust API. The merge message becomes part of the source
release notes.

The [Rust workflow](.github/workflows/rust.yml) runs four groups of
processor tests. Four workers build VST3 test libraries and two build
CLAP. Workers reuse libraries when their sources, build inputs, and runner
image match. VST3 uses optimization level 1 for long tests with debug
assertions and overflow checks. Workspace, native, recovery, and the
two C++ comparison jobs run separately.

For code changes and every push to `main`, native jobs build nine
effects per individual format. Linux and Windows exercise x86-64 and i686
plug-ins in matching hosts, including the ConsoleX2Pre editor. Linux
and 32-bit Windows compare the selection with Rust. macOS renders four
plug-ins per individual format and compares Meltdown’s Audio Unit with
its Rust kernel across automation edits. These checks also run on a
package cache hit. The AUv3, LV2, and Rack jobs check complete catalogs.

Merging and publishing require CodeQL and `verify`. Verification covers
workflow pins, lint, release rehearsal, Rustdoc, the shared guide parser,
processor and host tests, both C++ comparisons, CLAP and VST3 on Linux
and Windows at both widths, Linux LV2 at both widths, and Linux Rack.

[Prose-only pull requests](.github/workflows/changes.yml) keep the checks
and documentation jobs and skip native builds and processor tests.
Changes to presets, screenshots, packaging notices or workflow files
still run the full matrix. The [guide checker](https://github.com/robhanlon22/rsAirwindowsDocs#check-one-product)
uses the same renderer as the site.

The [macOS workflow](.github/workflows/macos.yml) reports its own results.
A missing runner leaves Mac coverage unconfirmed without delaying a
source release. One Mac checks the desktop plug-ins and AUv3, another
checks Rack. A manual Rust run requires every platform and packages all
565 effects per format, with separate workers for the Mac formats.
