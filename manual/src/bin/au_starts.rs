//! Stage the individual plug-ins’ AUv2 and AUv3 downloads for the manual and native host.
#![forbid(unsafe_code)]

use airwindows_manual::find;
use std::io::{self, Error};
use std::path::Path;
use std::{env, fs};

fn main() -> io::Result<()> {
    let mut args = env::args_os().skip(1);
    let Some(directory) = args.next().filter(|_| args.len() == 0) else {
        return Err(Error::other("usage: au_starts OUTPUT_DIRECTORY"));
    };
    let output = Path::new(&directory);
    fs::create_dir_all(output.join("auv3"))?;
    for (name, original, extension) in starts()? {
        fs::write(output.join(format!("{name}.aupreset")), original)?;
        fs::write(output.join(format!("auv3/{name}-AUv3.aupreset")), extension)?;
    }
    Ok(())
}

fn starts() -> io::Result<Vec<(String, String, String)>> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/manual/presets");
    let mut starts = Vec::new();
    for item in fs::read_dir(directory)? {
        let path = item?.path();
        if path.extension().is_none_or(|ext| ext != "aupreset") {
            continue;
        }
        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or_else(|| Error::other("invalid preset name"))?;
        let original = fs::read_to_string(&path)?;
        let extension = convert(name, &original)?;
        starts.push((name.to_owned(), original, extension));
    }
    if starts.is_empty() {
        return Err(Error::other("no AU starting presets"));
    }
    Ok(starts)
}

// The two suite formats store identical controls. Replace only the subtype of
// the known AUv2 export, leaving the native state payload byte-for-byte intact.
fn convert(name: &str, xml: &str) -> io::Result<String> {
    let entry = find(name)
        .filter(|e| e.metadata.plugin_name() == name)
        .ok_or_else(|| Error::other(format!("unknown plug-in {name}")))?;
    let v2 = u32::from_be_bytes(entry.metadata.au_subtype());
    let v3 = u32::from_be_bytes(entry.metadata.auv3_subtype());
    let key = "<key>subtype</key>";
    let invalid = || Error::other(format!("expected the AUv2 subtype for {name}"));
    let (_, rest) = xml.split_once(key).ok_or_else(invalid)?;
    let value = rest.trim_start();
    let after = value
        .strip_prefix(&format!("<integer>{v2}</integer>"))
        .ok_or_else(invalid)?;
    if after.contains(key) || v2 == v3 {
        return Err(invalid());
    }
    let before = &xml[..xml.len() - value.len()];
    Ok(format!("{before}<integer>{v3}</integer>{after}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_pairs_keep_distinct_format_identities() {
        let files = starts().expect("suite presets");
        assert_eq!(files.len(), 8);
        let mut seen = std::collections::HashSet::new();
        for (name, v2, v3) in files {
            assert!(convert(&name, &v3).is_err());
            assert!(convert(&name, &v2.replace("subtype", "other")).is_err());
            assert!(convert(&name, &format!("{v2}{v2}")).is_err());
            assert!(seen.insert(v2));
            assert!(seen.insert(v3));
        }
    }
}
