# Working on the Rust port

Develop against this workspace. The original Airwindows repository is maintained separately by Chris Johnson.

For an upstream sync or a single-effect backport, use [`$airwindows-sync`](.agents/skills/airwindows-sync/SKILL.md). It includes a read-only inventory of changes between two upstream commits, the Rust porting workflow and the checks for both Mac plug-in formats.

Run `cargo xtask` to list the [workspace tasks](xtask/src/main.rs). The runner uses the pinned Rust toolchain and needs no separate installation. Append `--help` to a task to see its options. Both packaging and [macOS CI](.github/workflows/rust.yml) run `cargo xtask check` to check formatting and run Clippy. Use `cargo xtask check --format` to apply formatting first.

All crates inherit Rust 2024 and the [workspace lints](Cargo.toml), adapted from [BeautifulRust](https://github.com/morganlinton/BeautifulRust). Keep conversions that deliberately round or quantize a signal explicit. For an intentional exception, use a narrowly scoped `#[expect(..., reason = "...")]` and explain the behavior being preserved.

1. Find the processor in [plugins/](plugins/). Keep the existing ID, parameter order and defaults stable for saved sessions. Put shared algorithms in [airwindows-dsp](dsp/src/lib.rs) and host-specific behavior in the adapter that owns it.
2. Keep memory allocation out of rendering. Retain each effect's state across blocks and reuse its storage on reset. Avoid changing operation order or rounding without measuring both output precisions.
3. Cover any behavior change with a regression test. For an intentional change from the pinned sources, document the failing case and compare it with the original using the [validation harness](validation/README.md).
4. Run the [local checks](#local-checks). Build an isolated pair with `cargo xtask package both <Name>` and run the [AU](au/README.md) and [VST3](vst3/README.md) test hosts with the corresponding directory and name.

## Refactoring a signal path

Use `render` to show the order of processing. Compute control mappings once per block, name the state that survives between samples, and give each stage a function that describes what it does. [Cabs](plugins/cabs/src/lib.rs) shows the midpoint, cabinet response and reconstruction. [Neverland](plugins/neverland/src/lib.rs) shows how a model can change the stage order in a shared processor.

Check the single and double paths before sharing them. Preserve the order of random draws, intermediate rounding, inactive delay histories and the starting values of parameter ramps. For a table conversion, check both channels and the final tap. CrickBass deliberately uses two different cabinets. Compare the previous and revised kernels on the same inputs across block boundaries, then run the [C++ comparisons](validation/README.md). Document any intentional differences and add a regression for the failing input.

A shared stage should own the history it updates and make its timing clear. For example, [ConsoleXChannel](plugins/console_x_channel/src/lib.rs) and [ConsoleXPre](plugins/console_x_pre/src/lib.rs) share a [strip](dsp/src/console/x.rs). Channel encodes the frame between the strip and its output filter. Buss keeps a separate signal path because its filters ramp differently.

Keep [direct-form filters](dsp/src/filters/limits.rs) distinct from [transposed sections](dsp/src/biquad.rs). Specify whether a bypassed stage keeps running, freezes or clears its history. For a [delay](dsp/src/reverb/delay.rs), test the first impulse, wrap, retuning and reset. The processor decides when to advance noise, apply dither and interpolate controls.

Allocate long histories when the effect is created and clear them in place in `reset`. Keep the cursor with the history unless several stages share a clock. [PowerSag](plugins/power_sag/src/lib.rs) advances its clock after each frame. [Logical4](plugins/logical4/src/lib.rs) advances before the frame, even when a stage is inactive. Both use the same [supply model](dsp/src/sag.rs).

When testing moving poles, alternate short blocks of unequal length as well as full parameter sweeps. Listen for ringing after the control stops and check the tail numerically on silence. See [the retuning regressions](catalog/tests/retuning.rs). Avoid changing the output gain to hide a growing feedback term.

Record a [Rust baseline](validation/README.md#comparing-rust-revisions) before changing shared code. Include every caller in the comparison, even if its own crate is unchanged. Keep a deliberate correction in a separate commit with a regression test.

## Declaring an effect

Each processor is a workspace member. Plug-ins use the shared types and algorithms in `airwindows-dsp`. The `airwindows-catalog` crate collects their descriptors for the packager, test hosts and manual. Use [PurestGain](plugins/purest_gain/) as a template.

1. In `plugins/<stem>/`, create `Cargo.toml` and `src/lib.rs`. Use snake case for the directory (`purest_gain`) and hyphens in the package name (`rs-purest-gain`). The library depends on `airwindows-dsp`. Keep the descriptor, controls and processing state in this crate.
2. In the [manifest](plugins/purest_gain/Cargo.toml), declare two `cdylib` example targets named `<stem>_au` and `<stem>_vst3`. The [AU](plugins/purest_gain/examples/au.rs) and [VST3](plugins/purest_gain/examples/vst3.rs) entry points each export the same `rs_purest_gain::DESCRIPTOR` through their adapter. Keep the full catalog and other effects out of the plug-in dependency graph.
3. Add a path dependency to [catalog/Cargo.toml](catalog/Cargo.toml). In the [catalog](catalog/src/lib.rs), put the directory name (`"purest_gain"`) in `MODULES` and its descriptor (`rs_purest_gain::DESCRIPTOR`) at the same index in `CATALOG`. Preserve existing order. The manual and packager use this pairing to locate the processor.
4. Choose a unique six-character ID, update the [catalog completeness test](catalog/tests/catalog.rs) and [document the effect](#update-the-plug-in-manual). Run `cargo check -p rs-purest-gain --lib` with the new package name to check that processor and update `Cargo.lock` before running the locked checks.

Use the original, case-sensitive name in the descriptor so source lookups and bundle IDs remain stable. Use `Descriptor::plugin_name()` for host metadata and filenames. It adds `rs` once, so `Balanced` appears as `rsBalanced` under `rsAirwindows`.

Pair `Descriptor::stereo` with `Kernel<N>` and `Descriptor::mono` with `MonoKernel<N>`. A mono kernel receives one slice in `render_mono`. The stereo host runs a separate instance per channel. [SampleUndelay](plugins/sample_undelay/src/lib.rs) keeps a stereo descriptor and wraps its one-channel kernel in `Dual`. Let Rust infer the number of controls. For example, the Balanced effect uses this declaration.

```rust
use airwindows_dsp::{Descriptor, Parameter};

pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Balanced",
    "rsbala",
    &[Parameter::new("BitShift", 0.0)
        .curve(|x| (x * 8.0).trunc())
        .unit("bits")],
);
```

The [Balanced kernel](plugins/balanced/src/lib.rs) implements `Kernel<1>` for `State`. Its `render` method takes `params: &[f32; 1]` and the current `airwindows_dsp::Precision`. The compiler checks that the parameter count matches the descriptor. For multiple controls, destructure the array in catalog order, as in [BitShiftPan](plugins/bit_shift_pan/src/lib.rs). The processor validates the host's dynamic parameter list before calling the kernel.

Append fork variants after the upstream entries and use `.variant_of("Parent")` with the upstream catalog name. Preserve the parent’s ID and behavior. Update the [sync inventory](.agents/skills/airwindows-sync/scripts/upstream_delta.py) and its tests. Compare the variant to its own renders and verify that the parent still passes the C++ comparisons.

Use `.with_latency(samples)` for fixed latency and `.with_rate_dependent_latency` for sample-rate changes. A non-automatable menu that changes the delay can use `.with_setup_latency`, as in [Madoggy](plugins/madoggy/src/lib.rs). Use the kernel’s menu selector to compute the delay. The adapters reserve the maximum dry history at setup and read the current delay from `configured_latency`. Test any new latency through both host adapters, including a bypass change partway through a block. For the standard dither paths, use `noise::Stereo::input` before processing and `output` or `output_decorrelated` afterward. Keep any processor-specific noise draws in their original order.

## Declaring controls

Keep the label, normalized default, unit and scale together in the effect. A plain `Parameter::new` displays a unitless normalized value. Both hosts read the same parameter metadata. Avoid branching on an effect name or a catalog position in shared code.

- Use `.linear(min, max)` for an increasing range. [PurestGain](plugins/purest_gain/src/lib.rs) uses `GAIN.plain(x)` in the kernel to reuse its declared dB range. Use `.decibels()` when the normalized value is an amplitude and zero means silence.
- Use `.curve(function)` for a monotone nonlinear or stepped readout. The text parser inverts the curve, choosing the center of a step when several values have the same label. [SampleUndelay](plugins/sample_undelay/src/lib.rs) shares its rounding functions between readouts and DSP. Preserve the original arithmetic order and precision when a processor uses a different intermediate representation.
- Declare a `const` menu and pass it to `.menu(...)`. Select the mode in the kernel with the same menu's `.index(control)`, as in [EveryConsole](plugins/every_console/src/lib.rs). `Menu::new` uses the original VST bins. `Menu::indexed` rounds a one-based Float32 index. `Menu::with_selector` supports other thresholds. Each entry needs a distinct, nonempty label. Custom selectors must visit every choice in order as the control increases. Use `Descriptor::menu_value` for the reverse mapping. With uneven thresholds, dividing a choice by the number of steps can select a different entry.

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
the [macOS workflow](.github/workflows/rust.yml). `cargo xtask test` runs
the Python sync tests, the C++ reference host tests, the Rust workspace
tests and the manual’s catalog exporter tests. Building the manual also
requires Node.js 26 and npm.

```sh
cargo xtask check
cargo xtask test
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --all-features --no-deps
npm --prefix site ci --ignore-scripts
npm --prefix site run build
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
and commit the lockfile with the workflows. The required `verify` job checks
all workflows. For a quick offline coverage check, run `gh actions-lock --verify-local`.

## Release checks

Build the full catalog before running the native hosts. Each host loads the
bundles from `dist/` without installing them. To check just the effects you
changed, see the [AU](au/README.md) and [VST3](vst3/README.md) examples.

```sh
cargo xtask package
STRESS_BLOCKS=512 cargo test --locked --workspace --release --tests
cargo test --locked --release -p airwindows-catalog --test automation -- --ignored
cargo run --locked --release -p airwindows-au --example au_host
cargo run --locked --release -p airwindows-vst3 --example check_vst3
```

The [runner and packager](xtask/src/lib.rs) share the package arguments.
Keep command-line dependencies in the tools or the test hosts’ dev-dependencies.
The [packager](macos/src/build.rs) builds only the requested AU and VST3
targets from the effect crates. The `plugin` profile uses full link-time
optimization and one code generation unit. Before [signing](macos/src/bundle.rs),
the packager checks the compiler’s dependency list for other processors.

For comparisons against the pinned Airwindows sources, follow the
[validation instructions](validation/README.md). The [validation record](VALIDATION.md)
documents the signals, sample rates and limits of those tests.
