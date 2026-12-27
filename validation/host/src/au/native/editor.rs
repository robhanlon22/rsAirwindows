//! The AU publishes a factory class and a retained bundle URL to the host.
use super::{Component, Output};
use crate::editor::Result;
use airwindows_dsp::Metadata;
use airwindows_host_kit::Window;
use objc2::{
    msg_send,
    rc::{Retained, autoreleasepool},
    runtime::{AnyClass, NSObject},
};
use objc2_app_kit::NSView;
use objc2_audio_toolbox as au;
use objc2_core_foundation::CFRetained;
use objc2_foundation::NSSize;
use std::{ffi::CString, mem::MaybeUninit};

pub(crate) fn check_view(desc: &Metadata) -> Result<()> {
    let path = crate::binary(desc, "au", "component")?;
    let component = Component::load(&path, desc)?;
    let unit = component.open::<257>()?;
    let channels = if desc.mono { 1 } else { 2 };
    unit.initialize(48000., channels)?;
    let mut info = MaybeUninit::<au::AudioUnitCocoaViewInfo>::uninit();
    // SAFETY: The global CocoaUI property returns one full record with two
    // owned CF objects. Its size is checked before unwrapping the output.
    let (location, name) = unsafe {
        unit.read(au::kAudioUnitProperty_CocoaUI, 0, &mut info)?;
        let info = info.assume_init();
        (
            CFRetained::from_raw(info.mCocoaAUViewBundleLocation),
            CFRetained::from_raw(info.mCocoaAUViewClass[0]),
        )
    };
    let url = location.path().ok_or("missing bundle URL")?.to_string();
    assert!(
        url.trim_end_matches('/')
            .ends_with(&format!("{}.component", desc.plugin_name())),
        "{url}"
    );
    let name = CString::new(name.to_string())?;
    let class = AnyClass::get(&name).ok_or("unregistered Cocoa view factory")?;
    // SAFETY: The trusted AU's factory conforms to the AUCocoaUIBase ABI.
    let factory: Retained<NSObject> = unsafe { msg_send![class, new] };
    for pass in 0..2 {
        autoreleasepool(|_| -> Result<()> {
            let preferred = if pass == 0 {
                NSSize::ZERO
            } else {
                NSSize::new(640., 360.)
            };
            // SAFETY: The unit is live and the view is retained through detachment.
            let view: Retained<NSView> =
                unsafe { msg_send![&*factory,uiViewForAudioUnit:unit.handle,withSize:preferred] };
            let size = view.bounds().size;
            assert!(size.width > 0. && size.height > 0.);
            if pass == 1 {
                assert!(size.width <= preferred.width && size.height <= preferred.height);
            }
            let parent = Window::new(size.width as u16, size.height as u16)?;
            parent.parent().addSubview(&view);
            parent.verify(&view)?;
            for (width, height) in crate::editor_sizes(desc) {
                parent.resize(width.into(), height.into());
                view.setFrameSize(parent.parent().bounds().size);
                parent.verify(&view)?;
            }
            for block in 0..16 {
                let offset = (16 * pass + block) * 257;
                unit.supply(offset, [&[0.125; 257], &[-0.25; 257]]);
                let rendered = unit.render(channels, offset, 257, Output::Host)?;
                assert!(rendered[0].iter().all(|v| v.is_finite()));
            }
            if pass == 0 {
                let id = desc.params.len() as u32 - 1;
                let before = unit.parameter(id)?;
                crate::editor::fader(&view);
                assert_ne!(unit.parameter(id)?, before);
            }
            parent.resize(size.width * 2., size.height * 2.);
            view.setFrameSize(parent.parent().bounds().size);
            parent.verify(&view)?;
            view.removeFromSuperview();
            parent.detached()?;
            Ok(())
        })?;
    }
    unit.close()?;
    Ok(())
}
