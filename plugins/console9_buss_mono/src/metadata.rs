use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::mono(
    "Console9BussMono",
    "rscn9n",
    &[Parameter::new("Fader", 0.5)],
);
