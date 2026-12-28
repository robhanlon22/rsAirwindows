# Edit the plug-in manual

The [effect directory](https://robhanlon22.github.io/rsAirwindows/)
serves both individual plug-ins and Consolidated. A musician looking
up an effect needs to know what it does, how to try it, and what to
listen for. Write that explanation once here. The
[offline browser](../../manual/README.md) uses the same text.

| To change | Edit |
| --- | --- |
| Installation and the first listening test | [Get started](start.md) |
| How to trace or test a processor | [Developers](developers.md) |
| The first VCV Rack patch | [Rack](rack.md) |
| Names, controls, displayed values, and timing | [Processor metadata](../../plugins/) through the [catalog exporter](../../manual/src/bin/export_catalog.rs) |
| Navigation, layout, search, and common setup steps | [rsAirwindowsDocs](https://github.com/robhanlon22/rsAirwindowsDocs) |

Keep the heading IDs, shell code fences, and standalone HTML comments.
The site turns commands into copyable examples and fills in shared
sections such as host folders and listening tests.

## Update a plug-in page

Check the effect’s `src/lib.rs` under [plugins](../../plugins/) and the
[shared DSP helpers](../../dsp/src/). Use the
[Airwindopedia](../../Airwindopedia.txt) and
[Chris Johnson’s articles](https://www.airwindows.com/) for context.
Resolve conflicting descriptions against the port. Separate measured
behavior from listening suggestions.

1. Use the exact catalog name without the `rs` prefix. Write a sentence
   about the sound or purpose in
   [descriptions.json](../../manual/data/descriptions.json). Readers see
   this line in the directory and above the controls in Consolidated.
   Explain what the effect does before asking them to try anything.
2. Give the reader a source, a control move, and a specific sound to
   listen for in [guides.json](../../manual/data/guides.json). Use the control
   names, menu choices, and units the host displays. The midpoint of a
   linear percentage control reads `50%`. The midpoint of PurestGain’s
   **Gain** reads `0 dB`. Explain routing and unusual defaults. For
   offline measurements, put any warning before the first step and say
   where to put the meter. Share a stereo guide with a mono version
   only when both controls and advice apply.
3. Explain the signal path, control mapping, dry path, and channel
   routing in [technical.json](../../manual/data/technical.json). Give every
   processor its own entry, including mono versions.
4. Add a verified title and canonical article URL to
   [posts.json](posts.json) when a match exists. Related
   processors can share a post. Omit unconfirmed links.
5. Check the category and collections in the [registry](../../manual/registry.tsv).
   For unclassified effects use the [supplemental assignments](../../manual/build.rs).
   Mono versions and fork variants can inherit a base category.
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

1. Open `/rsAirwindows/plugins/purestgain/`. Choose **Read full entry**
   and compare Chris Johnson’s text with
   [Airwindopedia](../../Airwindopedia.txt). Check that **Gain** and
   **Slow Fade** appear in one shared control table.
2. Check the CLAP IDs and commands on that page. **Build this plug-in**
   targets `rsPurestGain`. **Open in Consolidated** passes `--effect PurestGain`.
3. Open `/rsAirwindows/plugins/biquad/`. Check that each product links
   to its own AUv2 and AUv3 presets.

The [manual workflow](https://github.com/robhanlon22/rsAirwindowsDocs#publish)
picks up new source releases automatically. Check the
[live source builds](https://robhanlon22.github.io/rsAirwindows/sources.json)
after deployment. Consolidated’s offline text changes when it updates
its own rsAirwindows dependency.
