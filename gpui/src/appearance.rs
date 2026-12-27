//! Query the host view on its own event thread. An unavailable preference
//! leaves an open window in its last known appearance.
use baseview::WindowContext;
use gpui::WindowAppearance;

#[cfg(any(target_os = "linux", test))]
mod x11;

#[cfg(target_os = "linux")]
pub(super) fn current(ctx: &WindowContext) -> Option<WindowAppearance> {
    std::env::var("GTK_THEME")
        .ok()
        .as_deref()
        .and_then(x11::theme)
        .or_else(|| x11::settings(&ctx.xsettings()?))
}

#[cfg(target_os = "macos")]
pub(super) fn current(ctx: &WindowContext) -> Option<WindowAppearance> {
    use objc2_app_kit::{
        NSAppearanceCustomization, NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSView,
    };
    use objc2_foundation::NSArray;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    let RawWindowHandle::AppKit(child) = ctx.window_handle().ok()?.as_raw() else {
        return None;
    };
    // SAFETY: This is the live Baseview child on the main thread. The two
    // immutable appearance names are owned by AppKit for the process lifetime.
    let (view, light, dark) = unsafe {
        (
            child.ns_view.cast::<NSView>().as_ref(),
            NSAppearanceNameAqua,
            NSAppearanceNameDarkAqua,
        )
    };
    let name = view
        .effectiveAppearance()
        .bestMatchFromAppearancesWithNames(&NSArray::from_slice(&[light, dark]))?;
    Some(if &*name == dark {
        WindowAppearance::Dark
    } else {
        WindowAppearance::Light
    })
}

#[cfg(windows)]
pub(super) fn current(_: &WindowContext) -> Option<WindowAppearance> {
    use windows::UI::ViewManagement::{UIColorType, UISettings};

    // Match GPUI's standalone Windows backend, including high contrast.
    let color = UISettings::new()
        .ok()?
        .GetColorValue(UIColorType::Foreground)
        .ok()?;
    let light_ink = 2 * u32::from(color.R) + 5 * u32::from(color.G) + u32::from(color.B) > 8 * 128;
    Some(if light_ink {
        WindowAppearance::Dark
    } else {
        WindowAppearance::Light
    })
}
