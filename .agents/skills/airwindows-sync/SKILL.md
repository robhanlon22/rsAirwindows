---
name: airwindows-sync
description: Compare upstream Airwindows revisions, port new or changed C++ effects into rsAirwindows, update the plug-in manual and verify CLAP and VST3 on macOS, Windows and Linux plus AUv2 on macOS. Use for upstream syncs, single-effect backports and audits of what remains to port.
---

# Sync Airwindows into the Rust fork

Follow Morgan Linton’s [BeautifulRust `rust-port`](https://github.com/morganlinton/BeautifulRust/blob/355776404b0a115df476401f86e3cbe2bc9cd15d/skills/rust-port/SKILL.md) workflow. Capture observable behavior in tests first, implement it with owned Rust state, then compare both versions on identical inputs. Run commands from the fork root. No global skill installation is needed.

## Find the upstream changes

Compare **two upstream commits**. Use any explicit historical range the user supplied. For a normal sync, take the last fully ported SHA from the Airwindows tree link in [README.md](../../../README.md). Cross-check [the reference instructions](../../../validation/README.md) and [validation record](../../../VALIDATION.md). Resolve conflicting pins from sync history. The fork’s `main` includes the Rust rewrite and would obscure the upstream changes.

Set `base` and `candidate` to the full upstream SHAs. For the latest candidate, fetch the public source and capture the commit immediately.

```sh
git fetch --no-tags https://github.com/airwindows/airwindows.git HEAD &&
candidate=$(git rev-parse --verify 'FETCH_HEAD^{commit}')
```

Run the [read-only inventory](scripts/upstream_delta.py) with both revisions available locally. Inspect file changes too, including shared headers and documentation.

```sh
python3 .agents/skills/airwindows-sync/scripts/upstream_delta.py "$base" "$candidate"
git diff --no-renames --name-status "$base" "$candidate" -- plugins Airwindopedia.txt what.txt
```

- The helper compares directory trees, including project metadata. Classify actual DSP, control, identity and documentation changes separately. For example, `6d87013e` added eight effects despite its single-effect title. A removed build target can still have a supported processor.
- The [reference generator](../../../validation/src/reference.rs) uses `plugins/LinuxVST/src/<Name>` for both VST precision paths and falls back to `plugins/MacAU/<Name>` for AU-only kernels. Cross-check `plugins/MacSignedAU` independently. Investigate missing names, source switches, renames and removals before changing the catalog. If a VST source appears for an existing AU name, compare the two implementations and preserve saved sessions.
- For an audit, report the SHAs, affected effects, source paths, discrepancies, documentation impact and proposed tests, then stop without edits. For a port, transfer the scoped changes onto the fork branch. Keep the upstream platform projects out of the Rust tree.

## Review fork variants

The inventory flags changes to ClipOnly3 for rsClipOnly3Mod, Mackity for rsMadoggy and Slew4 for rsSlew4Mod. Review the named variant whenever its parent changes, including changes to shared DSP. Check whether each fix applies to the variant and preserve its deliberate differences. Record that decision in the PR. Check the [variant regressions](../../../validation/README.md#fork-variants) and package both processors for the native hosts.

Keep the parent link in each variant’s metadata, the catalog tests and the script’s `VARIANTS` mapping in sync. If an upstream name collides with a variant, resolve the identity conflict before adding the port. Preserve existing sessions and IDs. Run the inventory tests after editing the mapping.

```sh
python3 -B -m unittest discover -s .agents/skills/airwindows-sync/scripts
```

## Port a processor

- Read the old and new headers, constructors, parameter displays and render paths (including both VST paths in `*Proc.cpp`) alongside the [effect crate](../../../plugins/) and [prior corrections](../../../CHANGELOG.md). Map defaults, scales, menu boundaries, channel layout, startup state, latency and precision-specific behavior. Start with a failing regression or characterization test. Keep kernel tests in the effect crate, [metadata checks](../../../catalog/tests) in the catalog and [native signal regressions](../../../validation/host/tests/native) in the test host.
- Follow [Declaring an effect](../../../CONTRIBUTING.md#declaring-an-effect). Copy [PurestGain](../../../plugins/purest_gain/) into `plugins/<stem>/` as a first-class `cdylib` with optional `au`, `clap` and `vst3` features. Put `METADATA`, controls, latency and selectors in `src/metadata.rs`. Declare `airwindows_dsp::plugin!(stereo, State, metadata::METADATA);` in `src/lib.rs` with the effect’s kernel type. Choose `mono` for `MonoKernel<N>`. This supplies the descriptor, feature-gated entry points and shared processor tests. Retain focused tests alongside the kernel. Check the new package with `cargo check -p rs-purest-gain --lib`, substituting its name.
- Register `src/metadata.rs` by path in the [catalog](../../../catalog/src/lib.rs). Use the directory name as the module identifier and list it once in `catalog!(...)`. This pairs its directory and metadata. Preserve existing order. Keep processor dependencies out of the catalog. Run `cargo check -p airwindows-catalog` and include the updated lockfile. Update the upstream and mono counts in [the catalog tests](../../../catalog/tests/catalog.rs). Check `write_au` when a new AU needs a stereo reference adapter.
- Check [the MacAU reference list](../../../validation/au-only.txt) against the upstream source directories. Include every port with a MacAU source and no LinuxVST source, regardless of its channel count. Remove a name when the port switches to a VST reference. Keep the names sorted and update [the single-precision coverage test](../../../validation/src/main.rs) when the VST count changes.
- Use only the canonical case-sensitive name for [plug-in identity](../../../CONTRIBUTING.md#plug-in-identity). The host name is `rs<Name>` and the CLAP ID is `rsAirwindows.<Name>`. The catalog derives the VST3 class keys and the AU subtype from the qualified name. Only AU needs a four-character subtype. Keep its `rsAw` manufacturer. Ignore upstream VST2 IDs. Run the catalog tests for collisions, including both name spellings. Keep existing control order, setup flags, defaults, host ranges and bypass IDs stable.
- Follow [Declaring controls](../../../CONTRIBUTING.md#declaring-controls). Expand abbreviations and distinguish channels, bands and stages. Check compact VST3 titles. Derive readouts from the processor, including Float32 boundaries. Use real units where calibrated and percent for uncalibrated knob travel. Give every menu choice a distinct label. Check evenly spaced VST3 steps, AU and CLAP indices, scheduled edits and typed values with units.
- Keep mutable state per instance and allocate buffers at setup. Reuse them on reset. Preserve sample order, rounding, noise draws and independent channel history. Keep unsafe code out of DSP and packaging. Keep allocations and locks out of rendering. Confine unavoidable unsafe operations to documented host boundaries. Put shared algorithms in [airwindows-dsp](../../../dsp/src/lib.rs). Keep each plug-in independent of other effect crates and the full catalog.
- Check the [signal path](../../../CONTRIBUTING.md#refactoring-a-signal-path) before sharing a stage. Compare inactive histories, tap order, retuning, feedback and random draw schedules. Preserve the [bounded sub-bass histories](../../../validation/host/tests/native/cathedral.rs) when reviewing kCathedral, kCathedral2 or kGuitarHall.
- For structural changes, [record and compare Rust renders](../../../validation/README.md#comparing-rust-revisions) including every caller. Keep intentional upstream audio changes in a separate commit. Exercise long delays and pitch splices with `--blocks 640`.
- For delay changes, verify read and write order, the last fractional step before wrap, a shorter active length and reset without reallocating. For filters, preserve the local feedback guards and check [rapid retuning](../../../validation/host/tests/native/retuning.rs) with unequal block lengths. Include the return to quiet audio after overload when testing gain detectors.
- Exercise automation across a block boundary. Measure fixed lookahead with an impulse in both precisions at several rates. Check `configured_latency` and bypass against the measured delay at each setup setting, separating intentional modulation and dry/wet behavior from processing latency.

## Update the plug-in manual

Include documentation in the same change as each port or backport. Start with the inventory’s Manual column. Add every consumer of changed shared code, affected mono versions, fork variants and guides that mention the effect. A removed upstream target can still need a page if the Rust port remains.

- Review the candidate’s [Airwindopedia](../../../Airwindopedia.txt) and [what.txt](../../../what.txt) diffs even when no effect trees changed. Carry over applicable category, recommendation and article updates. For partial backports, take only the relevant entries so the index stays aligned with the ported catalog.
- Follow [Update a plug-in page](../../../site/README.md#update-a-plug-in-page). For each new processor, key the [summary](../../../site/src/data/descriptions.json), [listening guide](../../../site/src/data/guides.json) and [signal path](../../../site/src/data/technical.json) by its exact unprefixed catalog name. Check the category, add a [verified article](../../../site/src/data/posts.json) when available and use the [supplemental categories](../../../site/scripts/catalog.mjs) for gaps. Reuse a mono guide only when the actual controls and behavior agree.
- For existing effects, check the published advice against the updated Rust render path and host controls. Use host control names, choices and displayed units in the listening steps. Convert any normalized example values. Recheck routing, defaults, latency claims and linked examples. Combine Chris’s notes and [posts](https://www.airwindows.com/) into one short practical guide. Let the port settle conflicting claims and distinguish listening suggestions from measured results.
- Keep control tables and latency in sync through the Rust metadata and [exporter](../../../catalog/src/bin/export_catalog.rs). Update affected Rust API docs, examples and [setup instructions](../../../site/src/pages/start.astro). Leave generated files out of Git.

## Verify and record

Use a clean, separate checkout of the reviewed upstream candidate. Set `src` to its path and `name` to the canonical effect name without the host prefix. The generator compiles and executes C++ from that checkout. It takes a path and renders a whole profile. The comparator takes optional effect names. Regenerate local renders when the revision changes because the local cache is keyed only by profile. CI compares both precision profiles on Linux. Check AU locally on macOS for changes to the AU path.

```sh
test "$(git -C "$src" rev-parse HEAD)" = "$candidate" &&
test -z "$(git -C "$src" status --porcelain)" &&
cargo xtask package all "$name" &&
cargo run --locked -p airwindows-validation --bin make-reference -- "$src" &&
cargo run --locked --release -p airwindows-validation -- "$name"
```

For VST sources, also run the single-precision comparison. AU-only effects use their native float path in the default comparison. For example, compare `PurestConsole4 ConsoleRMono` together by default and only `PurestConsole4` with `--f32`.

```sh
cargo run --locked -p airwindows-validation --bin make-reference -- --f32 "$src" &&
cargo run --locked --release -p airwindows-validation -- --f32 "$name"
```

For a full sync, build the whole catalog with `cargo xtask package all` and run both comparators without effect names. Rebuild the bundles after any further edits. The native hosts read from `dist/`. The full default comparison requires each upstream port exactly once. Pass only upstream names to the C++ comparator. Test variants separately.

Use [the correction table](../../../validation/README.md#auditing-behavior-changes) to distinguish intentional differences. Compare with matching `--upstream` flags on generator and comparator when auditing a fix. If a correction marker stops matching, check whether upstream fixed the bug. Retire redundant patches with a regression test. Keep the safety guards, occurrence checks and `1e-7` error threshold intact.

```sh
cargo xtask check
cargo xtask test
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --all-features --no-deps
npm --prefix site ci --ignore-scripts
npm --prefix site run build
cargo xtask verify all "$name"
```

Use Node.js 26 and npm for the manual. The build checks catalog coverage and generates the search index. It cannot detect stale advice. [Preview the build](../../../site/README.md#preview-a-complete-build) and check that affected pages are searchable under the correct categories. Compare the rendered controls, menus, defaults and latency with the port. Record which pages changed, which still apply and what you verified in the sync PR. The existing workflow publishes verified builds from `main`.

The packager and verifier accept the same format, output directory and names. Check every affected parent and variant. Use `cargo xtask verify` without names for a full sync. For shared DSP or adapter changes, include all affected consumers. For a release, build the full catalog and run the [stress and native checks](../../../README.md#verify). Report which checks ran, any differences and what remains unverified.

Update the [provenance ledger](../../../validation/PROVENANCE.md) and [CSV](../../../validation/provenance.csv) for any fixes. Check the upstream source before assigning origin. Reuse stable IDs for shared causes and add affected effects, evidence, coverage and totals. Keep intentional differences separate and mark uncertain cases unresolved.

Record the source-to-Rust mapping, regression cases, preserved quirks and deliberate fixes in the PR and existing validation notes. Update the changelog for session or sound changes. Advance the README, validation and [Linux comparison](../../../.github/workflows/rust.yml) `UPSTREAM` pins and current counts only after accounting for the whole upstream range. For partial backports record the selected commits and outstanding effects while keeping the full-sync baseline. Preserve historical results.
