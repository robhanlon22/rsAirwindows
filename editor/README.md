# Console editors

Thirteen console plug-ins have a custom editor called a desk. It groups
the controls by function and rearranges them as you resize the window.
The desk and your recording software’s parameter list use the same
controls, defaults, and automation lanes.

To try ConsoleX3, run `cargo xtask package all rsConsoleX3` from the
workspace root, [install one format](../INSTALL.txt), and open the
editor on a track.

<picture>
  <source media="(prefers-color-scheme: light)" srcset="ConsoleX3-light.png">
  <img alt="ConsoleX3 displaying an equal blend of peak and slew with Tape Drive at 6 dB" src="ConsoleX3.png">
</picture>

## Resize the desk

Drag an edge or corner of the editor in a host that supports resizing.
A [tall ConsoleX3](ConsoleX3-portrait.png) stacks the EQ bands from
high to low. A wide one puts
bass on the left and treble on the right, with the fader at the end of
the row. Each console has its own arrangements.

![The same ConsoleX3 in one row below a shallow meter](ConsoleX3-wide.png)

On **ConsoleX3** and **ConsoleX3Mono**, shrink either dimension below 170
host units to leave [just the meter](ConsoleX3-meter.png). Enlarge it again to restore the
controls. The meter retains as much recent history as fits. Resizing
finishes a drag without changing the value under the new pointer position.

## Reading the meters

Play a drum loop with a bass line through ConsoleX3. Drag **Display**
slowly from **Peak** to **Slew** to **Zero**. A loud note can have a
rounded attack, while a quieter click can produce a large change between
adjacent samples. That change is **slew**.

| Desk | How to read it |
| --- | --- |
| ConsoleX3 and ConsoleX3Mono | **Peak** shows level. **Slew** shows the sharpest change. **Zero** shows long gaps between sign changes. Read dB on the left and Hz on the right. Repeated overs raise the clip marks. All three measurements keep shading the background as you blend the views. |
| ConsoleH and ConsoleX2, each in Channel, Pre, and Buss | The cursor writes one column at a time. Read peaks on the right in dB. RMS level affects dot size. Slew colors the peaks and the fastest changes turn white on dark panels or charcoal on light ones. Blue marks track the longest gap between sign changes against the Hz scale on the left. Red rises from the bottom at high levels. |
| ConsoleXChannel, ConsoleXPre, and ConsoleXBuss | Left and right peaks spread from the center of a 33-column strip. Each mark combines level, slew, and spacing between zero crossings. The outer and middle rows fade at different speeds. Blue lingers longest. |
| ConsoleR and ConsoleRMono | These desks have controls only, like the original ConsoleR editor. |

Use the Hz markings as a guide to low-frequency content. In a mix,
several signals can combine to produce a long gap between sign changes.

The small squares show the activity of individual stages.

- On **X3**, the input and fader lamps read the signal before those
  controls. The threshold lamp shows gain reduction. **Tape Drive** gives
  the drive in dB. Its lamp follows the signal driving the tape stage,
  dims on silence or bypass, and turns red with a bar above it at full scale. Mute the
  fader to see what still reaches the tape stage.
- On **H** and **X2** Channel and Pre, the four dynamics lamps follow
  compression, gate, attack and release. H Channel’s pan light changes
  color with position. On both Buss desks the pan light marks clipping.
- On **X**, each Fire and Stone threshold has its own compressor or gate lamp.

**Display** affects only the open window. Reopening ConsoleX3 clears its
history and restores the initial Peak/Slew blend. Neither the blend nor
the history changes audio, presets, or automation. Switch the host window between [light](ConsoleX3-light.png) and [dark](ConsoleX3.png)
to change the plot and controls together. The sweep continues from the
same column. [Appearance detection](../gpui/README.md#appearance-and-focus)
depends on the platform.

## Editing

- Hover or tab to a control. At small sizes a larger readout appears on
  the opposite edge of the desk.
- Drag up or right to increase a knob or horizontal control. Drag the
  fader vertically or click its track. Scroll over a control to change
  it. Hold Shift for smaller moves.
- Double-click or Alt/Option-click a control to restore the default.
  Double-click the signal display to clear its history.
- If the host forwards keys, use Tab and Shift+Tab to move, the arrow keys
  to adjust, and Home to reset. For a parameter, type a value in the
  displayed units and press Enter to apply it. Escape cancels entry.

Type `-6` for a 6 dB cut on the fader, `-inf` to mute it, or `7.25k`
for 7,250 Hz on a frequency control. For **Exp / Comp**, negative
percentages expand, zero is dry and positive percentages compress.
Append `%` to enter the host percentage where available.

Gain is relative to the control’s unity setting. Band gains describe an
isolated band through all EQ passes. Times describe detector or smoothing
periods. Use the meter to check the result on your signal. A control
that shifts several crossovers at once still reads in percent.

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
same knob with a normalized value and your formatted readout. Use
`Canvas::dial_value_center(area)` to place a text field or menu at the
displayed value. The parent handles interaction for generic controls.

In the [draw callback](src/window.rs), import `gpui::PlatformWindow` to
draw the parent and desk into one scene. In this excerpt, `fonts` is a
mutable reference to `Type` and `atlas` is the surface’s atlas.

```rust
let colors = airwindows_editor::Palette::cobalt(surface.appearance());
let mut canvas = Canvas::new(bounds, scale, atlas, fonts, colors);
canvas.rect(bounds, colors.surface);
console.paint(&mut canvas, area);
surface.draw(&canvas.finish());
```

Use parent logical units for `bounds` and `area`. Use `size()` for a
preferred opening size. The controls reflow to fill `area`. Each axis
must be between 64 and 16,384 logical units.
Pass the same `area` to `console.event(&event, scale, area)`. Both calls
use the parent’s physical pixels per logical unit for `scale`. Forward
Baseview cursor moves and releases even outside the desk. Button and wheel
events use the last pointer position. Route keys to the focused desk only.
When Tab or Shift+Tab reaches the end of an embedded desk, `event`
returns `false` so the parent can continue through its own controls.

For pointer moves and exits, compare `console.pointer_state()` before and
after forwarding the event. A change needs a redraw even if the pointer
left the desk. Redraw for other handled input and when `console.refresh()`
returns true. Keep calling `refresh()` while another panel covers the desk
so the next paint shows current measurements.
Call `console.cancel()` before switching effects or dropping a focused desk.
Drain `console.edits()` after events, cancellation and any paint that
changes the desk’s size. A resize can end a gesture. Release any mutable
borrow of the editor, then deliver the edits in order to the host, which
can call back synchronously.
