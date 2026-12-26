# Console editors

Thirteen rsAirwindows plug-ins have resizable desks. Try
`cargo xtask package all rsConsoleX3` from the workspace root,
[install one format](../INSTALL.txt), and open the editor on a track.
The host’s parameter list and the desk use the same controls, defaults,
and automation lanes.

![ConsoleX3 displaying a blend of peak and slew with the Display dial at 50% slew](ConsoleX3.png)

## Reading the meters

Play a drum loop with a bass line through ConsoleX3. Turn **Display**
slowly from **Peak** to **Slew** to **Zero**. A loud note can have a
rounded attack, while a quieter click can produce a large change between
adjacent samples. That change is **slew**.

| Desk | How to read it |
| --- | --- |
| ConsoleX3 and ConsoleX3Mono | **Peak** shows level. **Slew** shows the sharpest change. **Zero** shows long gaps between sign changes. Read dB on the left and Hz on the right. Repeated overs raise the clip marks. All three measurements keep shading the dark background as you blend the views. |
| ConsoleH and ConsoleX2, each in Channel, Pre, and Buss | The cursor writes one column at a time. Read peaks on the right in dB. RMS level affects dot size. Slew colors the peaks and the fastest changes turn white. Blue marks track the longest gap between sign changes against the Hz scale on the left. Red rises from the bottom at high levels. |
| ConsoleXChannel, ConsoleXPre, and ConsoleXBuss | Left and right peaks spread from the center of a 33-column strip. Each mark combines level, slew, and spacing between zero crossings. The outer and middle rows fade at different speeds. Blue lingers longest. |
| ConsoleR and ConsoleRMono | These desks have controls only, like the original ConsoleR editor. |

Use the Hz markings as a guide to low-frequency content. In a mix,
several signals can combine to produce a long gap between sign changes.

**Display** affects only the open window. Reopening ConsoleX3 clears its
history and restores the initial Peak/Slew blend. Neither the blend nor
the history changes audio, presets, or automation. Meter colors stay dark
and the editors do not load upstream skins.

## Editing

- Hover over a control to see its full name and value in the header.
- Drag up or right to increase a knob. Drag the fader vertically or click
  its track. Scroll over a control to change it. Hold Shift for smaller moves.
- Double-click or Alt/Option-click a control to restore the default.
  Double-click the signal display to clear its history.
- If the host forwards keys, use Tab and Shift+Tab to move, the arrow keys
  to adjust, and Home to reset. For a parameter, type a value in the
  displayed units and press Enter to apply it. Escape cancels entry.

## Host support

The host supplies a parent window. macOS uses Metal. Windows tries Vulkan
and then Direct3D 12. Linux needs an X11 parent and the format-specific
support below. Mesa llvmpipe also needs EGL. If a host cannot embed a
desk, use its generic controls.

| Linux format | Host requirement |
| --- | --- |
| [CLAP](../clap/src/gui.rs) | Timer support |
| [VST3](../vst3/src/view.rs) | A run loop for the editor timer |
| [LV2](../lv2/src/ui.rs) | Access to the running instance |

See the [meter sources and calibration](../validation/PROVENANCE.md#console-displays-in-0100),
[host tests](../VALIDATION.md#0100), and
[GPUI window bridge](../gpui/README.md).

## Embedding a desk in a GPUI scene

Keep one `Type` per surface and one `Console` per open desk on the UI thread.
Pass the original processor metadata, value reader and meter subscription
in `airwindows_panel::Panel`. If `Console::new(panel)` returns `None`, use
generic controls. `Canvas::dial(area, label, text, value, active)` draws the
same knob with a normalized value and your formatted readout. The parent
handles interaction for generic controls.

In the [draw callback](src/window.rs), import `gpui::PlatformWindow` to
draw the parent and desk into one scene. In this excerpt, `fonts` is a
mutable reference to `Type` and `atlas` is the surface’s atlas.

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
Baseview cursor moves and releases even outside the desk. Button and wheel
events use the last pointer position. Route keys to the focused desk only.

Redraw after handled input, when the pointer leaves the desk to clear a
highlight, and when `console.refresh()` reports new values or meter data.
Call `console.cancel()` before switching effects or dropping a focused desk.
After events and cancellation, drain `console.edits()`, release any mutable
borrow of the editor, then deliver the edits in order to the host. The host
can call back synchronously.
