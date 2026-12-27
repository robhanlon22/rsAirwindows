//! Initial AUv2 editor sizing in AppKit points.
use objc2_app_kit::NSScreen;
use objc2_foundation::{MainThreadMarker, NSSize};

/// Choose the first frame of a Cocoa editor on the host's current screen.
///
/// A fresh editor takes the host's preferred shape, or the product's natural
/// shape if the host has no preference. A saved size takes priority. Apply
/// product-specific minima and maxima to the result. Do not use this on live
/// resize events: the host is in control once the view is attached.
#[must_use]
pub fn opening_size(
    main: MainThreadMarker,
    natural: NSSize,
    preferred: NSSize,
    saved: Option<NSSize>,
) -> NSSize {
    let available = NSScreen::mainScreen(main).map(|screen| screen.visibleFrame().size);
    fit(natural, preferred, saved, available)
}

fn valid(size: &NSSize) -> bool {
    [size.width, size.height]
        .into_iter()
        .all(|n| n.is_finite() && n > 0.)
}

fn fit(
    natural: NSSize,
    preferred: NSSize,
    saved: Option<NSSize>,
    available: Option<NSSize>,
) -> NSSize {
    let saved = saved.filter(valid);
    let requested = saved
        .or_else(|| Some(preferred).filter(valid))
        .unwrap_or(natural);
    let Some(screen) = available.filter(valid) else {
        return requested;
    };
    // Leave some of the session visible on first use. Preserve a deliberate
    // resize on recall unless it would run off the current display.
    let bounds = if saved.is_some() {
        NSSize::new(screen.width, (screen.height - 48.).max(1.))
    } else {
        NSSize::new(screen.width * 0.75, screen.height * 0.75)
    };
    let scale = (bounds.width / requested.width)
        .min(bounds.height / requested.height)
        .min(1.);
    NSSize::new(
        (requested.width * scale).floor(),
        (requested.height * scale).floor(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_first_opening_in_points_without_forcing_a_standard_aspect() {
        let natural = NSSize::new(1200., 750.);
        let screen = Some(NSSize::new(1280., 720.));
        for hint in [
            NSSize::ZERO,
            NSSize::new(f64::NAN, 750.),
            NSSize::new(800., 0.),
        ] {
            assert_eq!(fit(natural, hint, None, screen), NSSize::new(864., 540.));
        }
        let strip = NSSize::new(160., 500.);
        assert_eq!(fit(natural, strip, None, screen), strip);
        assert_eq!(
            fit(natural, NSSize::new(1600., 400.), None, screen),
            NSSize::new(960., 240.)
        );
        assert_eq!(fit(natural, NSSize::ZERO, None, None), natural);
        assert_eq!(
            fit(natural, NSSize::ZERO, None, Some(NSSize::new(1920., 1080.))),
            natural
        );
    }

    #[test]
    fn keep_a_remembered_resize_on_reopen_and_refit_on_a_smaller_screen() {
        let saved = NSSize::new(1152., 648.);
        let natural = NSSize::new(1280., 720.);
        let screen = Some(NSSize::new(1280., 720.));
        assert_eq!(fit(natural, NSSize::ZERO, Some(saved), screen), saved);
        assert_eq!(
            fit(natural, natural, Some(NSSize::new(1920., 1080.)), screen),
            NSSize::new(1194., 672.)
        );
    }
}
