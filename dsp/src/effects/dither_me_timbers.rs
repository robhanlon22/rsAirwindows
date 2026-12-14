//! DitherMeTimbers · Airwindows (MIT)
use crate::{raw_quantizer::Shaped, Descriptor};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<Shaped<24>, _>("DitherMeTimbers", "rsdmtb", &[]).with_latency(1);
