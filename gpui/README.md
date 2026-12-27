# airwindows-gpui

Embed a [GPUI](https://gpui.rs/) view in a window supplied by an audio
host. Baseview creates a child on AppKit, Win32, or X11. The host keeps
its application delegate, menus, and main event loop. This crate depends
on neither a plug-in SDK nor the Airwindows audio processors.

## Choose an entry point

| Use | When to choose it |
| --- | --- |
| [`Editor::attach`](src/lib.rs) | Render a `gpui::Render` view, handle primary mouse input and button navigation, and refresh on a timer. |
| [`Editor::attach_scene`](src/lib.rs) | Draw your own `gpui::Scene` and handle raw Baseview events, including keyboard input. The [console desks](../editor/README.md#embedding-a-desk-in-a-gpui-scene) use this path. |

Add `airwindows-gpui` as a path dependency or pin a Git revision of
rsAirwindows. Import its re-exports of `gpui`, `baseview`, and
`raw_window_handle` to match the types in the bridge.

## Attach a view

The [AppKit example](examples/embedded.rs) creates a parent, attaches a
view twice, and checks clicks, resizing, visibility, and teardown. Run
it on a logged-in Mac from the workspace root.

```sh
cargo run --locked -p airwindows-gpui --example embedded
```

The example’s `Probe` implements `gpui::Render`. In this excerpt,
`handle` borrows the parent and `build` and `size` share the test state.
The callbacks record timer ticks and the width AppKit accepted.

```rust
let editor = Editor::attach(
    handle,
    WindowSettings::new()
        .with_size(NativeSize::new(640, 360))
        .with_min_size(NativeSize::new(160, 90))
        .with_max_size(NativeSize::new(960, 540)),
    Duration::from_millis(20),
    move |_| Probe(build),
    |v, _| {
        v.0.ticks.fetch_add(1, Relaxed);
    },
    move |s| size.width.store(s.width as usize, Relaxed),
)?;
```

1. Create the editor on the host UI thread. Both entry points return a
   hidden child. Call `show()` after attachment. Keep the editor and
   parent alive for the entire session.
2. Read observations in the timer callback. Call `cx.notify()` when
   the view changes. For a scene, use the supplied `Surface` and its
   atlas with `gpui::PlatformWindow::draw`.
3. Request a size with `resize()`. Remember the accepted size from the
   callback, in AppKit points or Windows and X11 physical pixels.
   `hide()` suspends refresh while preserving the view.
4. Drop the editor on the host UI thread before releasing the parent or
   unloading the module. On X11, closing the child or failing to start it
   joins the child’s event thread.

## Appearance and focus

Read `window.appearance()` in a GPUI view or `surface.appearance()` in a
scene’s draw callback. Import `gpui::PlatformWindow` for the latter.
Pick a [palette](src/palette.rs) on each draw. For example,
`Palette::cobalt(surface.appearance())` returns the console colors.
Changing appearance requests a redraw even when the signal is on hold.

Embedded windows use the child view’s effective appearance on macOS,
the system foreground color on Windows, or `GTK_THEME` and the screen’s
XSETTINGS on X11. If the host provides no preference, the editor starts
dark and keeps the last appearance it could read.

In an attached GPUI view, include buttons in the tab order and draw
a visible focus indicator. If the host sends keys, Tab and Shift+Tab
move focus. Enter and Space activate the focused button. Escape clears
focus. A scene handler receives raw key events and manages its own focus.

## Ownership

Keep host pointers out of closures sent to X11’s event thread. The
adapter owns automation, parameters, and transport. Pass observations
through a thread-safe snapshot or queue. Keep blocking work and detached
tasks out of the child loop.

Embedded views support clicks, double-clicks, drag, modifiers, and the
wheel. System dialogs, clipboard, menus, and application commands stay
with the host.

## Rendering and teardown

Linux and 32-bit Windows use the [in-tree Baseview build](baseview/).
It preserves the first drag across X11 focus transfers and fixes two
pointer-width assumptions on x86. Other targets use crates.io.

On macOS the child owns its Metal layer. AppKit sizes the child, so
the [renderer](src/surface.rs) avoids applying a parent resize twice.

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

On Linux, run the [X11 test](tests/x11.rs) with a virtual display.
It checks pixels, ticks, hide and show, resize, and shutdown.

```sh
xvfb-run -a cargo test --locked -p airwindows-gpui --test x11 -- --ignored
```

The embedded platform adapts the [rsMeter](https://github.com/robhanlon22/rsMeter)
host. See the [MIT license](LICENSE).
