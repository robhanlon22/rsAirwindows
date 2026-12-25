# airwindows-manual

The native browser and web directory use the same entries. The crate reads
metadata without creating audio processors. It has no GUI, host SDK or
network dependency. Use `entries()` to iterate, `find("Galactic")` to look
up an effect, or `Browser::results()` and `Browser::neighbor()` for a
filtered view. Search runs on the UI thread. Persist effect names or keys
because array indices apply only to the current build.

## Sources and updates

- The [catalog](../catalog) owns names, controls, defaults, timing and which
  processors have custom editors. The
  [editorial files](../site/src/data) supply descriptions, listening guides
  and signal paths. Edit them once for the offline and web readers.
- [Airwindopedia](../Airwindopedia.txt) by Chris Johnson supplies the original
  articles. Consecutive headings share the text that follows. Added variants
  use a parent's article when one exists. A missing article stays empty.
- [registry.tsv](registry.tsv) records menu order, collections and mono
  compatibility from Paul Walker's
  [Airwindows Consolidated](https://github.com/baconpaul/airwin2rack/tree/3117e4ac6f89dea46070b18054a5388c2239dc4f),
  imported with the browser from
  [rsAirwindowsConsolidated](https://github.com/robhanlon22/rsAirwindowsConsolidated/tree/902ce58/catalog).
  See the [MIT notice](LICENSE). When updating the source revision, compare
  all rows and collection counts, check unclassified effects in
  [build.rs](build.rs) and test native and web searches. Mono compatibility
  describes suitable input material. A mono processor has its own metadata.
- The optional `consolidated-presets` feature exposes the actual
  [Consolidated downloads](../site/public/consolidated/presets) to the
  independent native host tests. Regenerate them with Consolidated's
  `au_starts` example. Each effect in [au-starts.json](../site/src/data/au-starts.json)
  needs both its AUv2 and AUv3 files. The [individual plug-ins](../site/public/presets)
  have different IDs and state.

Run `cargo test --locked -p airwindows-manual --all-features` and the
[site checks](../site/README.md) after edits.
