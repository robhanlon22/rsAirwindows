use airwindows_host_kit::Window;
use anyhow::{Context, Result, ensure};
use objc2_core_audio_kit::AUViewController;
use objc2_foundation::{NSDate, NSRunLoop, NSSize};

pub(super) fn check(
    window: &Window,
    controller: &AUViewController,
    early: bool,
    console: bool,
) -> Result<()> {
    if !early {
        window.set_controller(Some(controller));
    }
    let parent = controller.view();
    let verify = || -> Result<()> {
        if console {
            window.verify(&parent)?;
        } else {
            NSRunLoop::currentRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.1));
            let view = parent
                .subviews()
                .firstObject()
                .context("missing standard view")?;
            ensure!(view.window().is_some() && !view.isHidden());
            ensure!(
                view.frame() == parent.bounds(),
                "standard view {:?} in {:?}",
                view.frame(),
                parent.bounds()
            );
        }
        Ok(())
    };
    verify()?;
    let sizes: &[_] = if console {
        &[(1120., 245.), (640., 150.), (320., 720.)]
    } else {
        &[(720., 420.)]
    };
    for &(w, h) in sizes {
        let size = NSSize::new(w, h);
        controller.setPreferredContentSize(size);
        window.resize(size.width, size.height);
        verify()?;
        ensure!(
            parent.bounds().size == size,
            "resize left {:?} bounds",
            parent.bounds()
        );
    }
    window.set_controller(None);
    ensure!(parent.subviews().is_empty(), "orphaned editor");
    window.set_controller(Some(controller));
    verify()?;
    window.set_controller(None);
    ensure!(parent.subviews().is_empty());
    Ok(())
}
