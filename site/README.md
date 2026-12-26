# Build the rsAirwindows manual

The [individual plug-ins](https://robhanlon22.github.io/rsAirwindows/),
[Consolidated](https://robhanlon22.github.io/rsAirwindows/consolidated/),
and [Meter](https://robhanlon22.github.io/rsAirwindows/meter/) share one
static Astro site. This repository contains everything needed to build
it. Each product maintains its own changelog and Rust API.

## Where to edit

| Change | Source |
| --- | --- |
| Build, installation, and first use | [Shared steps](src/components/Downloads.astro), [plug-in folders](src/components/PluginFolders.astro), and [32-bit hosts](src/components/HostWidth.astro) |
| Product guides | [Individual plug-ins](src/pages/start.astro), [Consolidated](src/pages/consolidated/), and [Meter](src/pages/meter/) |
| Rack setup and patching | [Shared installation](src/components/RackGuide.astro), [effect routing](src/content/rack.md), and [Meter routing](src/pages/meter/rack.astro) |
| Navigation and guide search labels | [Products and routes](src/lib/products.ts) |
| Directory, effect layout, and listening notes | [Directory](src/components/Directory.astro), [effect template](src/pages/plugins/%5Bslug%5D.astro), and [editorial data](src/data/) |
| Controls, defaults, and timing | [Effect metadata](../plugins/) through the [Rust catalog exporter](../manual/src/bin/export_catalog.rs) |
| Release notes | [Changelog](../CHANGELOG.md) |

Each effect has one page under `plugins/`. Open
[PurestGain](https://robhanlon22.github.io/rsAirwindows/plugins/purestgain/)
and [the same page in Consolidated](https://robhanlon22.github.io/rsAirwindows/plugins/purestgain/?product=consolidated).
The query selects the navigation, identity, and command for that product.
The page offers [separate Audio Unit presets](#update-a-preset).

[airwindows-manual](../manual/README.md) also supplies the offline
browser. See [Entry](https://robhanlon22.github.io/rsAirwindows/api/airwindows_manual/struct.Entry.html)
for the fields available to a Rust caller. Consolidated picks up new
offline text when it updates its pinned rsAirwindows revision.

## Preview a complete build

Use the [project toolchain](../README.md#build), Node.js 26, and npm.
From the repository root, build the Rust API first.

```sh
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --all-features --no-deps
cd site
npm ci --ignore-scripts
npm run build
npm run preview
```

Open `/rsAirwindows/` on the local server. The
[build checks](scripts/finish.mjs) verify links and anchors, navigation,
effect identities, source links, editor images, original articles, and
all four sets of presets. If the API is missing, check that Cargo wrote
to the workspace’s default `target/doc/` directory.

For layout work, run `npm run dev` in `site/`. Restart after changing the
catalog or editorial data. Use the complete build for the Pagefind
index, licenses, and Rust API.

### Check the reader’s path

1. Search for `Madoggy`, bookmark it, and open **Saved**. With just that
   effect saved, the command should be `cargo xtask package all rsMadoggy`.
2. Switch to Consolidated. **Saved** should offer `favorite=Madoggy`
   for `browser.txt`. Open a console page and check the desk image,
   launch command, and link back to the individual plug-in.
3. Search for `schematic` with **Search notes** on. Try `ribbon` to
   find the Meter guide. Open **Developers** in each product and follow
   the link to its Rust API.
4. At 320, 360, 768, and 1,440 pixels wide, reload each product with
   JavaScript disabled and again with scripts blocked. Tab to
   **Developers** and follow it. Try a tap. Check that the links fit,
   and that the menu and theme buttons stay hidden.
5. With scripts enabled on a phone, open the menu with Enter or Space.
   Tab reaches the first link. Escape returns focus to the button.
   Widen the page and check that the desktop links stay visible.

## Update a plug-in page

Check the effect’s `src/lib.rs` under [plugins](../plugins/) and the
[shared DSP helpers](../dsp/src/). Use the
[Airwindopedia](../Airwindopedia.txt) and
[Chris Johnson’s articles](https://www.airwindows.com/) for context.
Resolve conflicting descriptions against the port. Separate measured
behavior from listening suggestions.

1. Use the exact catalog name without the `rs` prefix. Write a sentence
   or two about the sound or purpose in
   [descriptions.json](src/data/descriptions.json).
2. Give the reader a source, a control move, and a specific sound to
   listen for in [guides.json](src/data/guides.json). Use the control
   names, menu choices, and units the host displays. The midpoint of a
   linear percentage control reads `50%`. The midpoint of PurestGain’s
   **Gain** reads `0 dB`. Explain routing and unusual defaults. For
   offline measurements, say where to put the meter. Share a stereo
   guide with a mono version only when both controls and advice apply.
3. Explain the signal path, control mapping, dry path, and channel
   routing in [technical.json](src/data/technical.json). Give every
   processor its own entry, including mono versions.
4. Add a verified title and canonical article URL to
   [posts.json](src/data/posts.json) when a match exists. Related
   processors can share a post. Omit unconfirmed links.
5. Check the category and collections in the [registry](../manual/registry.tsv).
   For unclassified effects use the [supplemental assignments](../manual/build.rs).
   Mono versions and fork variants can inherit a base category.
   Check the result in the offline browser and the directory.
6. Compare the [provenance records](../validation/provenance.csv),
   [correction table](../validation/README.md#auditing-behavior-changes),
   and [changelog](../CHANGELOG.md). In
   [differences.json](src/data/differences.json), explain what the
   listener can hear or needs to adjust. List the verified names in
   `effects` and the U or I IDs in `records`. Use an empty list for
   changes documented only in the changelog. Verify each family member
   separately. Exclude mistakes confined to earlier Rust builds.
7. Run `npm run catalog` in `site/` and inspect a full preview. Check
   control order, defaults, latency, upstream differences, and related
   effects. Follow **Rust source**. Fix incorrect control metadata in
   the effect crate and test the display round trip.

## Update a preset

Eight effects have optional [Airwindows AU starting settings](../VALIDATION.md#original-au-settings).
The name alone cannot identify the correct preset. The product determines
the state format, and AUv2 and AUv3 have different component subtypes.

- **Individual plug-in.** Save the sound from a fresh AUv2 instance to
  [public/presets](public/presets/) as `rsName.aupreset`. Record the
  changes from the defaults in [au-starts.json](src/data/au-starts.json)
  for readers using other formats. The [AUv3 route](src/pages/presets/auv3/)
  uses the same controls and substitutes the catalog’s AUv3 subtype.
- **Consolidated.** Run `cargo run --locked -p rs-consolidated --example au_starts`
  in the [Consolidated project](https://github.com/robhanlon22/rsAirwindowsConsolidated/blob/main/engine/examples/au_starts.rs).
  Copy the files under `target/presets/` to
  [public/consolidated/presets](public/consolidated/presets/), keeping
  the `auv3/` subfolder. The `consolidated-presets` feature exposes
  these files to the independent session tests in that project.

Rebuild the site. Load each preset in a second instance of its product
and format and check the displayed controls.

## Refresh the editor images

The [Galactic and 13 console images](public/consolidated/screens/) come
from [Consolidated v421](https://github.com/robhanlon22/rsAirwindowsConsolidated/releases/tag/v421).
Use the numbered source so the footer shows the build. Run the
[Metal preview test](https://github.com/robhanlon22/rsAirwindowsConsolidated/blob/8229324787854489e4fd611bb74534b23a58ad28/editor/src/tests.rs)
from that project’s root on macOS.

```sh
cargo test --locked -p rs-consolidated-editor previews -- --ignored
```

Check the 1,200 × 750 PNGs in `target/previews/`. Copy the 14 matching
filenames and inspect the controls, meters, and build number. The
[original preview set](https://github.com/robhanlon22/rsAirwindowsConsolidated/tree/902ce584f16d5ec4f480f1a084f5b8585637bafb/site/public/screens)
documents the earlier source.

The [Meter image](public/meter/rsMeter.png) comes from the
[rsMeter host example at `5215a55`](https://github.com/robhanlon22/rsMeter/blob/5215a55dceebe3b89c3f852e8876a59d5935b5a8/editor/examples/host.rs).
On a Mac with a 2× display, run these commands from that rsMeter checkout.

```sh
mkdir -p target/previews
cargo run --locked -p rs-meter-editor --example host -- target/previews
```

The example captures its own window. Open `target/previews/host.png` and
check for four falling curves, rising peaks, and the striped cursor. Copy
the 2,560 × 1,440 image to `site/public/meter/rsMeter.png` in this project.
The [earlier capture](https://github.com/robhanlon22/rsMeter/blob/47fbe0bf5b719e3439a896890b832582e8fb56a9/docs/rsMeter.png)
shows the previous display.

Keep the [Consolidated](../manual/LICENSE) and
[Meter](public/meter/LICENSE.txt) notices with the images.

## Publish

The [Rust workflow](../.github/workflows/rust.yml) builds the manual in
the Linux `docs` job. The required `verify-linux` check includes that build.
On pushes to `main`, publication waits for Linux and CodeQL. Windows and
macOS are optional. Only the deploy job has Pages write permission.
Keep the Pages source set to **GitHub Actions** so it publishes the
verified `site/dist/` output.

The npm override selects the patched CSS selector parser for the SVG
optimizer. Recheck [the advisory](https://github.com/advisories/GHSA-4x64-245j-54h4)
and `npm audit` before removing the override.
