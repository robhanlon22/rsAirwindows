# airwindows-manual

The `airwindows-manual` crate gives a Rust app a searchable copy of
the [effect directory](https://robhanlon22.github.io/rsAirwindows/).
It includes controls, listening notes, signal paths, and Chris Johnson’s
Airwindopedia entries. You can browse the same material as the
Consolidated editor without loading a processor or contacting a server.

## Find an effect by its controls

Add `airwindows-manual` as a path dependency on this folder or pin the
same Git revision as your other rsAirwindows crates. Searching all
effects for **Bigness** finds two reverbs, **Galactic** and **Galactic3**.
The default **Recommended** collection includes only the first.

```rust
use airwindows_manual::{Browser, Collection};

fn main() {
    let browser = Browser {
        collection: Collection::All,
        query: "Bigness".into(),
        ..Browser::default()
    };
    for entry in browser.results() {
        println!("{} — {}", entry.metadata.name, entry.summary);
    }
}
```

Call `results()` on the UI thread because it allocates a list. Each word
must match part of the effect name, category, or a control name. The
browser groups results by category and sorts each group alphabetically
or in Chris’s order.
`Browser::neighbor` wraps inside the current results.

Use `entries()` for the complete catalog or `find("Galactic")` for a
known name. Save canonical names or metadata keys. Array positions are
local to a build. See [Entry](https://robhanlon22.github.io/rsAirwindows/api/airwindows_manual/struct.Entry.html)
for the fields available without an audio engine.

## Extend a directory

A host with extra processors can append static pages made with
`Entry::extension`. Number them from zero in the same order as the extra
processors. Pass `entries().chain(extra.iter())` to `Browser::results_in` and
`Browser::neighbor_in` to include those pages in search and navigation.
The built-in `entries`, `at` and `find` functions keep the suite catalog.
Persist names or metadata keys even when saving choices from an extension.

## Sources and updates

| Data | Source |
| --- | --- |
| Controls, defaults, timing, and console support | [Catalog](../catalog/) |
| Summaries, listening notes, and signal paths | [Editorial files](data/) |
| Chris Johnson’s original articles | [Airwindopedia](../Airwindopedia.txt) |
| Menu order, collections, and suitability for mono input | [Registry](registry.tsv) and [supplemental assignments](build.rs) |

Consecutive Airwindopedia headings share the article that follows.
Mono versions can share an article with their stereo counterparts. A missing
article leaves `entry.article` empty. `entry.mono` describes suitable
source material. Use `entry.metadata.mono` to check the processor layout.

The [Airwindows Consolidated registry](https://github.com/baconpaul/airwin2rack/tree/3117e4ac6f89dea46070b18054a5388c2239dc4f)
and browser came through [rsAirwindowsConsolidated](https://github.com/robhanlon22/rsAirwindowsConsolidated/tree/902ce584f16d5ec4f480f1a084f5b8585637bafb/catalog).
Keep the [MIT notice](LICENSE). When updating the revision, compare each
row and the collection counts. Check unclassified effects in `build.rs`.

## Check a change

From the workspace root, run the browser and exporter tests. The second
command writes the same catalog that the shared manual uses.

```sh
cargo test --locked -p airwindows-manual
cargo run --locked -q -p airwindows-manual --bin export_catalog > target/catalog.json
```

Compare the [directory results for Bigness](https://robhanlon22.github.io/rsAirwindows/?q=Bigness)
with the same search in Consolidated’s **All effects** collection.
Turn off **Mono-compatible only** in Consolidated to see both reverbs.

The [editorial guide](../docs/manual/README.md) covers listening notes,
upstream comparisons, and individual Audio Unit presets. Consolidated
keeps its own [preset files and host tests](https://github.com/robhanlon22/rsAirwindowsConsolidated/blob/main/site/README.md#audio-unit-presets)
because it has a different plug-in identity and state format.
