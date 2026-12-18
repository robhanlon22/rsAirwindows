//! Load each CLAP binary exactly as a plug-in scanner would.
#![forbid(unsafe_code)]

#[test]
fn catalog_controls_and_state() {
    for effect in airwindows_catalog::CATALOG {
        airwindows_host::check_clap_controls(effect)
            .unwrap_or_else(|error| panic!("{} CLAP: {error}", effect.name));
    }
}
