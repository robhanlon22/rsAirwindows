//! DitherMeTimbers · Airwindows (MIT)
use crate::{Descriptor, raw_quantizer::Shaped};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<Shaped<24>, _>("DitherMeTimbers", "rsdmtb", &[]).with_latency(1);
