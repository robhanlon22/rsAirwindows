# Working on the Rust port

Develop against this workspace. The original Airwindows repository is maintained separately by Chris Johnson.

For an upstream sync or a single-effect backport, use [`$airwindows-sync`](.agents/skills/airwindows-sync/SKILL.md). It includes a read-only inventory of changes between two upstream commits, the Rust porting workflow and the checks for CLAP, VST3 and Audio Units.

Run `cargo xtask` to list the [workspace tasks](xtask/src/main.rs). The runner uses the pinned Rust toolchain and needs no separate installation. Append `--help` to a task to see its options. Run `cargo xtask check` for the same formatting and Clippy checks as [CI](.github/workflows/rust.yml). Use `cargo xtask check --format` to apply formatting first.

All crates inherit Rust 2024 and the [workspace lints](Cargo.toml), adapted from [BeautifulRust](https://github.com/morganlinton/BeautifulRust). Keep conversions that deliberately round or quantize a signal explicit. For an intentional exception, use a narrowly scoped `#[expect(..., reason = "...")]` and explain the behavior being preserved.

1. Find the processor in [plugins/](plugins/). Keep the canonical name, control order, defaults and host ranges stable when editing labels. Put shared algorithms in [airwindows-dsp](dsp/src/lib.rs) and host-specific behavior in the adapter that owns it.
2. Keep memory allocation out of rendering. Retain each effect's state across blocks and reuse its storage on reset. Avoid changing operation order or rounding without measuring both output precisions.
3. Cover any behavior change with a regression test. For an intentional change from the pinned sources, document the failing case and compare it with the original using the [validation harness](validation/README.md).
4. Run the [local checks](#local-checks). Build with `cargo xtask package all <Name>` and compare the native plug-ins with `cargo xtask verify all <Name>`.

## Shared product support

The individual plug-ins, rsAirwindowsConsolidated and rsMeter share a few
small crates. A consumer pins its dependencies to the same suite commit.
Each product owns its identifiers, control layout, state, editor policy,
audio processing and independent host checks.

- [CLAP](clap/core) owns the child window lifecycle and gesture queue.
  [VST3](vst3/core) provides single and split factories and class IDs.
  [AUv2](au/core) validates planar buffers, pulls audio, manages render
  timestamps and delivers notifications on macOS.
  [AUv3](auv3/core) shares bus setup, scheduled parameter events and state
  dictionaries. The [suite extension](auv3/src) selects one processor by subtype.
  [LV2](lv2/core) shares feature lookup, stereo scratch buffers and X11 UI support.
  The [suite bundle](lv2/src) pairs one descriptor per effect with its
  [control ports and discovery data](lv2/src/manifest.rs).
- [airwindows-host-kit](host-kit) loads trusted VST3 modules. The optional
  `native` feature checks editor attachment, resizing and host timers in a real parent window.
- [airwindows-packaging](packaging/core) stages bundles and checks archives.
  `Target` determines the binary architecture and VST3 bundle path. The crate
  also verifies staged LV2 bundles with Lilv and Rack packages with the Rack SDK.
  Desktop products use [the shared format selector and packager](packaging/core/src/desktop.rs)
  behind the `desktop` feature. [airwindows-build](build) stamps and
  publishes the calling repository's release. Always pass the product's
  own version and keep build tools out of plug-ins and DSP dependencies.
- [airwindows-rack-core](rack/core) buffers up to 16 stereo voices and
  applies the controls and CV for each block. The [Rack adapter](rack/src)
  owns the model slugs, native widgets and patch keys. Keep parameter
  indices in descriptor order, followed by the CV depths and two trims.
- [airwindows-manual](manual/README.md) builds the native browser and web
  catalog from the same notes. Run its tests with `--all-features` to
  include the downloadable Consolidated presets.

## Console editors

Keep host window management in [airwindows-gpui](gpui/README.md), console drawing and input in [airwindows-editor](editor/README.md), and automation in each format adapter. An editor uses the descriptor’s existing parameter indices. Link its factory only from the native format features. The [panel interface](editor/bridge/src/lib.rs) lets the other plug-ins build without a renderer.

Follow the [console verification steps](VALIDATION.md#0100) when changing a display, meter tap or host callback. Check the signal with the window open and closed. Keep allocations, locks, GPU work and host UI calls out of audio processing.

## Refactoring a signal path

Use `render` to show the order of processing. Compute control mappings once per block, name the state that survives between samples, and give each stage a function that describes what it does. [Cabs](plugins/cabs/src/lib.rs) shows the midpoint, cabinet response and reconstruction. [Neverland](plugins/neverland/src/lib.rs) shows how a model can change the stage order in a shared processor.

Check the single and double paths before sharing them. Preserve the order of random draws, intermediate rounding, inactive delay histories and the starting values of parameter ramps. For a table conversion, check both channels and the final tap. CrickBass deliberately uses two different cabinets. Compare the previous and revised kernels on the same inputs across block boundaries, then run the [C++ comparisons](validation/README.md). Document any intentional differences and add a regression for the failing input.

A shared stage should own the history it updates and make its timing clear. For example, [ConsoleXChannel](plugins/console_x_channel/src/lib.rs) and [ConsoleXPre](plugins/console_x_pre/src/lib.rs) share a [strip](dsp/src/console/x.rs). Channel encodes the frame between the strip and its output filter. Buss keeps a separate signal path because its filters ramp differently.

Keep [direct-form filters](dsp/src/filters/direct.rs) distinct from [transposed sections](dsp/src/biquad.rs). Specify whether a bypassed stage keeps running, freezes or clears its history. For a [delay](dsp/src/reverb/delay.rs), test the first impulse, wrap, retuning and reset. The processor decides when to advance noise, apply dither and interpolate controls.

Use `Descriptor::activate` to create an effect for a fixed host rate. Reactivate when the project clock changes. The [activation checks](validation/src/checks.rs) use `Descriptor::create` as an independent reference. With no rate supplied, it reads a continuous window and computes each phase as needed. Only activation builds a table of phases for the project rate. A wrapper that owns a rate-dependent history should forward `Preparation` to that history. A nested kernel running on a different design clock must use its own clock bounds.

By default the converter renders the first changed design tick separately. Set `GROUP_TICKS` only if rendering the edit with subsequent identical controls preserves the ramp endpoint, state updates and noise sequence. A kernel with a local ramp may need to implement `render_ticks` to consume the changed tick explicitly. Compare grouped and single ticks with uneven block lengths, signed zero and both precisions.

Allocate long histories when the effect is created and clear them in place in `reset`. Keep the cursor with the history unless several stages share a clock. [PowerSag](plugins/power_sag/src/lib.rs) advances its clock after each frame. [Logical4](plugins/logical4/src/lib.rs) advances before the frame, even when a stage is inactive. Both use the same [supply model](dsp/src/sag.rs).

When testing moving poles, alternate short blocks of unequal length as well as full parameter sweeps. Listen for ringing after the control stops and check the tail numerically on silence. See [the retuning regressions](validation/host/tests/native/retuning.rs). Avoid changing the output gain to hide a growing feedback term.

Record a [Rust baseline](validation/README.md#comparing-rust-revisions) before changing shared code. Include every caller in the comparison, even if its own crate is unchanged. Keep a deliberate correction in a separate commit with a regression test.

## Declaring an effect

Use [PurestGain](plugins/purest_gain/) as a template. The effect owns its signal chain. The catalog and the plug-in compile the same small metadata module. Reading the catalog never constructs a processor.

1. Create `plugins/<stem>/` using snake case for the directory (`purest_gain`) and hyphens for the package name (`rs-purest-gain`). Copy the [manifest](plugins/purest_gain/Cargo.toml) and set the package name. The library is a `cdylib` with optional `au`, `clap` and `vst3` features.
2. In [src/metadata.rs](plugins/purest_gain/src/metadata.rs), define `METADATA` with the canonical upstream name, ordered controls and latency. Keep any display and menu selectors here so the kernel and every adapter use the same mappings. `Metadata::plugin_name()` adds the `rs` prefix.
3. In [src/lib.rs](plugins/purest_gain/src/lib.rs), declare the plug-in once with [`airwindows_dsp::plugin!`](dsp/src/descriptor.rs). Pass `stereo` for `Kernel<N>` or `mono` for `MonoKernel<N>`, the kernel type and the metadata. A mono AU runs one kernel. Its CLAP, VST3, LV2 and direct reference each run two independent kernels, one per channel. [SampleUndelay](plugins/sample_undelay/src/lib.rs) shows how to use `Dual` for a stereo host with a one-channel kernel.
4. Register the metadata module by path in the [catalog](catalog/src/lib.rs). Add the module name once in `catalog!(...)`. Each entry uses that name for the crate directory and reads `METADATA` from the same module. Preserve the existing order. The catalog depends only on `airwindows-dsp`. Add the same module name as an empty feature in [processors/Cargo.toml](processors/Cargo.toml) so Rust callers can select it individually.
5. Update the [catalog completeness test](catalog/tests/catalog.rs) and [document the effect](#update-the-plug-in-manual). For a port whose only reference is MacAU, add its upstream name to [the AU reference list](validation/au-only.txt). A stereo port may also need a MacAU reference. Run `cargo check -p rs-purest-gain --lib` with the new package name to update `Cargo.lock` before the locked checks.

For example, [Balanced](plugins/balanced/src/metadata.rs) shares the `shift` function between the readout and the kernel. Its [library](plugins/balanced/src/lib.rs) binds the control count and channel layout at compile time.

```rust
airwindows_dsp::plugin!(stereo, State, metadata::METADATA);
```

The macro defines `DESCRIPTOR` and exports the enabled host entry points. Test builds use the same descriptor for [allocation, reset and native comparisons](validation/src/checks.rs). Keep direct regression tests alongside the kernel.

The [Balanced kernel](plugins/balanced/src/lib.rs) implements `Kernel<1>` for `State`. Its `render` method takes `params: &[f32; 1]` and the current `airwindows_dsp::Precision`. The compiler checks that the parameter count matches the descriptor. For multiple controls, destructure the array in catalog order, as in [BitShiftPan](plugins/bit_shift_pan/src/lib.rs). The processor validates the host's dynamic parameter list before calling the kernel.

Append fork variants after the upstream entries and use `.variant_of("Parent")` with the upstream catalog name. Preserve the parent’s ID and behavior. Update the [sync inventory](.agents/skills/airwindows-sync/scripts/upstream_delta.py) and its tests. Compare the variant to its own renders and verify that the parent still passes the C++ comparisons.

Use `.with_latency(samples)` for fixed latency and `.with_rate_dependent_latency` for sample-rate changes. A non-automatable menu that changes the delay can use `.with_setup_latency`, as in [Madoggy](plugins/madoggy/src/metadata.rs). Use the kernel’s menu selector to compute the delay. The adapters reserve dry history at setup. CLAP requests reactivation to change the delay. Test any new latency through every adapter, including a bypass change partway through a block. For the standard dither paths, use `noise::Stereo::input` before processing and `output` or `output_decorrelated` afterward. Keep any processor-specific noise draws in their original order.

### Direct Rust processing

Each `plugin!` declaration binds the original double path and the [clean graph adapter](dsp/src/direct.rs). The [processor crate](processors/README.md) compiles the selected kernels in catalog order. Mono and paired declarations get two independent mono histories. To specialize the frame calculation, share the signal stages with the native kernel, implement `CleanKernel<N>` and add `; clean = Clean` after the metadata or paired kernel.

Review the [direct capabilities](processors/profiles.rs) when adding or changing a kernel. Distinguish intentional sources from host noise. Keep random state local and advance it on its design clock. Check the [reference rate](validation/design-rates.csv), output word grid, setup latency and dry endpoint. Some mix controls adjust only part of a signal chain. Run the [consumer tests](processors/tests/) with `cargo test --locked -p airwindows-processors` and include a render that exercises each new capability.

## Plug-in identity

Pass the case-sensitive effect name to `Metadata::stereo` or `Metadata::mono`.
For `PurestGain` this gives the host name `rsPurestGain` and catalog and CLAP ID
`rsAirwindows.PurestGain`. The [identity module](dsp/src/identity.rs) computes
FNV-1a 64 over the qualified ID at compile time and stores the key in big-endian
order. VST3 prefixes that key with a processor or controller tag. AUv2
uses the last four base-36 digits of the key as its subtype. AUv3 extends
the hash with `.AUv3` before taking the same four digits. Both use
manufacturer `rsAw` and type `aufx`. Each individual macOS bundle appends
`.au`, `.clap` or `.vst3` to the qualified ID. All AUv3 entries share
the extension `rsAirwindows.Suite.app.auv3`.

The LV2 URI uses the effect's source name, as in
`https://github.com/robhanlon22/rsAirwindows#PurestGain`. Ports 0–3 are
stereo input and output. Processor controls follow in declaration order
with symbols `p1`, `p2`, and so on. The last two ports are `enabled` and
`latency`. A console editor adds `-ui` to the plug-in URI.
Controls declared with `Parameter::linear` use the physical endpoints
and the matching [LV2 unit](https://lv2plug.in/ns/extensions/units).
For example, BussColors4 uses ±25.71 dB for both trims. Its CLAP event
range of ±18 applies only to CLAP. Nonlinear controls keep normalized
travel so that hosts can reach plateaus and silent endpoints.

Run [catalog tests](catalog/tests/catalog.rs) to catch duplicate names, keys
and subtypes. Changing a canonical name changes every format’s identity.
Changing a control label leaves identity and automation order alone.

## Declaring controls

Keep each label, normalized default, unit and scale in the effect’s metadata. All adapters and the manual read that definition. Avoid branching on an effect name or a catalog position in shared code.

- Give every control a distinct name, including the band or channel where useful. Add `.short("…")` for a compact VST3 title of at most 16 characters. Both names must be unique within the effect.
- Use `Parameter::percent("Drive", 0.5)` for 0–100% of knob travel and `.bipolar_percent()` for −100% to 100%. Prefer calibrated units when the DSP supports them. A cutoff that depends on sample rate may call for a percentage of Nyquist. Leave a ratio or Q unitless when appropriate.
- Use `.linear(min, max)` for an increasing range. [PurestGain](plugins/purest_gain/src/lib.rs) uses `GAIN.plain(x)` in the kernel to reuse its declared dB range. Use `.decibels()` when the normalized value is an amplitude and zero means silence. Use `.gain_db(maximum, exponent)` for gain equal to `maximum * x.powf(exponent)`.
- Use `.curve(function)` for a monotone nonlinear or stepped readout. The text parser inverts the curve, choosing the center of a step when several values have the same label. [SampleUndelay](plugins/sample_undelay/src/lib.rs) shares its rounding functions between readouts and DSP. Preserve the original arithmetic order and precision when a processor uses a different intermediate representation.
- Declare a `const` menu and pass it to `.menu(...)`. Select the mode in the kernel with the same menu's `.index(control)`, as in [EveryConsole](plugins/every_console/src/lib.rs). `Menu::new` uses the original VST bins. `Menu::indexed` rounds a one-based Float32 index. `Menu::with_selector` supports other thresholds. Each entry needs a distinct, nonempty label. Custom selectors must visit every choice in order as the control increases. Use `Metadata::menu_value` for the reverse mapping. Verify each evenly spaced VST3 step selects the intended choice. AUv2, CLAP and LV2 pass whole-number indices. AUv3 uses normalized values with a string conversion for each menu. Keep normalized values inside processors and presets.

Run `cargo test --locked -p airwindows-catalog --test display` for catalog round trips. Cover unusual transitions at adjacent Float32 values and check that typing the displayed value preserves the audible setting.

## Update the plug-in manual

When changing an effect, check its guide against the processing code.
For new effects, add a summary, listening notes and a category. The
[manual build instructions](site/README.md) explain how to check the
catalog, preview the site and update the upstream references.

## Pre-commit checks

Install [pre-commit](https://pre-commit.com/) and run these commands once per clone from the repository root. The first command prepares the cached tools and installs the Git hook. Linked worktrees share it. Branches without the configuration still work.

```sh
pre-commit install --install-hooks --allow-missing-config
pre-commit run --all-files
```

On commit, [the hook](.pre-commit-config.yaml) runs rustfmt directly on staged Rust files, Prettier on the manual and Ruff on Python. It also checks JSON, TOML, YAML, whitespace, merge markers and filename case. If a formatter changes a file, review the diff, stage the intended edits and commit again.

Use `cargo fmt` to format the whole Rust workspace. Clippy, builds and tests stay in the [local checks](#local-checks) and CI.

## Local checks

Run these from the repository root before opening a pull request. They match
the [CI checks](.github/workflows/rust.yml). On macOS and Linux, `cargo xtask test`
also runs the Python sync tests and the C++ reference host tests. On every
platform it builds the supported native test libraries in `target/native-tests/` and runs the workspace tests
and catalog exporter tests against the checkout. The separate doctest pass
skips the `rs-*` plug-ins because their only library target is a `cdylib`.
Their unit and native tests still run. Use `cargo xtask test` on a
fresh clone. Running native tests directly with `cargo test` expects bundles
in `dist/` unless `RSAIRWINDOWS_TEST_LIBS` points at the absolute path to
the test libraries. Building the manual requires Node.js 26 and npm.

Four Linux jobs run the processor unit tests in parallel. Four workers build
the VST3 test libraries and two build CLAP. Each worker reuses its libraries
when the source, build inputs and runner image match. VST3 uses optimization
level 1 for long renders with debug assertions and overflow checks enabled.

The workspace, native and recovery tests run on separate workers alongside
the two [C++ comparisons](validation/README.md). To reuse trusted test
libraries from the same build, run `cargo xtask test --prebuilt DIR` with
libraries in `DIR/<format>/debug`. CI uses `--exclude` for packages whose
unit and integration tests run separately. Local `cargo xtask test` still
runs every suite.

The per-effect builds package eight effects per format on pull requests
and pushes to `main`. A manual run packages all 568. Linux and Windows
exercise both x64 and i686 plug-ins in matching host processes, including
the ConsoleX2Pre editor. Linux and 32-bit Windows also compare the selected
bundles with the Rust processors. macOS loads and renders four plug-ins per
individual format. These checks also run on a package cache hit. See
[32-bit verification](VALIDATION.md#32-bit-hosts). The Mac AU job also
checks the complete [AUv3 catalog](VALIDATION.md#auv3-on-macos). Separate
[Rack host checks](VALIDATION.md#vcv-rack-2) run on Linux x64 and Mac arm64.
Both [Linux LV2 jobs](VALIDATION.md#lv2-on-linux) load all 568 entries.

The `main` ruleset requires code scanning and `verify-linux`. The latter waits for the Linux checks,
including the action lockfile, documentation, tests, C++ comparisons and
CLAP, VST3 and LV2 at both widths, and the 64-bit Rack package. Windows and macOS run in a separate optional
matrix. Their queues and failures never delay merging or publishing the
manual. A manual full-catalog run still reports failures on every platform.

```sh
cargo xtask check
cargo xtask test
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --all-features --no-deps
npm --prefix site ci --ignore-scripts
npm --prefix site run build
```

## Releases

Every push to `main` publishes a source release and the manual after both
`verify-linux` and all CodeQL jobs succeed.
The tag `vN` points to the tested commit. N counts its first-parent
history, including the commit itself. A merge counts once regardless of
the size of its side branch. Rebuilding a revision keeps its number.
Use the merge message to explain changes and any action users should take.
The notes list the commits that landed in that push.

Keep the development version at `0.0.0`. The versioned source tarball and
native CI builds use [the same Rust task](build/src/lib.rs) to set Cargo
versions and the installation heading. The release title, archive name,
installation guide, CLAP and VST3 descriptors and Mac build number use N.
Cargo and the Mac bundle’s short version use `N.0.0`. The Audio Unit packs
N into the high 16 bits. GitHub’s automatic source links contain the original checkout.
To stamp a disposable full clone locally, run `cargo xtask release --stamp`
once before building. Never commit the generated values.

Run `cargo xtask release` in a full clone to build and check the archive
in a temporary directory. This rehearsal leaves the checkout untouched.
Only the release job on a push to main uses `--publish`. Rerun that job on
the original push to resume an interrupted draft. The task checks its target,
uploads the archive and publishes the draft. Published releases stay intact.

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

## Full catalog checks

Build the full catalog before running the native hosts. Each host loads the
bundles from `dist/` without installing them. To check just the effects you
changed, see the [AU](au/README.md), [CLAP](clap/README.md) and [VST3](vst3/README.md) examples.

```sh
cargo xtask package
cargo xtask verify
STRESS_BLOCKS=512 cargo test --locked --release -p airwindows-host --tests -- --include-ignored
```

`cargo xtask verify` opens the bundles built by `cargo xtask package`. Pass
the same format, output directory and effect names to both commands.
Each effect’s test executable compares its kernel with both CLAP and VST3
precisions and, on macOS, the AU. The verifier requires one successful
comparison per selected plug-in and format. The [integration tests](validation/host/tests/)
load native binaries directly for automation, signal and overload checks.
Use the [test processors](validation/src/fixtures.rs) to exercise an adapter
in isolation. Put regressions that depend on a particular effect in its
crate or the [native host](validation/host/tests/native/). Importing an
effect’s entire `lib.rs` would register its tests a second time.

The [runner and packager](xtask/src/lib.rs) share the package arguments.
The [packager](packaging/src/build.rs) selects one feature at a time and writes
each artifact to `target/standalone/<format>/`.
`--all-features` checks the adapters together in CI. The `plugin` profile
uses full link-time optimization and one code generation unit. The packager
checks compiler inputs and exported symbols before [signing on macOS](packaging/src/bundle.rs) or [staging the native file](packaging/src/portable.rs).

For comparisons against the pinned Airwindows sources, follow the
[validation instructions](validation/README.md). The [validation record](VALIDATION.md)
documents the signals, sample rates and limits of those tests.

When fixing a bug, update the [provenance ledger](validation/PROVENANCE.md)
and [CSV](validation/provenance.csv). Reuse an ID for the same cause in
another effect. For a new cause, assign the next ID in its category and
link the source, test or pull request. Keep the coverage and totals current.

Describe the failure mechanism in the ledger and the audible effect in the
manual and changelog. In validation reports, comments and test names,
identify the signal and the behavior you measured. For example, a filter
can replay an impulse stored before bypass. Give the measured peak or
threshold when a test checks the output level. Reserve “note” and “hit”
for musical examples, named controls and processors that use those events.
