//! Search and read the effect manual offline without loading any processors.
//!
//! The directory, original notes and collections are also the source for
//! the web manual. Search and navigation allocate on the UI thread.
#![forbid(unsafe_code)]

mod browser;
use airwindows_dsp::Metadata;
pub use browser::{Browser, Collection, Direction, Order};

/// Source menu order, collections and mono compatibility from AirwinRegistry.
pub const REGISTRY_TSV: &str = include_str!("../registry.tsv");

/// Downloadable (effect name, AUv2, AUv3) presets for native host validation.
#[cfg(feature = "consolidated-presets")]
pub const CONSOLIDATED_PRESETS: &[(&str, &[u8], &[u8])] =
    include!(concat!(env!("OUT_DIR"), "/presets.rs"));

/// Effect metadata with its AirwinRegistry menu position and offline notes.
#[derive(Debug)]
#[non_exhaustive]
pub struct Entry {
    index: usize,
    /// Stable identity, controls and timing shared with the single-effect version.
    pub metadata: &'static Metadata,
    /// Rust module name in the pinned rsAirwindows source.
    pub module: &'static str,
    /// Name of the browser section.
    pub category: &'static str,
    order: u16,
    tags: u8,
    /// Suitable for a mono signal according to the original registry.
    pub mono: bool,
    /// A custom desk is available for this effect.
    pub console: bool,
    /// Short explanation from the suite directory.
    pub summary: &'static str,
    /// Listening exercise.
    pub guide: &'static str,
    /// How controls affect signal flow.
    pub signal_path: &'static str,
    /// Chris Johnson's Airwindopedia entry, empty when unavailable.
    pub article: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/entries.rs"));

impl Entry {
    /// Internal position for this build only. Store the metadata key in sessions.
    #[must_use]
    pub const fn index(&self) -> usize {
        self.index
    }
    /// Belongs to an original named collection.
    #[must_use]
    pub fn belongs(&self, collection: Collection) -> bool {
        match collection {
            Collection::All => true,
            Collection::Recommended => self.tags & 2 != 0,
            Collection::Basic => self.tags & 1 != 0,
            Collection::Latest => self.tags & 4 != 0,
            Collection::Desks => self.console,
            Collection::Favorites => false,
        }
    }
}
/// All effects in suite order, including zero-control processors and full consoles.
pub fn entries() -> impl ExactSizeIterator<Item = &'static Entry> {
    ENTRIES.iter()
}
/// Resolve a transient in-memory catalog position.
#[must_use]
pub fn at(index: usize) -> Option<&'static Entry> {
    ENTRIES.get(index)
}
/// Resolve a canonical name with or without its suite prefix.
#[must_use]
pub fn find(name: &str) -> Option<&'static Entry> {
    entries().find(|e| e.metadata.matches_name(name))
}
