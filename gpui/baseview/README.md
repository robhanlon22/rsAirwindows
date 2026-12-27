# Baseview for X11 and 32-bit Windows hosts

This is a private build of [RustAudio Baseview 0.4.2](https://github.com/RustAudio/baseview/tree/4fe59b368f50573127fa1285767208781bc03cdf)
for [airwindows-gpui](../Cargo.toml) on Linux and 32-bit Windows. The Cargo package inherits the
suite's build number and exposes the upstream library name `baseview`.
Its Rust 2021 edition, authors and dual MIT/Apache-2.0 license come from
Baseview. Both licenses are included here.

[Upstream sources](src/upstream) come from the crates.io archive
`baseview-0.4.2.crate`, SHA-256
`5d74c34d835411d7fcc30896cd37d28f0f6f11415ac116898546c6e019762a7d`.
The macOS and AppKit modules are omitted. The local platform fixes are listed below.

- [X11 teardown](src/upstream/platform/x11/window_thread.rs) joins the
  window thread after a startup failure and on close. Dropping the request
  sender also wakes a newly started loop. The host can unload the plug-in
  as soon as the close call returns.
- [X11 focus](src/upstream/platform/x11/event_loop.rs) follows the
  [X11 focus rules](https://xorg.freedesktop.org/archive/X11R7.7/doc/xproto/x11protocol.html)
  and checks the server's
  current focus when a normal pointer-path focus loss arrives. A child
  taking keyboard focus can receive this event just before FocusIn. Sending
  it to the editor would cancel the first drag. A genuine transfer away
  from the child, including a keyboard grab, still reaches the editor.
- [WindowContext](src/upstream/context.rs) makes its inner handle visible
  to this crate. The [X11 settings reader](src/lib.rs) borrows the same
  connection to follow the desktop theme without a second event loop.
- [X11](src/upstream/platform/x11/mod.rs) widens the Xlib window ID to
  `u64` before checked conversion to `u32`. On i686 a direct conversion
  returns `Infallible`, which the upstream error type cannot propagate.
  The Xlib window and GLX paths spell the native aliases explicitly for
  conversions that become identity operations on i686.
- [Win32](src/upstream/wrappers/win32/window/handle.rs) casts window user
  data through `isize` to the pointer-sized integer in the binding.
  On i686 `SetWindowLongPtrW` maps to `SetWindowLongW` and accepts `i32`.

The optional [OpenGL API](src/upstream/gl.rs) also documents the safety
requirements of its two context-switching functions for Clippy.

To audit, compare the upstream crate's `src` with `src/upstream` using
`diff -ru -x macos -x appkit -x appkit.rs`. Keep unrelated upstream
formatting intact. When a published Baseview release supports these
platforms, test X11 drag and blur plus child creation, resizing and reopening
in 32-bit hosts, then remove this package and select that release for
all platforms.
