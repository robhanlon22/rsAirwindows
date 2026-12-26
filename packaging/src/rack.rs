//! Register each processor as an independent module in the Rack browser.
use airwindows_dsp::VENDOR;
use airwindows_packaging::rack::Rack;
use serde_json::{Value, json};
use std::{io, path::Path};

fn manifest(build: &str) -> Value {
    let modules: Vec<_> = airwindows_manual::entries()
        .map(|entry| {
            let slug = entry.metadata.plugin_name();
            let page = entry.metadata.name.to_ascii_lowercase();
            json!({
                "slug": slug,
                "name": slug,
                "description": entry.summary,
                "tags": ["Effect", "Polyphonic"],
                "manualUrl": format!("https://robhanlon22.github.io/rsAirwindows/plugins/{page}/")
            })
        })
        .collect();
    json!({
        "slug": VENDOR,
        "name": VENDOR,
        "brand": VENDOR,
        "version": format!("2.{build}.0"),
        "license": "MIT",
        "author": "Rob Hanlon, Chris Johnson, Paul Walker and contributors",
        "authorUrl": "https://github.com/robhanlon22",
        "manualUrl": "https://robhanlon22.github.io/rsAirwindows/rack/",
        "sourceUrl": "https://github.com/robhanlon22/rsAirwindows",
        "donateUrl": "https://www.patreon.com/airwindows",
        "modules": modules
    })
}

/// Stage a Rack package or run the SDK test host against an existing build.
///
/// # Errors
/// Propagates missing SDK, compilation and package validation failures.
pub fn run(root: &Path, out: &Path, verify: bool) -> io::Result<()> {
    let build = env!("CARGO_PKG_VERSION_MAJOR");
    Rack {
        name: VENDOR,
        package: "airwindows-rack",
        version: build,
        manifest: &serde_json::to_string_pretty(&manifest(build))?,
    }
    .run_in(root, out, verify)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_slug_is_the_exact_plugin_name_in_catalog_order() {
        let data = manifest("673");
        assert_eq!(data["version"], "2.673.0");
        let models = data["modules"].as_array().expect("Rack model list");
        assert_eq!(models.len(), airwindows_catalog::CATALOG.len());
        for (entry, model) in airwindows_catalog::entries().zip(models) {
            let name = entry.metadata.plugin_name();
            assert_eq!(model["slug"], name);
            assert!(
                name.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
            );
            assert!(
                !model["description"]
                    .as_str()
                    .expect("description")
                    .is_empty()
            );
        }
    }
}
