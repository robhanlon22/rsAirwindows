//! DitherMeDiskers · Airwindows (MIT)
use crate::{Descriptor, raw_quantizer::Shaped};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<Shaped<16>, _>("DitherMeDiskers", "rsdmdk", &[]).with_latency(1);
