//! DitherMeDiskers · Airwindows (MIT)
use crate::{raw_quantizer::Shaped, Descriptor};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<Shaped<16>, _>("DitherMeDiskers", "rsdmdk", &[]).with_latency(1);
