//! Construct adapter test instances with the descriptor's own AU subtype.
use super::{Descriptor, Plugin};
use airwindows_validation::fixtures::{DELAY, SETUP_DELAY};

fn unit(desc: &'static Descriptor) -> Plugin {
    let subtype = desc.id.as_bytes()[2..].try_into().unwrap();
    Plugin::new(desc, u32::from_be_bytes(subtype))
}

pub(super) fn stereo() -> Plugin {
    unit(&DELAY)
}

pub(super) fn setup_delay() -> Plugin {
    unit(&SETUP_DELAY)
}
