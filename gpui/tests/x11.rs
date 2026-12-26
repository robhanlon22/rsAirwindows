//! Exercise real child windows and presentation under an isolated X server.
#![cfg(target_os = "linux")]

use airwindows_gpui::Editor;
use anyhow::{Result, ensure};
use baseview::{WindowSettings, dpi::NativeSize};
use gpui::{Context, IntoElement, Render, Styled, Window, div, rgb};
use raw_window_handle::{WindowHandle, XlibWindowHandle};
use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering::Relaxed},
    },
    thread,
    time::{Duration, Instant},
};
use x11rb::{
    COPY_DEPTH_FROM_PARENT,
    connection::Connection,
    protocol::xproto::{ConnectionExt, CreateWindowAux, ImageFormat, MapState, WindowClass},
};

struct Probe(Arc<AtomicUsize>);

impl Render for Probe {
    fn render(&mut self, _: &mut Window, _: &mut Context<'_, Self>) -> impl IntoElement {
        div().size_full().bg(rgb(0xff8000))
    }
}

fn wait_for(label: &str, ready: impl Fn() -> Result<bool>) -> Result<()> {
    let start = Instant::now();
    while !ready()? {
        ensure!(
            start.elapsed() < Duration::from_secs(5),
            "timeout waiting for {label}"
        );
        thread::sleep(Duration::from_millis(20));
    }
    Ok(())
}

#[test]
#[ignore = "run with xvfb-run on a 24-bit TrueColor display"]
fn x11_child_presents_ticks_hides_resizes_and_reopens() -> Result<()> {
    let (host, screen) = x11rb::connect(None)?;
    let parent = host.generate_id()?;
    host.create_window(
        COPY_DEPTH_FROM_PARENT,
        parent,
        host.setup().roots[screen].root,
        0,
        0,
        640,
        360,
        0,
        WindowClass::INPUT_OUTPUT,
        0,
        &CreateWindowAux::default().background_pixel(0),
    )?
    .check()?;
    host.map_window(parent)?.check()?;
    #[cfg(target_pointer_width = "32")]
    let raw = XlibWindowHandle::new(parent);
    #[cfg(target_pointer_width = "64")]
    let raw = XlibWindowHandle::new(u64::from(parent));
    // SAFETY: The test host retains the X11 parent until both editors have closed.
    let handle = unsafe { WindowHandle::borrow_raw(raw.into()) };
    for width in [320_u32, 480] {
        let ticks = Arc::new(AtomicUsize::new(0));
        let view = Arc::clone(&ticks);
        let editor = Editor::attach(
            handle,
            WindowSettings::new().with_size(NativeSize::new(640, 360)),
            Duration::from_millis(20),
            move |_| Probe(view),
            |v, _| {
                v.0.fetch_add(1, Relaxed);
            },
            |_| {},
        )?;
        ensure!(editor.show());
        let children = host.query_tree(parent)?.reply()?.children;
        let [child] = children[..] else {
            anyhow::bail!("expected exactly one GPUI child")
        };
        let mapped = || {
            Ok::<_, anyhow::Error>(
                host.get_window_attributes(child)?.reply()?.map_state == MapState::VIEWABLE,
            )
        };
        // A successful swap is insufficient. A software Vulkan driver can
        // accept every frame and leave the child solid black.
        let painted = || {
            if !mapped()? {
                return Ok(false);
            }
            let pixel = host
                .get_image(ImageFormat::Z_PIXMAP, child, 40, 40, 1, 1, u32::MAX)?
                .reply()?;
            Ok(matches!(
                pixel.data.as_slice(),
                [0..=5, 120..=136, 250..=255, _]
            ))
        };
        wait_for("first frame", painted)?;
        wait_for("timer", || Ok(ticks.load(Relaxed) >= 2))?;
        ensure!(editor.resize(NativeSize::new(width, 180)));
        wait_for("resize", || {
            let size = host.get_geometry(child)?.reply()?;
            Ok(u32::from(size.width) == width && size.height == 180)
        })?;
        wait_for("resized frame", painted)?;
        ensure!(editor.hide());
        wait_for("hide", || Ok(!mapped()?))?;
        let before = ticks.load(Relaxed);
        thread::sleep(Duration::from_millis(80));
        ensure!(ticks.load(Relaxed) == before);
        ensure!(editor.show());
        wait_for("reshown frame", painted)?;
        wait_for("resume", || Ok(ticks.load(Relaxed) > before))?;
        drop(editor);
        wait_for("detach", || {
            Ok(host.query_tree(parent)?.reply()?.children.is_empty())
        })?;
        ensure!(Arc::strong_count(&ticks) == 1, "render entity retained");
    }
    host.destroy_window(parent)?.check()?;
    Ok(())
}

struct Idle;

impl baseview::WindowHandler for Idle {
    fn draw(&self) -> Result<(), baseview::HandlerError> {
        Ok(())
    }
    fn resized(&self, _: baseview::WindowSize) -> Result<(), baseview::HandlerError> {
        Ok(())
    }
    fn on_event(&self, _: baseview::Event) -> baseview::EventStatus {
        baseview::EventStatus::Ignored
    }
}

// Keep the X11 thread inside a thread-local destructor after the last window
// and channel have gone away. Unloading a plug-in at this point is unsafe.
struct Teardown {
    started: std::sync::mpsc::Sender<()>,
    release: std::sync::mpsc::Receiver<()>,
}

const TIMEOUT: Duration = Duration::from_secs(5);

impl Drop for Teardown {
    fn drop(&mut self) {
        let _ = self.started.send(());
        let _ = self.release.recv_timeout(TIMEOUT);
    }
}

thread_local! {
    static TEARDOWN: std::cell::Cell<Option<Teardown>> = const { std::cell::Cell::new(None) };
}

#[test]
#[ignore = "run with xvfb-run on a 24-bit TrueColor display"]
fn x11_close_and_failed_startup_wait_for_thread_teardown() -> Result<()> {
    use std::sync::mpsc::{RecvTimeoutError, channel};

    for fail in [true, false] {
        let (started, teardown) = channel();
        let (resume, release) = channel();
        let (returned, finished) = channel();
        let host = thread::spawn(move || {
            let window = baseview::Window::create(WindowSettings::new(), move |_| {
                TEARDOWN.set(Some(Teardown { started, release }));
                if fail {
                    return Err(std::io::Error::other("intentional startup error").into());
                }
                Ok(Idle)
            });
            let failed = window.is_err();
            // Close immediately. The host need never show a new child.
            drop(window);
            let _ = returned.send(failed);
        });
        teardown.recv_timeout(TIMEOUT)?;
        let early = finished.recv_timeout(Duration::from_millis(50));
        resume.send(())?;
        ensure!(
            early == Err(RecvTimeoutError::Timeout),
            "host returned during teardown (startup error = {fail})"
        );
        ensure!(finished.recv_timeout(TIMEOUT)? == fail);
        host.join().map_err(|_| anyhow::anyhow!("host panicked"))?;
    }
    Ok(())
}
