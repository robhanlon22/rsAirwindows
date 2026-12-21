# Build the rsAirwindows manual

The [plug-in directory](https://robhanlon22.github.io/rsAirwindows/) and guides are static Astro pages. Pagefind indexes the effect pages for **Search notes**. The developer guide links to the workspace’s Rust API reference.

## Preview a complete build

Use the [project toolchain](../README.md#try-one-effect), Node.js 26 and npm. From the repository root, run the following commands.

```sh
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --all-features --no-deps
cd site
npm ci --ignore-scripts
npm run build
npm run preview
```

Open `/rsAirwindows/` on the local server. Search for `Madoggy`, save it and open **Saved**. The command should build just that plug-in in all native formats with `cargo xtask package all rsMadoggy`. Try a word from the guide, such as `schematic`, with **Search notes** enabled. Follow the Rust API link from **Developers**.

For layout work, run `npm run dev` in this directory. Restart it after changing the catalog or editorial data. Use the full build for the search index, license files and Rust API. If rustdoc files are missing, check that Cargo writes to the workspace’s default `target/` directory.

## Update a plug-in page

For an optional Airwindows AU starting sound, save the preset from a fresh rsAirwindows AU as `public/presets/rsName.aupreset`. Reload it in a second instance and check the displayed controls. Record the changes from the rsAirwindows defaults in [au-starts.json](src/data/au-starts.json) so CLAP and VST3 users can dial them in too. See the [original settings and mappings](../VALIDATION.md#original-au-settings).

1. Check the effect’s `src/lib.rs` under [plugins/](../plugins/) and the [shared DSP helpers](../dsp/src/). Use the [Airwindopedia](../Airwindopedia.txt) and [Chris Johnson’s articles](https://www.airwindows.com/) for context. Resolve conflicting descriptions against the port. Distinguish measurable behavior from listening suggestions.
2. Key the page text by its exact catalog name without the `rs` prefix. Each page should stand on its own.
   - In [descriptions.json](src/data/descriptions.json), describe the sound or purpose in one or two sentences.
   - In [guides.json](src/data/guides.json), suggest a source, a control move and something specific to listen for. Use the full control names, menu labels and displayed values from the plug-in. For example, write `50%` for the midpoint of a linear percentage control. For calibrated controls, use the value and unit shown in the host. Explain routing and unusual defaults. Give a metering procedure for offline tests. Only share a stereo guide with a mono version when the controls and advice still apply.
   - In [technical.json](src/data/technical.json), explain how the signal path produces that result. Check the control mapping, dry path and channel routing. Give every processor its own entry, including mono versions.
3. Add a verified title and canonical article URL to [posts.json](src/data/posts.json) when one exists. Several related processors can share a post. Leave the link out if you cannot confirm a match.
4. Check the category in the Airwindopedia index. For missing entries use the supplemental assignments in [catalog.mjs](scripts/catalog.mjs). Mono versions and fork variants can inherit the base effect’s category. The Recommended filter reads [what.txt](../what.txt).
5. Check [fix provenance](../validation/provenance.csv), the [correction table](../validation/README.md#auditing-behavior-changes) and [changelog](../CHANGELOG.md) for differences from Airwindows. Add a short listening or compatibility note to [differences.json](src/data/differences.json). List the exact affected names in `effects`, including mono variants when verified. Use `records` for the associated U or I IDs, or an empty list for a change documented only in the changelog. The ledger gives examples for some families. Check the actual code before extending a note to siblings. Exclude mistakes confined to earlier Rust builds.
6. Run `npm run catalog` here to check coverage. Inspect the page in a full preview, including its control order, defaults, latency, upstream differences and related effects. Follow **Rust source** to confirm the link opens the right effect crate.

The [Rust exporter](../catalog/src/bin/export_catalog.rs) reads the same metadata modules as the host adapters. Correct inaccurate control metadata in the effect crate and test the display round trip. The [changelog](../CHANGELOG.md) supplies the release notes directly.

## Publish

[CI](../.github/workflows/rust.yml) builds the manual in the Linux `docs` job. The required `verify` check waits for that job and every platform build. A successful push to `main` also publishes the verified `site/dist/` artifact through GitHub Pages. Only the deploy job has Pages write permission. Keep the Pages source set to **GitHub Actions**.

The npm override selects the patched CSS selector parser used by the SVG optimizer. Recheck [the advisory](https://github.com/advisories/GHSA-4x64-245j-54h4) and `npm audit` when upstream dependencies allow removing it.
