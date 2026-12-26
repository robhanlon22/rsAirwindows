# Build the rsAirwindows manual

The [plug-in directory](https://robhanlon22.github.io/rsAirwindows/), [Consolidated](https://robhanlon22.github.io/rsAirwindows/consolidated/) and [Meter](https://robhanlon22.github.io/rsAirwindows/meter/) are one static Astro site. The build reads only this repository and its pinned dependencies. Each project maintains its own changelog and Rust API.

## Where to edit

- [Directory](src/components/Directory.astro) and the [effect template](src/pages/plugins/%5Bslug%5D.astro) serve both plug-in products. Each effect has one URL under `plugins/`. The query `?product=consolidated` selects the browser, launch command and navigation for Consolidated. Both product identities and the different AU downloads are on the same page.
- Edit product guides in [pages](src/pages/), including [Meter](src/pages/meter/) and [Consolidated](src/pages/consolidated/). The [Rack setup component](src/components/RackGuide.astro) is shared. Keep [Consolidated patch notes](src/content/rack.md) and [Meter routing](src/pages/meter/rack.astro) with their product. Keep the product routes, source links and guide search labels in [products.ts](src/lib/products.ts) in sync. Pagefind indexes the guides and all effect pages, including the original articles.
- [airwindows-manual](../manual/README.md) builds the offline catalog and exports the same names, notes, articles and collections to Astro. See the [native entry](https://robhanlon22.github.io/rsAirwindows/api/airwindows_manual/struct.Entry.html) for its fields.
- The [13 console previews and Galactic](public/consolidated/screens/) came from [Consolidated](https://github.com/robhanlon22/rsAirwindowsConsolidated/tree/902ce584f16d5ec4f480f1a084f5b8585637bafb/site/public/screens). The [Meter display](public/meter/rsMeter.png) came from [rsMeter](https://github.com/robhanlon22/rsMeter/blob/47fbe0bf5b719e3439a896890b832582e8fb56a9/docs/rsMeter.png). Refresh these from real editors when the controls or display change. Keep the [Consolidated](../manual/LICENSE) and [Meter](public/meter/LICENSE.txt) notices with the site.

## Preview a complete build

Use the [project toolchain](../README.md#try-one-effect), Node.js 26 and npm. From the repository root, run the following commands.

```sh
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --all-features --no-deps
cd site
npm ci --ignore-scripts
npm run build
npm run preview
```

Open `/rsAirwindows/` on the local server. Search for `Madoggy`, save it and open **Saved**. The command should build just that plug-in in each per-effect format with `cargo xtask package all rsMadoggy`. Try a word from the guide, such as `schematic`, with **Search notes** enabled. Follow the Rust API link from **Developers**.

Switch to Consolidated. **Saved** should now offer `favorite=Madoggy` to paste into `browser.txt`. Search notes for `ribbon` and open the Meter guide. Check the product switcher and a console preview at desktop and phone widths. [The build checks](scripts/finish.mjs) verify local links and anchors, effect identities, source links, editor images, original articles and all four sets of presets.

For header changes, reload each product at 320, 360, 768 and 1440 pixels with JavaScript disabled. Tab to **Developers** and follow it, then try a tap. The links should fit without horizontal scrolling and the menu and theme buttons should be absent. Repeat with scripts blocked. With scripts enabled on a phone, Enter or Space opens the menu, Tab reaches its first link and Escape returns focus to the button. Widen the page to check that the desktop links stay visible.

For layout work, run `npm run dev` in this directory. Restart it after changing the catalog or editorial data. Use the full build for the search index, license files and Rust API. If rustdoc files are missing, check that Cargo writes to the workspace’s default `target/` directory.

## Update a plug-in page

For an optional Airwindows AU starting sound, save the preset from a fresh rsAirwindows AUv2 as `public/presets/rsName.aupreset`. The [AUv3 download](src/pages/presets/auv3/) reuses this exact state payload and gets its own subtype from the catalog. Reload it in a second instance and check the displayed controls. Record the changes from the rsAirwindows defaults in [au-starts.json](src/data/au-starts.json) so CLAP and VST3 users can dial them in too. See the [original settings and mappings](../VALIDATION.md#original-au-settings).

For the same sound in Consolidated, regenerate the AUv2 and AUv3 sessions in that project with [au_starts](https://github.com/robhanlon22/rsAirwindowsConsolidated/blob/main/engine/examples/au_starts.rs). Place the outputs under [consolidated/presets](public/consolidated/presets/) and its `auv3/` folder. Their component subtypes and state differ from the individual plug-in. The `consolidated-presets` feature exposes these exact downloads to Consolidated’s independent tests.

1. Check the effect’s `src/lib.rs` under [plugins/](../plugins/) and the [shared DSP helpers](../dsp/src/). Use the [Airwindopedia](../Airwindopedia.txt) and [Chris Johnson’s articles](https://www.airwindows.com/) for context. Resolve conflicting descriptions against the port. Distinguish measurable behavior from listening suggestions.
2. Key the page text by its exact catalog name without the `rs` prefix. Each page should stand on its own.
   - In [descriptions.json](src/data/descriptions.json), describe the sound or purpose in one or two sentences.
   - In [guides.json](src/data/guides.json), suggest a source, a control move and something specific to listen for. Use the full control names, menu labels and displayed values from the plug-in. For example, write `50%` for the midpoint of a linear percentage control. For calibrated controls, use the value and unit shown in the host. Explain routing and unusual defaults. Give a metering procedure for offline tests. Only share a stereo guide with a mono version when the controls and advice still apply.
   - In [technical.json](src/data/technical.json), explain how the signal path produces that result. Check the control mapping, dry path and channel routing. Give every processor its own entry, including mono versions.
3. Add a verified title and canonical article URL to [posts.json](src/data/posts.json) when one exists. Several related processors can share a post. Leave the link out if you cannot confirm a match.
4. Check the category and collections in the [Consolidated registry](../manual/registry.tsv). For unclassified entries use the supplemental assignments in [build.rs](../manual/build.rs). Mono versions and fork variants can inherit the base effect’s category. Verify any changes in both the offline browser and web directory.
5. Check [fix provenance](../validation/provenance.csv), the [correction table](../validation/README.md#auditing-behavior-changes) and [changelog](../CHANGELOG.md) for differences from Airwindows. Add a short listening or compatibility note to [differences.json](src/data/differences.json). List the exact affected names in `effects`, including mono variants when verified. Use `records` for the associated U or I IDs, or an empty list for a change documented only in the changelog. The ledger gives examples for some families. Check the actual code before extending a note to siblings. Exclude mistakes confined to earlier Rust builds.
6. Run `npm run catalog` here to check coverage. Inspect the page in a full preview, including its control order, defaults, latency, upstream differences and related effects. Follow **Rust source** to confirm the link opens the right effect crate.

The [Rust exporter](../manual/src/bin/export_catalog.rs) reads the same metadata modules as the host adapters. Correct inaccurate control metadata in the effect crate and test the display round trip. The [changelog](../CHANGELOG.md) supplies the release notes directly.

## Publish

[CI](../.github/workflows/rust.yml) builds the manual in the Linux `docs` job. The required `verify-linux` check includes that build. On a push to `main`, publication waits for Linux and CodeQL. Windows and macOS are optional. Only the deploy job has Pages write permission. It publishes the verified `site/dist/` artifact. Keep the Pages source set to **GitHub Actions**.

The npm override selects the patched CSS selector parser used by the SVG optimizer. Recheck [the advisory](https://github.com/advisories/GHSA-4x64-245j-54h4) and `npm audit` when upstream dependencies allow removing it.
