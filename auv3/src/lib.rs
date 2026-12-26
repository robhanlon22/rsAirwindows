//! One AUv3 extension, one native Audio Component per linked processor.
#![cfg(target_os = "macos")]

use objc2::{ClassType, runtime::AnyClass};
use objc2_audio_toolbox::AudioComponentDescription;

const TYPE: u32 = u32::from_be_bytes(*b"aufx");
const MAKER: u32 = u32::from_be_bytes(*b"rsAw");
const COUNT: usize = airwindows_catalog::MAX_PARAMETERS;

fn find(request: AudioComponentDescription) -> Option<&'static airwindows_dsp::Descriptor> {
    if request.componentType != TYPE || request.componentManufacturer != MAKER {
        return None;
    }
    airwindows_processors::entries()
        .map(airwindows_processors::Entry::descriptor)
        .find(|desc| u32::from_be_bytes(desc.auv3_subtype()) == request.componentSubType)
}

mod controller;
mod parameters;
mod render;
mod session;
mod unit;

/// Register the principal AUAudioUnitFactory before Foundation loads the extension.
pub fn register() -> &'static AnyClass {
    controller::Controller::class()
}
