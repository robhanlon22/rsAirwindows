# airwindows-gpui

An embedded [GPUI](https://gpui.rs/) window for Rust audio plug-ins. This crate
has no Airwindows DSP, plug-in SDK or product UI dependencies. It uses Baseview
for AppKit, Win32 and X11 children, Metal on macOS and wgpu elsewhere. The DAW
keeps its application delegate, menus and main event loop.

## Use

Add `airwindows-gpui` as a path dependency or pin a Git revision of this repository.
The crate re-exports its versions of `gpui`, `baseview` and `raw_window_handle`.
Linux and 32-bit Windows use the [in-tree Baseview build](baseview/). It
preserves the first drag across X11 focus transfers and corrects two
pointer-width assumptions on x86. Other targets use crates.io.

```rust
use airwindows_gpui::{Editor, baseview::{WindowSettings, dpi::NativeSize}};
use std::time::Duration;

let settings = WindowSettings::new()
    .with_size(NativeSize::new(800, 400))
    .with_min_size(NativeSize::new(400, 200));
let editor = Editor::attach(
    parent,
    settings,
    Duration::from_millis(33),
    move |_| Monitor::new(reader),
    Monitor::tick,
    move |accepted| state.remember_size(accepted),
)?;
editor.show();
```

`Monitor` implements `gpui::Render`. Its `tick(&mut self, cx: &mut Context<'_, Self>)`
reads new observations and calls `cx.notify()` when the view changes. The
[AppKit example](examples/embedded.rs) is a complete host and view.
Run it on macOS with `cargo run --locked -p airwindows-gpui --example embedded`.
On Linux, `xvfb-run -a cargo test --locked -p airwindows-gpui --test x11 -- --ignored`
checks actual pixels, timer ticks, hide/show, resize and teardown.

Use `Editor::attach_scene` for a custom drawing loop with raw Baseview events.
The supplied `Surface` implements `gpui::PlatformWindow`. Use its atlas and
`draw` method for a GPUI scene. Both entry points start hidden and share the
same renderer, scaling, visibility and timer handling.

On X11 the bridge uses GPUI’s default hardware selection. With Mesa’s
llvmpipe software driver it uses EGL/OpenGL, since software Vulkan can
report a successful draw while leaving the child black. This fallback
needs a working EGL driver. It does not change the host’s environment.

On Windows, the bridge tries Vulkan and then Direct3D 12, including
software adapters. It skips the OpenGL probe because wgpu’s WGL window
procedure and worker thread can outlive the plug-in DLL. These choices
apply only to the child editor.

On Windows and Linux the child has a private GPU queue. When an editor
evicts tiles (for example after resizing text), the UI thread gives
previous work up to 16 ms to finish before clearing the cache. This
keeps GPUI’s reclaim worker from running after the host unloads the
plug-in. Ordinary draws and the audio thread do not wait for eviction.

## Ownership

- Create, resize, show, hide and drop the editor on the host UI thread. Keep
  the native parent alive until the editor is dropped. Sizes are AppKit
  points or physical pixels on Windows and X11.
- The host adapter handles automation, parameters and audio transport. X11
  runs the child on a separate thread. Keep host pointers out of closures
  sent to it. Poll a thread-safe snapshot or queue from the editor timer.
- Embedded views support primary mouse clicks, drag, modifiers, wheel and
  double-click. Use the scene entry point for raw keyboard and other input.
  System dialogs, clipboard, menus and application commands are unavailable.
  UI tasks run on the child event loop. Avoid blocking work and detached tasks.

The embedded platform was adapted from the [rsMeter](https://github.com/robhanlon22/rsMeter)
host. See [LICENSE](LICENSE).
