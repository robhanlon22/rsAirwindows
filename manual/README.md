# airwindows-manual

Search the rsAirwindows catalog inside a Rust app without loading any
processors or contacting a server. The offline browser and the
[web directory](https://robhanlon22.github.io/rsAirwindows/) share the
same names, controls, listening guides, and original articles.

## Find an effect by its controls

Add `airwindows-manual` as a path dependency on this folder or pin the
same Git revision as your other rsAirwindows crates. This program finds
**PurestGain** by the name of its second control.

```rust
use airwindows_manual::{Browser, Collection};

fn main() {
    let browser = Browser {
        collection: Collection::All,
        query: "Slow Fade".into(),
        ..Browser::default()
    };
    for entry in browser.results() {
        println!("{} — {}", entry.metadata.name, entry.summary);
    }
}
```

Search runs on the UI thread and allocates a result list. Each word must
match the name, category, or a control. The browser groups by category
and can sort alphabetically or in Chris’s order within each category.
`Browser::neighbor` wraps inside the current results.

Use `entries()` for the complete catalog or `find("Galactic")` for a
known name. Save canonical names or metadata keys. Array positions are
local to a build. See [Entry](https://robhanlon22.github.io/rsAirwindows/api/airwindows_manual/struct.Entry.html)
for the fields available without an audio engine.

## Sources and updates

| Data | Source |
| --- | --- |
| Controls, defaults, timing, and console support | [Catalog](../catalog/) |
| Summaries, listening exercises, and signal paths | [Editorial files](../site/src/data/) |
| Chris Johnson’s original articles | [Airwindopedia](../Airwindopedia.txt) |
| Menu order, collections, and suitability for mono input | [Registry](registry.tsv) and [supplemental assignments](build.rs) |

Consecutive Airwindopedia headings share the article that follows.
Added variants use their parent’s article when available. A missing
article leaves `entry.article` empty. `entry.mono` describes suitable
source material. Use `entry.metadata.mono` to check the processor layout.

The [Airwindows Consolidated registry](https://github.com/baconpaul/airwin2rack/tree/3117e4ac6f89dea46070b18054a5388c2239dc4f)
and browser came through [rsAirwindowsConsolidated](https://github.com/robhanlon22/rsAirwindowsConsolidated/tree/902ce584f16d5ec4f480f1a084f5b8585637bafb/catalog).
Keep the [MIT notice](LICENSE). When updating the revision, compare each
row and the collection counts. Check unclassified effects in `build.rs`
and test searches in both directories.

## Check a change

Run `cargo test --locked -p airwindows-manual --all-features` from the
workspace root, then [build the manual](../site/README.md#preview-a-complete-build).
The optional `consolidated-presets` feature exposes the two actual
[Consolidated presets](../site/public/consolidated/presets/) per listed
effect for independent AUv2 and AUv3 host tests. Use the
[preset instructions](../site/README.md#update-a-preset) to regenerate
them. The [individual plug-in presets](../site/public/presets/) use
different component IDs and state.
