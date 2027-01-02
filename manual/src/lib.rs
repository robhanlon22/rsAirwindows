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

/// Effect metadata with its AirwinRegistry menu position and offline notes.
#[derive(Debug)]
#[non_exhaustive]
pub struct Entry {
    index: usize,
    /// Stable identity, controls and timing shared with the single-effect version.
    pub metadata: &'static Metadata,
    /// Rust module name in the processor's source repository.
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
    /// Additional operating notes, empty if none are needed.
    pub guide: &'static str,
    /// How controls affect signal flow.
    pub signal_path: &'static str,
    /// Chris Johnson's Airwindopedia entry, empty when unavailable.
    pub article: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/entries.rs"));

impl Entry {
    /// Describe a processor appended to the built-in manual by another crate.
    ///
    /// Number extensions from zero in the same order as the additional processors.
    /// Each needs its own metadata key and name. Extensions appear in All and
    /// Favorites, after original entries in their category under Chris's ordering.
    /// They have no original collection tags, desk editor or Airwindopedia text.
    #[must_use]
    pub const fn extension(
        offset: usize,
        metadata: &'static Metadata,
        module: &'static str,
        category: &'static str,
        summary: &'static str,
        guide: &'static str,
        signal_path: &'static str,
    ) -> Self {
        Self {
            index: ENTRIES.len() + offset,
            metadata,
            module,
            category,
            order: u16::MAX,
            tags: 0,
            mono: metadata.mono,
            console: false,
            summary,
            guide,
            signal_path,
            article: "",
        }
    }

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
