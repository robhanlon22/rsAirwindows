# Edit the plug-in manual

The [effect directory](https://robhanlon22.github.io/rsAirwindows/)
and Consolidated’s [offline browser](../../manual/README.md) share
one description and signal path per effect, with operating notes when warranted.

| To change | Edit |
| --- | --- |
| Installation and first use | [Get started](start.md) |
| How to trace or test a processor | [Developers](developers.md) |
| The first VCV Rack patch | [Rack](rack.md) |
| Effect descriptions, operating notes, and signal paths | [Editorial files](../../manual/data/) |
| Names, controls, displayed values, and timing | [Processor metadata](../../plugins/) through the [catalog exporter](../../manual/src/bin/export_catalog.rs) |
| Navigation, layout, search, and common setup steps | [rsAirwindowsDocs](https://github.com/robhanlon22/rsAirwindowsDocs) |

Keep heading IDs, `sh` code fences, and standalone HTML comments.
The site turns commands into copyable examples and uses the comments
to insert shared sections such as the plug-in folders.

## Editorial conventions

Write for a musician or mixing engineer who knows audio software. Explain what the effect does, how the controls change its response, the signal path, and any important routing, boundary behavior or safety issue. Use calibrated frequencies, gain ranges or time values where they help someone operate the effect. Leave equations, coefficient values, pseudocode and derivations to the linked Rust source. Use a short paragraph in plain technical language; do not invent listening exercises, recordings, scenarios or subjective claims. Preserve the original Airwindopedia verbatim and fully visible. Keep historical migration details in PORTING or the changelog. Preserve upstream attribution and distinguish measured behavior from interpretation.

## Update a plug-in page

Check the effect’s `src/lib.rs` under [plugins](../../plugins/) and the
[shared DSP helpers](../../dsp/src/). Use the
[Airwindopedia](../../Airwindopedia.txt) and
[Chris Johnson’s articles](https://www.airwindows.com/) for context.
Resolve conflicting descriptions against the port. State the relevant
behavior without prescribing imaginary listening tests.

1. Use the exact catalog name without the `rs` prefix. In
   [descriptions.json](../../manual/data/descriptions.json), describe the
   sound or purpose in one sentence. It needs to stand alone in the
   directory and above the controls in Consolidated.
2. Add an entry to [guides.json](../../manual/data/guides.json) only for a
   useful operating note not already in the signal path or controls table:
   a non-obvious routing requirement, boundary behavior, meaningful test
   setting, or safety issue. Omit the entry otherwise. A mono variant gets
   its own note when needed. Use the exact displayed units and control names.
   Offline-only effects must retain an explicit warning and measurement
   procedure.
3. Explain the signal path and what the controls change in
   [technical.json](../../manual/data/technical.json). Include dry routing,
   channel behavior and meaningful timing when they matter. Leave exact DSP
   formulas and implementation details in source. Give each processor its own
   entry, including mono versions.
4. Open the original Airwindows article and verify that it covers the
   effect. Add its title and canonical URL to [posts.json](posts.json).
   Related processors can share a post. Omit unconfirmed links.
5. Check the category and collections in the [registry](../../manual/registry.tsv).
   For unclassified effects use the [supplemental assignments](../../manual/build.rs).
   Mono versions can inherit a base category.
   Check the result in the offline browser and the directory.
6. Compare the [provenance records](../../validation/provenance.csv),
   [correction table](../../validation/README.md#auditing-behavior-changes),
   and [changelog](../../CHANGELOG.md). In
   [differences.json](differences.json), explain what the
   listener can hear or needs to adjust. List the verified names in
   `effects` and the U or I IDs in `records`. Use an empty list for
   changes documented only in the changelog. Verify each family member
   separately. Exclude mistakes confined to earlier Rust builds.
7. Run `cargo test --locked -p airwindows-manual` from the workspace root.
   In the preview, check control order, defaults, latency, upstream
   differences, and related effects. Follow **Rust source**. Fix incorrect
   control metadata in the effect crate and test the display round trip.

## Update a preset

Eight effects have optional [Airwindows AU starting settings](../../VALIDATION.md#original-au-settings).
Save the sound from a fresh AUv2 instance under [presets](presets/) as
`rsName.aupreset`. Record changes from the defaults in
[au-starts.json](au-starts.json) for readers using other formats.

From the workspace root, generate both sets of files. The
[exporter](../../manual/src/bin/au_starts.rs) checks each AUv2 subtype and
replaces just that field in the AUv3 copy. Both formats use the same
state payload.

```sh
cargo run --locked -p airwindows-manual --bin au_starts -- target/presets
```

Load the AUv2 file in a second instance and check the displayed values.
On macOS, run the [AUv3 factory test](../../VALIDATION.md#auv3-on-macos)
with the staged files.

```sh
cargo run --locked -p airwindows-auv3 --example auv3_host -- --presets target/presets
```

Consolidated stores the selected effect as part of its own session.
Update its [matching presets](https://github.com/robhanlon22/rsAirwindowsConsolidated/blob/main/site/README.md#audio-unit-presets)
in that project.

## Preview

Use the [local preview instructions](https://github.com/robhanlon22/rsAirwindowsDocs#preview)
with `SUITE_SOURCE` set to the absolute path of this workspace. Check
these pages at the local address Astro prints.

1. Open `/rsAirwindows/plugins/galactic/`. Compare the full Airwindopedia
   entry with
   [Airwindopedia](../../Airwindopedia.txt). The shared control table
   should list **Bigness** fourth, with a default of `100%`.
2. Check the CLAP IDs, `rsAirwindows.Galactic` and `rsAirwindows.Consolidated`.
   **Build this plug-in** targets `rsGalactic`. **Open in Consolidated**
   starts the app with `--effect Galactic`.
3. Open `/rsAirwindows/plugins/biquad/`. Check that each product links
   to its own AUv2 and AUv3 presets.

The [manual workflow](https://github.com/robhanlon22/rsAirwindowsDocs#publish)
picks up new source releases automatically. Check the
[live source builds](https://robhanlon22.github.io/rsAirwindows/sources.json)
after deployment. Consolidated’s offline text changes when it updates
its own rsAirwindows dependency.
