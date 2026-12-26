//! A plain X11 parent. This also runs under Xvfb with a software Vulkan device.
#[path = "gesture.rs"]
mod gesture;
use anyhow::{Result, ensure};
use std::{
    ffi::c_void,
    thread,
    time::{Duration, Instant},
};
use x11rb::{
    COPY_DEPTH_FROM_PARENT,
    connection::Connection,
    protocol::xproto::{
        ConfigureWindowAux, ConnectionExt, CreateWindowAux, ImageFormat, MapState, WindowClass,
    },
    rust_connection::RustConnection,
};

/// A validation parent owned by the test thread. Keep it live until the child detaches.
pub struct Window {
    connection: RustConnection,
    id: u32,
    size: (u16, u16),
}

impl Window {
    /// Parent handle type passed to VST3.
    pub const PLATFORM: vst3::Steinberg::FIDString = vst3::Steinberg::kPlatformTypeX11EmbedWindowID;

    /// Open a native parent of the expected size on the GUI thread.
    ///
    /// # Errors
    /// Returns an error for empty bounds or a failed window server request.
    pub fn new(width: u16, height: u16) -> Result<Self> {
        ensure!(width > 0 && height > 0, "empty test window");
        let (connection, screen) = x11rb::connect(None)?;
        let screen = &connection.setup().roots[screen];
        let id = connection.generate_id()?;
        connection
            .create_window(
                COPY_DEPTH_FROM_PARENT,
                id,
                screen.root,
                0,
                0,
                width,
                height,
                0,
                WindowClass::INPUT_OUTPUT,
                screen.root_visual,
                &CreateWindowAux::new(),
            )?
            .check()?;
        connection.map_window(id)?.check()?;
        Ok(Self {
            connection,
            id,
            size: (width, height),
        })
    }

    /// Return the native handle while this parent is alive.
    pub fn ptr(&self) -> *mut c_void {
        self.id as usize as *mut c_void
    }

    /// Borrow the parent handle for CLAP attachment.
    pub fn clap(&self) -> clack_extensions::gui::Window<'static, '_> {
        let id = self.id;
        #[cfg(target_pointer_width = "64")]
        let id = u64::from(id);
        clack_extensions::gui::Window::from_x11_handle(id)
    }

    /// Match a child size change and wait for the new content to paint.
    ///
    /// # Errors
    /// Fails if the requested size is invalid or the child does not follow it.
    pub fn resize_and_verify(&mut self, width: u16, height: u16) -> Result<()> {
        ensure!(width > 0 && height > 0, "empty test window");
        self.connection
            .configure_window(
                self.id,
                &ConfigureWindowAux::new()
                    .width(u32::from(width))
                    .height(u32::from(height)),
            )?
            .check()?;
        self.size = (width, height);
        self.verify_child()
    }

    /// Check that a visible editor fills the parent.
    ///
    /// # Errors
    /// Fails on missing, invisible or incorrectly sized content.
    pub fn verify_child(&self) -> Result<()> {
        let deadline = Instant::now() + Duration::from_secs(10);
        let c = &self.connection;
        let mut brightest = None;
        loop {
            let children = c.query_tree(self.id)?.reply()?.children;
            if let [child] = children[..]
                && c.get_window_attributes(child)?.reply()?.map_state == MapState::VIEWABLE
            {
                // The child runs on a dedicated X11 thread. A ConfigureNotify
                // from another connection may arrive after the parent resize.
                let geo = c.get_geometry(child)?.reply()?;
                if (geo.width, geo.height) != self.size {
                    ensure!(
                        Instant::now() < deadline,
                        "unexpected child geometry {geo:?}"
                    );
                    thread::sleep(Duration::from_millis(16));
                    continue;
                }
                // Wait for actual GPUI painting on the X11 event thread. A mapped
                // window with no scan lines or header text is not sufficient.
                let image = c
                    .get_image(
                        ImageFormat::Z_PIXMAP,
                        child,
                        0,
                        0,
                        geo.width,
                        geo.height.min(100),
                        u32::MAX,
                    )?
                    .reply()?;
                brightest = image
                    .data
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .filter_map(|p| p[..3].iter().min().copied())
                    .max();
                if brightest.is_some_and(|v| v > 190) {
                    return Ok(());
                }
            }
            ensure!(
                Instant::now() < deadline,
                "X11 editor did not paint, children {children:?}, brightest gray {brightest:?}"
            );
            thread::sleep(Duration::from_millis(50));
        }
    }

    /// Read the product-specific region (x, y, width, height) from the X11 child.
    ///
    /// # Errors
    /// Returns a geometry, attachment or X11 readback error.
    pub fn plot(&self, rect: (i16, i16, u16, u16)) -> Result<Vec<u8>> {
        let (x, y, width, height) = rect;
        ensure!(
            x >= 0
                && y >= 0
                && width > 0
                && height > 0
                && x as u16 <= self.size.0
                && width <= self.size.0 - x as u16
                && y as u16 <= self.size.1
                && height <= self.size.1 - y as u16,
            "plot exceeds editor"
        );
        let children = self.connection.query_tree(self.id)?.reply()?.children;
        ensure!(children.len() == 1, "expected one X11 editor");
        let image = self
            .connection
            .get_image(
                ImageFormat::Z_PIXMAP,
                children[0],
                rect.0,
                rect.1,
                rect.2,
                rect.3,
                u32::MAX,
            )?
            .reply()?;
        Ok(image.data)
    }

    /// Wait until the selected pixels change after rendering audio.
    ///
    /// # Errors
    /// Fails on an X11 readback error or a static image at the deadline.
    pub fn verify_update(&self, rect: (i16, i16, u16, u16), before: &[u8]) -> Result<()> {
        let deadline = Instant::now() + Duration::from_secs(5);
        while self.plot(rect)? == before {
            ensure!(
                Instant::now() < deadline,
                "X11 editor did not update after processing"
            );
            thread::sleep(Duration::from_millis(33));
        }
        Ok(())
    }

    /// Wait for the plug-in to release the window.
    ///
    /// # Errors
    /// Fails on an orphaned child or a failed server query.
    pub fn detached(&self) -> Result<()> {
        let deadline = Instant::now() + Duration::from_secs(5);
        while !self
            .connection
            .query_tree(self.id)?
            .reply()?
            .children
            .is_empty()
        {
            ensure!(Instant::now() < deadline, "orphaned X11 editor");
            thread::sleep(Duration::from_millis(20));
        }
        Ok(())
    }
}
