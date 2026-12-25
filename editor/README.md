# Console editors

Open the plug-in window in your host. The same parameters, defaults and
automation lanes work in the editor and in the host’s generic controls.
Try `cargo xtask package all ConsoleX3` to build one console.

![ConsoleX3 showing the colour of a test signal and the three-way Display control](ConsoleX3.png)

## Reading the meters

| Plug-ins | What to watch |
| --- | --- |
| ConsoleXChannel, ConsoleXPre, ConsoleXBuss | The left and right peaks move outwards from the middle of a 33-column strip. Each mark combines level, slew and spacing between zero crossings. The edge and middle rows fade at different speeds. Blue lingers longest. |
| ConsoleHChannel, ConsoleHPre, ConsoleHBuss, ConsoleX2Channel, ConsoleX2Pre, ConsoleX2Buss | The cursor writes one column at a time. Read peak height against the dB scale on the right. RMS affects dot size. Slew colours the peaks and the fastest changes turn white. Blue marks show the longest time between sign changes against the Hz scale on the left. Red rises from the bottom for high peaks. |
| ConsoleX3, ConsoleX3Mono | Turn **Display** from **Peak** through **Slew** to **Zero**. Peak shows level, Slew shows the steepest change and Zero shows long gaps between sign changes. Read dB on the left and Hz on the right. Repeated overs lift the clip marks. All three measurements keep shading the dark background as you turn the dial. |
| ConsoleR, ConsoleRMono | The original R editor has controls only. These two windows have no signal display. |

Slew measures the difference between successive samples. The Hz markings
give a sense of low-frequency content. A long gap between sign changes in a
mix can have many causes, so use those marks as a guide.

## Editing

- Hover over a control to see its full name and value in the header.
- Drag up or right to increase a knob. Drag the fader vertically or click its track.
  The wheel also changes the control under the pointer. Hold Shift for finer moves.
- Double-click or Alt/Option-click a control to restore its factory setting.
  Double-click the display area to clear its history.
- When your host forwards keystrokes, use Tab and Shift-Tab to move,
  the arrow keys to adjust, and Home to reset. Type a number in the
  displayed units and press Enter to apply it. Escape cancels entry.

The X3 Display dial and history belong to the open window. Reopening it
clears the graph and restores the initial Peak/Slew blend. Neither setting
changes the audio, presets or automation. The dark colour scheme is fixed.
The editors do not load upstream skins.

## Host support

The editors attach to a window supplied by the host. On macOS they use
Metal. Windows and Linux use GPUI’s wgpu renderer. On Linux use an X11
parent with CLAP timer support or a VST3 run loop. Software rendering on
Mesa llvmpipe needs EGL. If the host cannot open the editor, its generic
controls remain available.

See the [meter sources and calibration](../validation/PROVENANCE.md#console-displays-in-0100),
[host tests](../VALIDATION.md#0100) and the reusable
[airwindows-gpui bridge](../gpui/README.md).

## Embedding a desk in a GPUI scene

Keep one `Type` per surface and one `Console` per open desk on the UI thread.
Pass the original processor metadata, value reader and meter subscription
in `airwindows_panel::Panel`. If `Console::new(panel)` returns `None`, use
generic controls. `Canvas::dial(area, label, text, value, active)` draws the
same knob with a normalized value and your formatted readout. The parent
handles interaction for generic controls.

On each frame, draw the parent and desk into the same scene.

```rust
let mut canvas = Canvas::new(bounds, scale, atlas, fonts);
canvas.rect(bounds, 0x1b1f21);
console.paint(&mut canvas, area);
surface.draw(&canvas.finish());
```

Use parent logical units for `bounds` and `area`. The desk fits its natural
`size()` uniformly, centers itself and leaves any margins untouched.
Pass the same `area` to `console.event(&event, scale, area)`. Both calls
use the parent’s physical pixels per logical unit for `scale`. Forward
baseview cursor moves and releases even outside the desk. Button and wheel
events use the last pointer position. Route keys to the focused desk only.

Redraw after handled input, when the pointer leaves the desk to clear a
highlight, and when `console.refresh()` reports new values or meter data.
Call `console.cancel()` before switching effects or dropping a focused desk.
After events and cancellation, drain `console.edits()`, release any mutable
borrow of the editor, then deliver the edits in order to the host. The host
can call back synchronously.
