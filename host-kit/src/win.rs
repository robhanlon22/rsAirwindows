//! A native Win32 test parent with a message pump, independent of a DAW.
use anyhow::{Result, ensure};
use std::{
    ffi::c_void,
    ptr::{null, null_mut},
    thread,
    time::{Duration, Instant},
};
use windows_sys::{
    Win32::{
        Foundation::{HWND, RECT},
        UI::WindowsAndMessaging::{
            CreateWindowExW, DestroyWindow, DispatchMessageW, GW_CHILD, GetClientRect, GetWindow,
            IsWindowVisible, MSG, MoveWindow, PM_REMOVE, PeekMessageW, TranslateMessage,
            WS_CLIPCHILDREN, WS_POPUP, WS_VISIBLE,
        },
    },
    core::w,
};

/// Check that a trusted module is mapped while live and gone after release.
/// The host must use a distinct filename per format and load one at a time.
/// This inspects the current process without loading another DLL.
///
/// # Errors
/// Fails on a missing filename, an unexpected mapping, or a failed probe.
pub fn verify_mapping(path: &std::path::Path, expected_loaded: bool) -> Result<()> {
    use libloading::os::windows::Library;
    use std::error::Error;
    use windows_sys::Win32::Foundation::ERROR_MOD_NOT_FOUND;

    let name = path
        .file_name()
        .ok_or_else(|| anyhow::anyhow!("missing DLL filename"))?;
    let loaded = match Library::open_already_loaded(name) {
        Ok(_) => true,
        Err(error)
            if error
                .source()
                .and_then(|cause| cause.downcast_ref::<std::io::Error>())
                .and_then(std::io::Error::raw_os_error)
                .is_some_and(|code| code.cast_unsigned() == ERROR_MOD_NOT_FOUND) =>
        {
            false
        }
        Err(error) => return Err(error.into()),
    };
    ensure!(
        loaded == expected_loaded,
        "expected {} to be {}, but it was {}",
        path.display(),
        if expected_loaded {
            "loaded"
        } else {
            "unloaded"
        },
        if loaded { "loaded" } else { "unloaded" }
    );
    Ok(())
}

#[test]
fn probe_distinguishes_present_absent_and_invalid_names() {
    use std::path::Path;
    for (name, loaded) in [("kernel32.dll", true), ("rsMissingProbe.clap", false)] {
        assert!(verify_mapping(Path::new(name), loaded).is_ok());
        assert!(verify_mapping(Path::new(name), !loaded).is_err());
    }
    assert!(verify_mapping(Path::new("/"), false).is_err());
}

/// A validation parent owned by the test thread. Keep it live until the child detaches.
pub struct Window(HWND, (i32, i32));

impl Window {
    /// Parent handle type passed to VST3.
    pub const PLATFORM: vst3::Steinberg::FIDString = vst3::Steinberg::kPlatformTypeHWND;

    /// Open a native parent of the expected size on the GUI thread.
    ///
    /// # Errors
    /// Returns an error for empty bounds or a failed window server request.
    pub fn new(width: u16, height: u16) -> Result<Self> {
        ensure!(width > 0 && height > 0, "empty test window");
        // SAFETY: The built-in static class needs no registration. Its title
        // and class are NUL-terminated strings. Drop closes it on this thread.
        let handle = unsafe {
            CreateWindowExW(
                0,
                w!("STATIC"),
                w!("Editor verification"),
                WS_VISIBLE | WS_POPUP | WS_CLIPCHILDREN,
                0,
                0,
                i32::from(width),
                i32::from(height),
                null_mut(),
                null_mut(),
                null_mut(),
                null(),
            )
        };
        ensure!(
            !handle.is_null(),
            "creating host window: {}",
            std::io::Error::last_os_error()
        );
        Ok(Self(handle, (i32::from(width), i32::from(height))))
    }

    /// Return the native handle while this parent is alive.
    pub fn ptr(&self) -> *mut c_void {
        self.0
    }

    /// Borrow the parent handle for CLAP attachment.
    pub fn clap(&self) -> clack_extensions::gui::Window<'static, '_> {
        // SAFETY: The test owns the HWND until after CLAP editor destruction.
        unsafe { clack_extensions::gui::Window::from_win32_hwnd(self.0) }
    }

    /// Match a child size change and wait for the resized client.
    ///
    /// # Errors
    /// Fails for empty bounds, a Win32 error or incorrect child dimensions.
    pub fn resize_and_verify(&mut self, width: u16, height: u16) -> Result<()> {
        ensure!(width > 0 && height > 0, "empty test window");
        let size = (i32::from(width), i32::from(height));
        ensure!(
            // SAFETY: This test owns the live borderless window on this thread.
            unsafe { MoveWindow(self.0, 0, 0, size.0, size.1, 1) } != 0,
            "resizing host window: {}",
            std::io::Error::last_os_error()
        );
        self.1 = size;
        self.verify_child()
    }

    /// Check that a visible editor fills the parent.
    ///
    /// # Errors
    /// Fails on missing, invisible or incorrectly sized content.
    pub fn verify_child(&self) -> Result<()> {
        self.wait_for_child(true)
    }

    /// Wait for the plug-in to release the window.
    ///
    /// # Errors
    /// Fails on an orphaned child or a failed server query.
    pub fn detached(&self) -> Result<()> {
        self.wait_for_child(false)
    }

    fn wait_for_child(&self, attached: bool) -> Result<()> {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            // SAFETY: Dispatch only messages from this test thread's queue. The
            // parent remains live and GetClientRect writes one RECT on success.
            unsafe {
                let mut msg = MSG::default();
                while PeekMessageW(&raw mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                    TranslateMessage(&raw const msg);
                    DispatchMessageW(&raw const msg);
                }
                let child = GetWindow(self.0, GW_CHILD);
                if child.is_null() && !attached {
                    return Ok(());
                }
                if !child.is_null() && attached && IsWindowVisible(child) != 0 {
                    let mut rect = RECT::default();
                    ensure!(GetClientRect(child, &raw mut rect) != 0);
                    if (rect.right, rect.bottom) == self.1 {
                        return Ok(());
                    }
                }
            }
            ensure!(
                Instant::now() < deadline,
                "unexpected Win32 editor state, expected attached={attached}"
            );
            thread::sleep(Duration::from_millis(16));
        }
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        // SAFETY: This is the same thread that created and owns the host window.
        unsafe {
            DestroyWindow(self.0);
        }
    }
}
