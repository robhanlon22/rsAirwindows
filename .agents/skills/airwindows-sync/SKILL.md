---
name: airwindows-sync
description: Sync Airwindows into rsAirwindows with upstream history, a combined catalog, manual and release notes, CI validation and a clean local plug-in install. Also use for scoped backports and read-only upstream audits.
---

# Sync Airwindows into the Rust fork

Follow Morgan Linton’s [BeautifulRust `rust-port`](https://github.com/morganlinton/BeautifulRust/blob/355776404b0a115df476401f86e3cbe2bc9cd15d/skills/rust-port/SKILL.md) workflow. Capture observable behavior in tests first, implement it with owned Rust state, then compare both versions on identical inputs. Run commands from the fork root. Write regression coverage here and let CI execute it.

For a **full sync**, merge Chris’s commits first, then sync in one follow-up commit. Open one draft PR, build and install locally while CI runs, then merge with history intact. Skip release work if already current. For **audits**, stop at inventory. For **partial backports**, port only the selected changes, keep the full-sync pins and skip the full upstream merge and install unless explicitly requested.

## Find the upstream changes

Compare **two upstream commits**. Use any explicit historical range the user supplied. For a normal sync, take the last fully ported SHA from the Airwindows tree link in [README.md](../../../README.md). Cross-check [the reference instructions](../../../validation/README.md) and [validation record](../../../VALIDATION.md). Resolve conflicting pins from sync history. The fork’s `main` includes the Rust rewrite and would obscure the upstream changes.

Set `base` and `candidate` to the full upstream SHAs. For the latest candidate, fetch the public source and capture the commit immediately.

```sh
git fetch --no-tags https://github.com/airwindows/airwindows.git HEAD &&
candidate=$(git rev-parse --verify 'FETCH_HEAD^{commit}')
```

Run the [read-only inventory](scripts/upstream_delta.py) with both revisions available locally. Inspect file changes too, including shared headers and documentation.

```sh
python3 -B .agents/skills/airwindows-sync/scripts/upstream_delta.py "$base" "$candidate"
git diff --no-renames --name-status "$base" "$candidate" -- plugins Airwindopedia.txt what.txt
```

- The helper compares directory trees, including project metadata. Classify actual DSP, control, identity and documentation changes separately. For example, `6d87013e` added eight effects despite its single-effect title. A removed build target can still have a supported processor.
- The [reference generator](../../../validation/src/reference.rs) uses `plugins/LinuxVST/src/<Name>` for both VST precision paths and falls back to `plugins/MacAU/<Name>` for AU-only kernels. Cross-check `plugins/MacSignedAU` independently. Investigate missing names, source switches, renames and removals before changing the catalog. If a VST source appears for an existing AU name, compare the two implementations and preserve saved sessions.
- For an audit, report the SHAs, affected effects, source paths, discrepancies, documentation impact and proposed tests, then stop without edits.

## Merge upstream first

1. Save the full candidate SHA before another fetch overwrites `FETCH_HEAD`. Fetch `origin/main` and start a clean, dedicated `codex/` branch there. Recheck the baseline against that tip. Confirm the candidate descends from the baseline. Investigate divergent history or a pin missing from fork ancestry before proceeding.
2. If the candidate is already an ancestor of the branch, check for outstanding port work and skip the duplicate merge. Otherwise run `git merge --no-ff --no-commit "$candidate"`. Resolve conflicts before committing. Keep Chris’s original commits and SHAs, including for documentation-only deltas.
3. Inspect **all** incoming paths, including automatic additions. On this clean branch only, restore the fork’s Rust plug-in tree with `git restore --source=HEAD --staged --worktree -- plugins`. Keep upstream platform projects out of the fork. Preserve fork tooling and metadata. Take the candidate’s Airwindopedia.txt and what.txt verbatim, preserving line endings. Review the staged diff and unresolved paths. Read upstream sources directly with `git show "$candidate:path/to/file"`.
4. Commit the merge before changing Rust, the manual or pins, even if the resolved tree matches the fork. Confirm `git rev-parse HEAD^2` equals the captured candidate and the first parent is the starting fork tip. Never squash, rebase or cherry-pick a full sync.

## Sync the catalog

For a confirmed upstream deletion, retire the port in the follow-up commit. First rule out renames, replacement sources and platform-only deletions. Remove its crate, registration, active correction and design-rate entries, validation lists, obsolete tests, manual data and supplemental categories. Preserve historical evidence and flag affected rsAirwindowsPlus variants. Record the retired bundle identities from the previous catalog for installation.

## Review fork variants

The inventory flags [rsAirwindowsPlus](https://github.com/robhanlon22/rsAirwindowsPlus) follow-up on changes to ClipOnly3 for rsClipOnly3Mod, Mackity for rsMadoggy and Slew4 for rsSlew4Mod. Review the named variant whenever its parent changes, including changes to shared DSP. Check whether each fix applies to the variant and preserve its deliberate differences. Record that decision in the PR. Run [parent checks](../../../validation/README.md#fork-variants) here. Package and verify a variant in Plus when updating that project.

Keep the Plus parent link in each variant’s metadata and the script’s `VARIANTS` mapping in sync. If an upstream name collides with a variant, resolve the identity conflict before adding the port. Preserve existing sessions and IDs. Update inventory tests when editing the mapping.

## Port a processor

- Read the old and new headers, constructors, parameter displays and render paths (including both VST paths in `*Proc.cpp`) alongside the [effect crate](../../../plugins/) and [prior corrections](../../../CHANGELOG.md). Map defaults, scales, menu boundaries, channel layout, startup state, latency and precision-specific behavior. Write a regression or characterization test for CI first. Keep kernel tests in the effect crate, [metadata checks](../../../catalog/tests) in the catalog and [native signal regressions](../../../validation/host/tests/native) in the test host.
- Follow [Declaring an effect](../../../CONTRIBUTING.md#declaring-an-effect). Copy [PurestGain](../../../plugins/purest_gain/) into `plugins/<stem>/` as a first-class `cdylib` with optional `au`, `clap` and `vst3` features. Put `METADATA`, controls, latency and selectors in `src/metadata.rs`. Declare `airwindows_dsp::plugin!(stereo, State, metadata::METADATA);` in `src/lib.rs` with the effect’s kernel type. Choose `mono` for `MonoKernel<N>`. This supplies the descriptor, feature-gated entry points and shared processor tests. Retain focused tests alongside the kernel.
- Register `src/metadata.rs` by path in the [catalog](../../../catalog/src/lib.rs). Use the directory name as the module identifier and list it once in `catalog!(...)`. This pairs its directory and metadata. Preserve existing order. Keep processor dependencies out of the catalog. Include the updated lockfile. Update the upstream and mono counts in [the catalog tests](../../../catalog/tests/catalog.rs). Check `write_au` when a new AU needs a stereo reference adapter.
- Check [the MacAU reference list](../../../validation/au-only.txt) against the upstream source directories. Include every port with a MacAU source and no LinuxVST source, regardless of its channel count. Remove a name when the port switches to a VST reference. Keep the names sorted and update [the single-precision coverage test](../../../validation/src/main.rs) when the VST count changes.
- Use only the canonical case-sensitive name for [plug-in identity](../../../CONTRIBUTING.md#plug-in-identity). The host name is `rs<Name>` and the CLAP ID is `rsAirwindows.<Name>`. The catalog derives the VST3 class keys and the AU subtype from the qualified name. Only AU needs a four-character subtype. Keep its `rsAw` manufacturer. Ignore upstream VST2 IDs. Cover collisions in catalog tests, including both name spellings. Keep existing control order, setup flags, defaults, host ranges and bypass IDs stable.
- Follow [Declaring controls](../../../CONTRIBUTING.md#declaring-controls). Expand abbreviations and distinguish channels, bands and stages. Check compact VST3 titles. Derive readouts from the processor, including Float32 boundaries. Use real units where calibrated and percent for uncalibrated knob travel. Give every menu choice a distinct label. Check evenly spaced VST3 steps, AU and CLAP indices, scheduled edits and typed values with units.
- Keep mutable state per instance and allocate buffers at setup. Reuse them on reset. Preserve sample order, rounding, noise draws and independent channel history. Keep unsafe code out of DSP and packaging. Keep allocations and locks out of rendering. Confine unavoidable unsafe operations to documented host boundaries. Put shared algorithms in [airwindows-dsp](../../../dsp/src/lib.rs). Keep each plug-in independent of other effect crates and the full catalog.
- Check the [signal path](../../../CONTRIBUTING.md#refactoring-a-signal-path) before sharing a stage. Compare inactive histories, tap order, retuning, feedback and random draw schedules. Preserve the [bounded sub-bass histories](../../../validation/host/tests/native/cathedral.rs) when reviewing kCathedral, kCathedral2 or kGuitarHall.
- Design CI coverage for structural changes around [comparable Rust renders](../../../validation/README.md#comparing-rust-revisions) including every caller. Distinguish intentional upstream audio changes from refactoring. Cover long delays and pitch splices with `--blocks 640` where appropriate.

- For delay changes, verify read and write order, the last fractional step before wrap, a shorter active length and reset without reallocating. For filters, preserve the local feedback guards and check [rapid retuning](../../../validation/host/tests/native/retuning.rs) with unequal block lengths. Include the return to quiet audio after overload when testing gain detectors.
- In CI regression cases, exercise automation across a block boundary. Measure fixed lookahead with an impulse in both precisions at several rates. Check `configured_latency` and bypass against the measured delay at each setup setting, separating intentional modulation and dry/wet behavior from processing latency.

## Update the plug-in manual

Include documentation in the same change as each port or backport. Start with the inventory’s Manual column. Add every consumer of changed shared code, affected mono versions and operating notes that mention the effect. Report Plus documentation follow-up separately. A removed upstream target can still need a page if the Rust port remains.

- Review the candidate’s [Airwindopedia](../../../Airwindopedia.txt) and [what.txt](../../../what.txt) diffs even when no effect trees changed. Carry over applicable category, recommendation and article updates. For partial backports, take only the relevant entries so the index stays aligned with the ported catalog.
- Follow [Update a plug-in page](../../../docs/manual/README.md#update-a-plug-in-page). For each new processor, key the source-verified [summary](../../../manual/data/descriptions.json) and [signal path](../../../manual/data/technical.json) by its exact unprefixed catalog name. Add an [operating note](../../../manual/data/guides.json) only for useful routing, boundary behavior, safety, or a meaningful test setting not already documented. Check the category, add a [verified article](../../../docs/manual/posts.json) when available and use the [supplemental categories](../../../manual/build.rs) for gaps. Review mono variants separately against their actual controls and DSP.
- For new and existing effects, inspect the Rust processor, its shared DSP helpers and host metadata. Explain the actual signal path and user-facing control behavior in plain technical language. Include useful calibrated values, dry routing, channel behavior, timing, and limitations where relevant; leave formulas, coefficient values and pseudocode to linked source. Use exact displayed control names and units; do not report uncalibrated coefficients as hertz. Preserve safety warnings and original Airwindopedia text verbatim. Chris’s notes and [posts](https://www.airwindows.com/) are context, not a substitute for examining the port. Avoid generic listening scenarios, redundant advice and unverified behavior claims.
- Keep control tables and latency in sync through the Rust metadata and [exporter](../../../manual/src/bin/export_catalog.rs). Update affected Rust API docs, examples and [setup instructions](../../../docs/manual/start.md). Leave generated files out of Git.

## Commit the sync

Review manual coverage, categories, controls, signal paths and operating notes against the port. Record changed pages and remaining gaps in the PR. CI cannot detect stale prose.

Use [the correction table](../../../validation/README.md#auditing-behavior-changes) to distinguish intentional differences. Compare with matching `--upstream` flags on generator and comparator when auditing a fix. If a correction marker stops matching, check whether upstream fixed the bug. Retire redundant patches with a regression test. Keep the safety guards, occurrence checks and `1e-7` error threshold intact.

CI compares corrected C++ for both VST precisions and the default AU-only path. Keep variants separate. Record any extra comparison needed outside CI as unverified.

Update the [provenance ledger](../../../validation/PROVENANCE.md) and [CSV](../../../validation/provenance.csv) for any fixes. Check the upstream source before assigning origin. Reuse stable IDs for shared causes and add affected effects, evidence, coverage and totals. Keep intentional differences separate and mark uncertain cases unresolved.

Record the source-to-Rust mapping, regression cases, preserved quirks and deliberate fixes in the PR and existing validation notes. Update the changelog for session or sound changes. Advance the README, validation and [Linux comparison](../../../.github/workflows/rust.yml) `UPSTREAM` pins and current counts only after accounting for the whole upstream range. For partial backports record the selected commits and outstanding effects while keeping the full-sync baseline. Preserve historical results.

For a full sync, include the port, catalog, manual, pins, regression coverage and changelog in **one commit after the merge**. Describe compatibility changes in the PR and its merge message. [Release numbering](../../../CONTRIBUTING.md#releases) is automatic on main. Leave the development version, installation heading, build number and tags to the release workflow.

## Let CI run the tests

Push the branch and keep one draft PR current. Include the upstream range, removals, versions and verification status. Leave lint, tests, C++ renders, documentation builds, host validation and stress runs to CI unless the user explicitly requests local checks. Review the jobs actually run, including any sampled packaging coverage. Investigate failures from CI logs and push fixes to the same PR.

## Build and install while CI runs

On macOS, start packaging as soon as the sync commit is ready. Do not wait for CI to install.

1. Capture the committed SHA and create one private temporary directory with cleanup on exit, failure and interruption. Extract `git archive "$head"` into an empty source directory there with pipeline failure handling. Set `CARGO_TARGET_DIR` inside the temporary root and run `cargo xtask package all` once from the extracted root. The packager also writes `target/standalone` relative to its source. Keep all build output, staging and logs disposable. Rebuild if subsequent edits change the package inputs.
2. Before replacing anything, check the complete output against the current catalog, bundle identities and version. Follow [INSTALL.txt](../../../INSTALL.txt) under `~/Library/Audio/Plug-Ins/`. Install `dist/au` into `Components`, `dist/vst3` into `VST3` and `dist/clap` into `CLAP`.
3. Replace only matching managed bundles. Stage complete bundles on the destination filesystem, atomically swap existing bundles where supported and immediately delete displaced copies. Delete confirmed retired bundles by exact prior identity. Never glob-delete by prefix, follow unexpected symlinks, overwrite loaded binaries in place or quit a host. Report collisions and locked paths. Leave no backups, rollback directories or Trash copies.
4. Confirm installed counts, versions and removal of retired bundles from filesystem metadata. Clean up only this run’s temporary files and staging paths after workers exit, including on errors. Preserve pre-existing files, caches and unrelated changes. Report the installed version and any need to restart or rescan the host.

## Finish with history intact

Check CI and reviews on the current PR head. Once ready and green, use a regular GitHub **merge commit** pinned to that head. Fetch the merged main branch and verify `git merge-base --is-ancestor "$candidate" origin/main` for a full sync. Report the PR, upstream SHA, CI outcome and local install status separately.
