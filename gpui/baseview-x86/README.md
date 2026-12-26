# Baseview for 32-bit plug-in hosts

This is a private build of [RustAudio Baseview 0.4.2](https://github.com/RustAudio/baseview/tree/4fe59b368f50573127fa1285767208781bc03cdf)
for the i686 Linux and Windows targets. It is selected by
[airwindows-gpui](../Cargo.toml) on x86. The Cargo package inherits the
suite's build number and exposes the upstream library name `baseview`.
Its Rust 2021 edition, authors and dual MIT/Apache-2.0 license come from
Baseview. Both licenses are included here.

[Upstream sources](src/upstream) come from the crates.io archive
`baseview-0.4.2.crate`, SHA-256
`5d74c34d835411d7fcc30896cd37d28f0f6f11415ac116898546c6e019762a7d`.
The macOS and AppKit modules are omitted. The two edits are confined to
the native handle conversions.

- [X11](src/upstream/platform/x11/mod.rs) widens the Xlib window ID to
  `u64` before checked conversion to `u32`. On i686 a direct conversion
  returns `Infallible`, which the upstream error type cannot propagate.
- [Win32](src/upstream/wrappers/win32/window/handle.rs) casts window user
  data through `isize` to the pointer-sized integer in the binding.
  On i686 `SetWindowLongPtrW` maps to `SetWindowLongW` and accepts `i32`.

To audit, compare the upstream crate's `src` with `src/upstream` using
`diff -ru -x macos -x appkit -x appkit.rs`. Keep unrelated upstream
formatting intact. When a published Baseview release supports both
targets, test X11 and Windows child creation, resizing and reopening
in 32-bit hosts, then remove this package and select that release for
all platforms.
