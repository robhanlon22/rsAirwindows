//! Directory and native editor menu behavior.
use airwindows_manual::{
    Browser, Collection, Direction, Entry, GALACTIC, Order, at, entries, find,
};

#[test]
fn every_entry_is_reachable_and_documented() {
    for row in airwindows_manual::REGISTRY_TSV.lines().skip(1) {
        let (name, _) = row.split_once('\t').expect("registry row");
        assert!(find(name).is_some(), "{name}");
    }
    for (index, entry) in entries().enumerate() {
        let meta = entry.metadata;
        assert_eq!(entry.index(), index);
        assert_eq!(at(index).expect("index").metadata.key, meta.key);
        assert_eq!(find(meta.name).expect("effect").index(), index);
        assert_eq!(find(&meta.plugin_name()).expect("plug-in").index(), index);
        assert_ne!(entry.category, "Unclassified");
        assert!(!entry.summary.is_empty() && !entry.signal_path.is_empty());
    }
    assert!(at(entries().len()).is_none());
    for name in ["DCVoltage", "DitherFloat"] {
        assert!(!find(name).expect("offline-only effect").guide.is_empty());
    }
    assert_eq!(GALACTIC.category, "Reverb");
    assert!(GALACTIC.article.contains("super-reverb"));
    assert!(
        find("C5RawChannel")
            .expect("channel")
            .article
            .starts_with("# C5RawConsole ")
    );
    assert!(find("Console0Buss").expect("buss").article.len() > 5000);
    assert_eq!(
        find("TapeDelay").expect("delay").metadata.id(),
        "rsAirwindows.TapeDelay"
    );
}

#[test]
fn membership_search_and_empty_favorites() {
    let mut browser = Browser::default();
    for (collection, expected) in [
        (Collection::Recommended, 134),
        (Collection::Basic, 39),
        (Collection::Latest, 311),
        (Collection::All, 565),
        (Collection::Desks, 13),
        (Collection::Favorites, 0),
    ] {
        browser.collection = collection;
        assert_eq!(browser.results().len(), expected, "{collection:?}");
    }
    let current = find("Galactic").expect("matching effect");
    assert!(browser.neighbor(current, Direction::Next).is_none());
    browser.favorites.insert("Galactic".to_owned());
    assert_eq!(browser.results()[0].metadata.name, "Galactic");
    browser.collection = Collection::All;
    browser.query = "rEvErB".into();
    assert!(
        browser
            .results()
            .iter()
            .any(|e| e.metadata.name == "Galactic")
    );
    browser.query = "rscOnSoLeX3 mono".into();
    assert_eq!(browser.results()[0].metadata.name, "ConsoleX3Mono");
    browser.query = "Slow Fade".into();
    assert!(
        browser
            .results()
            .iter()
            .any(|e| e.metadata.name == "PurestGain")
    );
    browser.query = "no such effect".into();
    assert!(browser.results().is_empty());
}

#[test]
fn jog_wraps_inside_current_collection_in_either_order() {
    let mut b = Browser::default();
    for order in [Order::Alphabetical, Order::Chris] {
        b.order = order;
        let results = b.results();
        let first = results[0];
        let last = *results.last().expect("matching effect");
        assert_eq!(
            b.neighbor(first, Direction::Previous)
                .expect("matching effect")
                .index(),
            last.index()
        );
        assert_eq!(
            b.neighbor(last, Direction::Next)
                .expect("matching effect")
                .index(),
            first.index()
        );
    }
    b.collection = Collection::All;
    b.category = Some("Reverb");
    b.order = Order::Chris;
    let next = b
        .neighbor(find("Galactic").expect("matching effect"), Direction::Next)
        .expect("matching effect");
    assert_eq!(next.metadata.name, "Galactic2");
}

#[test]
fn an_extended_directory_jogs_and_filters_without_changing_the_suite() {
    static EXTRA: Entry = Entry::extension(
        0,
        &airwindows_dsp::Metadata::stereo("Extra", &[]),
        "extra",
        "Reverb",
        "Test processor",
        "Listen for the decay.",
        "Stereo reverb",
    );
    let directory = || entries().chain([&EXTRA]);
    assert_eq!(EXTRA.index(), entries().len());
    assert!(find("Extra").is_none());
    assert!(at(EXTRA.index()).is_none());
    let mut browser = Browser {
        collection: Collection::All,
        category: Some("Reverb"),
        order: Order::Chris,
        ..Browser::default()
    };
    let list = browser.results_in(directory());
    assert_eq!(list.len(), browser.results().len() + 1);
    assert_eq!(
        browser
            .neighbor_in(&EXTRA, Direction::Next, directory())
            .map(Entry::index),
        Some(list[0].index())
    );
    assert_eq!(
        browser
            .neighbor_in(list[0], Direction::Previous, directory())
            .map(Entry::index),
        Some(EXTRA.index())
    );
    browser.query = "rsExtra".into();
    assert_eq!(browser.results_in(directory()).len(), 1);
    browser.collection = Collection::Recommended;
    assert!(browser.results_in(directory()).is_empty());
    browser.collection = Collection::Favorites;
    browser.favorites.insert("Extra".into());
    assert_eq!(browser.results_in(directory())[0].index(), EXTRA.index());
    assert!(browser.results().is_empty());
}
