//! Baseview's Win32 and X11 backends with focus and pointer-width fixes.
//! See the package README for the upstream revision and patch details.
#![cfg(any(target_os = "linux", all(windows, target_arch = "x86")))]

include!("upstream/lib.rs");

#[cfg(target_os = "linux")]
impl WindowContext {
    /// Read the screen's XSETTINGS property on the child's existing
    /// connection. The settings manager can disappear between replies.
    pub fn xsettings(&self) -> Option<Vec<u8>> {
        use x11rb::protocol::xproto::ConnectionExt as _;

        let conn = &self.inner.connection.conn;
        let screen = usize::from(conn.default_screen_index());
        let selection = conn
            .intern_atom(true, format!("_XSETTINGS_S{screen}").as_bytes())
            .ok()?;
        let property = conn.intern_atom(true, b"_XSETTINGS_SETTINGS").ok()?;
        let selection = selection.reply().ok()?.atom;
        let property = property.reply().ok()?.atom;
        if selection == 0 || property == 0 {
            return None;
        }
        let window = conn
            .get_selection_owner(selection)
            .ok()?
            .reply()
            .ok()?
            .owner;
        if window == 0 {
            return None;
        }
        // Limit each reply to 64 KiB. Never apply a partial settings list.
        let settings = conn
            .get_property(false, window, property, property, 0, 16384)
            .ok()?
            .reply()
            .ok()?;
        (settings.format == 8 && settings.bytes_after == 0).then_some(settings.value)
    }
}
