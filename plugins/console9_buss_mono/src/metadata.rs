use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::mono("Console9BussMono", &[Parameter::percent("Fader", 0.5)]);
