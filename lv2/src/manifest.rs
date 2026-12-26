//! Write the bundle index and all port descriptions from the catalog.
#![forbid(unsafe_code)]

use airwindows_catalog::entries;
use airwindows_dsp::Metadata;
use airwindows_lv2::{FIRST, PREFIX, plain};
use std::{
    env,
    fs::File,
    io::{self, BufWriter, Write},
    path::PathBuf,
};

const PREFIXES: &str = r"@prefix doap: <http://usefulinc.com/ns/doap#> .
@prefix lv2: <http://lv2plug.in/ns/lv2core#> .
@prefix pprops: <http://lv2plug.in/ns/ext/port-props#> .
@prefix rdf: <http://www.w3.org/1999/02/22-rdf-syntax-ns#> .
@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .
@prefix ui: <http://lv2plug.in/ns/extensions/ui#> .";

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

fn ports(out: &mut impl Write, desc: &Metadata) -> io::Result<()> {
    writeln!(out, "    lv2:port")?;
    for (i, name) in ["Input L", "Input R", "Output L", "Output R"]
        .iter()
        .enumerate()
    {
        let direction = if i < 2 { "InputPort" } else { "OutputPort" };
        let symbol = name.to_ascii_lowercase().replace(' ', "_");
        writeln!(
            out,
            r#"    [ a lv2:AudioPort, lv2:{direction} ; lv2:index {i} ; lv2:symbol "{symbol}" ; lv2:name "{name}" ],"#
        )?;
    }
    for (i, p) in desc.params.iter().enumerate() {
        let lo = plain(p, 0.);
        let hi = plain(p, 1.);
        write!(
            out,
            r#"    [ a lv2:ControlPort, lv2:InputPort ; lv2:index {} ; lv2:symbol "p{}" ; lv2:name "{}" ;
      lv2:minimum {:?} ; lv2:maximum {:?} ; lv2:default {:?}"#,
            FIRST + i,
            i + 1,
            escape(p.name),
            lo.min(hi),
            lo.max(hi),
            plain(p, p.default)
        )?;
        if let Some(menu) = desc.menu(i) {
            write!(
                out,
                " ;\n      lv2:portProperty lv2:integer, lv2:enumeration"
            )?;
            for (choice, label) in menu.labels.iter().enumerate() {
                write!(
                    out,
                    " ;\n      lv2:scalePoint [ rdf:value {choice} ; rdfs:label \"{}\" ]",
                    escape(label)
                )?;
            }
        }
        if Some(i) == desc.setup_parameter() {
            write!(out, " ;\n      lv2:portProperty pprops:notAutomatic")?;
        }
        writeln!(out, " ],")?;
    }
    let enabled = FIRST + desc.params.len();
    let latency = enabled + 1;
    writeln!(
        out,
        r#"    [ a lv2:ControlPort, lv2:InputPort ; lv2:index {enabled} ; lv2:symbol "enabled" ; lv2:name "Enabled" ;
      lv2:designation lv2:enabled ; lv2:portProperty lv2:toggled ; lv2:minimum 0.0 ; lv2:maximum 1.0 ; lv2:default 1.0 ],
    [ a lv2:ControlPort, lv2:OutputPort ; lv2:index {latency} ; lv2:symbol "latency" ; lv2:name "Latency" ;
      lv2:designation lv2:latency ; lv2:portProperty lv2:reportsLatency, lv2:integer ] ."#
    )
}

fn export(manifest: &mut impl Write, plugin: &mut impl Write) -> io::Result<()> {
    let project = env!("CARGO_PKG_REPOSITORY");
    let release = env!("CARGO_PKG_VERSION_MAJOR");
    writeln!(manifest, "{PREFIXES}")?;
    writeln!(
        plugin,
        r#"{PREFIXES}

<{project}> a doap:Project ;
    doap:name "rsAirwindows" ;
    doap:release [ a doap:Version ; doap:revision "{release}" ] ."#
    )?;
    for entry in entries() {
        let d = entry.metadata;
        let uri = format!("{PREFIX}{}", d.name);
        writeln!(
            manifest,
            "<{uri}> a lv2:Plugin ; lv2:binary <rsAirwindows.so> ; rdfs:seeAlso <plugin.ttl> ."
        )?;
        if entry.has_editor() {
            writeln!(
                manifest,
                "<{uri}-ui> a ui:X11UI ; ui:binary <rsAirwindows.so> ; rdfs:seeAlso <plugin.ttl> ."
            )?;
            writeln!(
                plugin,
                r"
<{uri}-ui> a ui:X11UI ;
    lv2:requiredFeature ui:parent, ui:idleInterface, <http://lv2plug.in/ns/ext/instance-access> ;
    lv2:optionalFeature ui:resize, ui:touch ;
    lv2:extensionData ui:idleInterface, ui:resize ."
            )?;
        }
        writeln!(
            plugin,
            r#"
<{uri}> a lv2:Plugin ;
    doap:name "{}" ;
    lv2:project <{project}> ;
    doap:license <https://opensource.org/license/mit/> ;"#,
            d.plugin_name()
        )?;
        if entry.has_editor() {
            writeln!(plugin, "    ui:ui <{uri}-ui> ;")?;
        }
        ports(plugin, d)?;
    }
    manifest.flush()?;
    plugin.flush()
}

fn main() -> io::Result<()> {
    let root = PathBuf::from(
        env::args_os()
            .nth(1)
            .ok_or_else(|| io::Error::other("expected an LV2 bundle directory"))?,
    );
    let create = |name: &str| File::create(root.join(name)).map(BufWriter::new);
    export(&mut create("manifest.ttl")?, &mut create("plugin.ttl")?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use airwindows_lv2::normalized;

    #[test]
    fn all_descriptors_have_exact_defaults_and_reachable_menu_choices() {
        let mut count = 0;
        for entry in entries() {
            let d = entry.metadata;
            for (i, p) in d.params.iter().enumerate() {
                let value = plain(p, p.default);
                assert_eq!(normalized(d, i, value), Some(p.default));
                let (a, b) = (plain(p, 0.), plain(p, 1.));
                assert!(
                    a.is_finite() && b.is_finite() && a != b,
                    "{} {}",
                    d.name,
                    p.name
                );
                assert!((a.min(b)..=a.max(b)).contains(&value));
                assert!(normalized(d, i, f32::NAN).is_none());
                if let Some(menu) = d.menu(i) {
                    for k in 0..menu.labels.len() {
                        let v = normalized(d, i, k as f32).expect("menu index");
                        assert_eq!(plain(p, v), k as f32, "{} {}", d.name, p.name);
                    }
                }
                count += 1;
            }
        }
        assert_eq!(count, 2204);
    }

    #[test]
    fn bundle_index_and_port_inventory_match_the_catalog() -> io::Result<()> {
        let (mut index, mut data) = (Vec::new(), Vec::new());
        export(&mut index, &mut data)?;
        let index = String::from_utf8(index).expect("manifest");
        let data = String::from_utf8(data).expect("plug-ins");
        assert_eq!(index.matches(" a lv2:Plugin ").count(), 568);
        assert_eq!(index.matches(" a ui:X11UI ").count(), 13);
        assert_eq!(data.matches("lv2:index ").count(), 568 * (FIRST + 2) + 2204);
        assert_eq!(data.matches("lv2:designation lv2:latency").count(), 568);
        assert_eq!(data.matches("lv2:designation lv2:enabled").count(), 568);
        assert_eq!(
            data.matches("lv2:portProperty pprops:notAutomatic").count(),
            1
        );
        assert_eq!(data.matches("ui:ui <").count(), 13);
        Ok(())
    }
}
