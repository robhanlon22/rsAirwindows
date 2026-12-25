//! Join the original menus, Airwindopedia articles and editorial notes at build time.
#![forbid(unsafe_code)]

use airwindows_catalog::entries;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write};
use std::path::Path;
use std::{env, fs};

type Notes = BTreeMap<String, String>;

fn notes(file: &str) -> io::Result<Notes> {
    let path = format!("../site/src/data/{file}.json");
    println!("cargo::rerun-if-changed={path}");
    let notes: Notes = serde_json::from_str(&fs::read_to_string(path)?)?;
    let names: BTreeSet<_> = entries().map(|e| e.metadata.name).collect();
    for (name, text) in &notes {
        assert!(names.contains(name.as_str()), "Unknown {file} key {name}");
        assert!(!text.trim().is_empty(), "Empty {file} for {name}");
    }
    Ok(notes)
}

// Several consecutive headings may introduce the same article, for example
// a console's channel and bus. Each retains its own heading in the reader.
fn articles() -> io::Result<Notes> {
    println!("cargo::rerun-if-changed=../Airwindopedia.txt");
    let source = fs::read_to_string("../Airwindopedia.txt")?.replace("\r\n", "\n");
    let mut articles = Notes::new();
    let mut headings = Vec::new();
    for section in source.split("\n############ ").skip(1) {
        let (title, text) = section.split_once('\n').unwrap_or((section, ""));
        headings.push(title.trim_end());
        if !text.trim().is_empty() {
            for title in headings.drain(..) {
                let name = title.split_whitespace().next().expect("effect name");
                let article = format!("# {title}\n\n{}", text.trim());
                assert!(
                    articles.insert(name.to_owned(), article).is_none(),
                    "Repeated {name}"
                );
            }
        }
    }
    assert!(
        headings.is_empty() && !articles.is_empty(),
        "Missing article text"
    );
    Ok(articles)
}

#[derive(Clone, Copy)]
struct Menu {
    category: &'static str,
    order: u16,
    mono: bool,
    tags: u8,
}

fn registry() -> BTreeMap<&'static str, Menu> {
    println!("cargo::rerun-if-changed=registry.tsv");
    let mut rows = BTreeMap::new();
    for line in include_str!("registry.tsv").lines().skip(1) {
        let columns: Vec<_> = line.split('\t').collect();
        let [name, category, order, mono, tags] = columns[..] else {
            panic!("Invalid menu row: {line}");
        };
        let menu = Menu {
            category,
            order: match order {
                "-1" => u16::MAX,
                _ => order.parse().expect("menu position"),
            },
            mono: mono.parse().expect("mono compatibility"),
            tags: tags.split(',').fold(0, |bits, tag| {
                bits | match tag {
                    "Basic" => 1,
                    "Recommended" => 2,
                    "Latest" => 4,
                    "-" => 0,
                    _ => panic!("Unknown collection {tag}"),
                }
            }),
        };
        assert!(
            rows.insert(name, menu).is_none(),
            "Repeated registry entry {name}"
        );
    }
    rows
}

// Effects omitted from the original menus use the same categories as the suite manual.
fn category(name: &str) -> &'static str {
    match name {
        "CStrip" | "FastDistance2" | "MidBump" => "Filter",
        "BiquadStereo" => "Biquads",
        "SampleUndelay" => "Utility",
        "ClipOnly" => "Clipping",
        "Pafnuty" => "Effects",
        "Dynamics4" | "Gatelinked" => "Dynamics",
        "PointyDeluxe2" | "PunchyGuitar" => "Amp Sims",
        "Spiral3" => "Saturation",
        "TapeHack3" => "Tape",
        "Ultralight3" => "Reverb",
        name if name.starts_with("Console") => "Consoles",
        _ => panic!("Unclassified effect {name}"),
    }
}

fn presets(out: &Path) -> io::Result<()> {
    let mut file = fs::File::create(out.join("presets.rs"))?;
    writeln!(file, "&[")?;
    for name in notes("au-starts")?.keys() {
        writeln!(
            file,
            r#"({name:?},
            include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../site/public/consolidated/presets/rs{name}.aupreset")),
            include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../site/public/consolidated/presets/auv3/rs{name}-AUv3.aupreset"))),"#
        )?;
    }
    writeln!(file, "]")
}

fn main() -> io::Result<()> {
    let directory = env::var_os("OUT_DIR").expect("Cargo output directory");
    let out = Path::new(&directory);
    if env::var_os("CARGO_FEATURE_CONSOLIDATED_PRESETS").is_some() {
        presets(out)?;
    }
    let rows = registry();
    let articles = articles()?;
    let summaries = notes("descriptions")?;
    let guides = notes("guides")?;
    let paths = notes("technical")?;
    let mut file = io::BufWriter::new(fs::File::create(out.join("entries.rs"))?);
    let mut factory = None;
    writeln!(file, "static ENTRIES: &[Entry] = &[")?;
    for (index, entry) in entries().enumerate() {
        let meta = entry.metadata;
        let name = meta.name;
        let base = meta
            .parent
            .or_else(|| name.strip_suffix("Mono"))
            .or_else(|| name.strip_suffix("mono"))
            .unwrap_or(name);
        // Added variants inherit their parent's shelf but not its collection tags.
        let menu = rows.get(name).copied().unwrap_or_else(|| {
            let parent = rows.get(base);
            Menu {
                category: parent.map_or("Unclassified", |p| p.category),
                order: parent.map_or(u16::MAX, |p| p.order),
                mono: meta.mono,
                tags: 0,
            }
        });
        let category = match menu.category {
            "Unclassified" => category(base),
            shelf => shelf,
        };
        let article = articles
            .get(name)
            .or_else(|| {
                articles.get(if base == "C5RawChannel" {
                    "C5RawConsole"
                } else {
                    base
                })
            })
            .map_or("", String::as_str);
        let guide = guides.get(name).unwrap_or_else(|| &guides[base]);
        writeln!(
            file,
            "Entry {{ index: {index}, metadata: &airwindows_catalog::CATALOG[{index}], module: {:?}, category: {category:?}, order: {}, mono: {}, tags: {}, console: {}, summary: {:?}, guide: {guide:?}, signal_path: {:?}, article: {article:?} }},",
            entry.module,
            menu.order,
            menu.mono,
            menu.tags,
            entry.has_editor(),
            summaries[name],
            paths[name]
        )?;
        if name == "Galactic" {
            factory = Some(index);
        }
    }
    writeln!(file, "];")?;
    writeln!(
        file,
        "/// Original factory effect.\npub const GALACTIC: &Entry = &ENTRIES[{}];",
        factory.expect("Galactic")
    )?;
    file.flush()
}
