# Airwindows processors for Rust

Link the full catalog or select individual processors. The library requires
Rust 1.101.0 or newer and uses the same source files as the native plug-ins.
It needs no host, plug-in SDK or installed bundles.

For a sibling checkout, add this to your application's `Cargo.toml`.

```toml
[dependencies.airwindows-processors]
path = "../rsAirwindows/processors"
default-features = false
features = ["to_tape6", "purest_drive"]
```

Omit the last two lines for all processors. Feature names match the directories
under [plugins](../plugins). `entries()` lists the linked subset in catalog
order. `find` accepts an exact name such as `ToTape6` or `rsToTape6`.

```rust
use airwindows_processors::{Controls, Mode, find};

fn render() -> Result<(), Box<dyn std::error::Error>> {
    let tape = find("ToTape6").ok_or("ToTape6 is not linked")?;
    let delay = tape.latency_frames(48_000., Mode::Seeded(42))? as usize;
    let mut processor = tape.prepare(48_000., Mode::Seeded(42))?;
    let mut left = [0.2; 128];
    let mut right = [-0.3; 128];
    let knobs = [0.5, 0.5, 0.5, 0.4, 0.5, 1.];
    processor.process(Controls::Shared(&knobs), &mut left, &mut right)?;
    assert_eq!(delay, 53);
    processor.reset();

    let drive = find("PurestDrive").ok_or("PurestDrive is not linked")?;
    let mut drive = drive.prepare(48_000., Mode::Clean)?;
    let depth = [0.25, 0.75];
    let frame = drive.process_frame([left[delay], right[delay]], Controls::Independent(&[depth]))?;
    assert!(frame.iter().all(|x| x.is_finite()));
    Ok(())
}
```

## Choosing a path

| Mode | Availability | Behavior |
| --- | --- | --- |
| `Plugin` | All 568, 44.1–192 kHz | Original double path with shared controls, host noise, ramps and block timing |
| `Clean` | All 568 at 44.1–192 kHz, 541 down to 8 kHz | Repeatable frame processing with incidental noise and output dither disabled |
| `Seeded(u32)` | 80 processors, same rates as their clean path | A caller-selected starting point for randomness that affects the sound |

`entry.rates(mode)` returns the supported range in Hz or a capability error.
`entry.activation_rate(rate, mode)` gives the rate passed to the kernel.
Below 44.1 kHz some kernels run directly and others run inside a band-limited
round trip to 44.1 kHz. The processor retains its own internal design clocks.
`processor.latency_frames()` includes conversion and lookahead in graph frames.

The remaining 27 processors require at least 44.1 kHz. These are [output
quantizers](profiles.rs) whose word grid a return filter would change, plus
Madoggy with setup-dependent delay. For Madoggy, resample the branch to a
supported rate and compensate both converters. For exact output codes,
quantize last at a supported delivery rate. No path silently substitutes a rate.

## Planning a graph

Call `entry.latency_frames(rate, mode)` for defaults or
`entry.configured_latency_frames(rate, mode, controls)` for a complete control
slice. Both queries are allocation-free and return graph frames. The second
checks every control even when the delay is fixed. For example, at 8 kHz
ADClip7 reports zero plug-in frames through its descriptor and 47 graph
frames in clean mode. Use the graph value to align parallel branches.

Use `entry.descriptor().setup_parameter()` to separate setup from automation.
It returns an optional index in descriptor order. Keep that value stable
during playback and recalculate compensation before switching it. Madoggy’s
Oversampling menu is the only setup control in this catalog. Its Input Circuit
menu can change each frame. The [crate example](src/lib.rs) selects 8× with
`menu_value` and predicts the resulting delay. A prepared processor reports
the default until the first nonempty call and again after reset. An empty
block cannot install a setting.

All other controls accept a new value each frame through `process_frame`.
Clean and seeded rendering give identical results for equivalent block splits.
Kernels can still ramp, quantize or read settings on internal design ticks.
There is no general smoothing bypass or guarantee that a change is audible
on that frame. In plug-in mode each frame call is a separate native callback.

`Controls::Shared` uses one value per parameter. Check
`entry.supports_independent(mode)` before passing one `[left, right]` pair per
parameter. Duplicate shared values in both lanes. Setup values must agree
exactly. Stereo kernels with linked histories cannot generally be split into
independent channels without changing their sound.

## Rendering

- Prepare and drop off the audio thread. Create a new instance for a rate change. Call `reset()` to clear histories and restore the initial seed without reallocating. Zero selects the original seed. Some algorithms use a smaller state space or draw only after a phase wrap.
- Pass normalized `f32` settings in `entry.descriptor().params` order. Finite values clamp to 0–1. Both channels must have equal length. Invalid calls leave audio and history untouched. Clean inputs outside ±`f32::MAX` or nonfinite become zero.
- `entry.may_generate()` identifies intentional output from silence, including dither modes, clocks, tape dust and room tone. A silent input can also follow a live signal. Continue feeding zeros to render tails.
- `entry.dry_setting()` returns an optional `(parameter_index, normalized_value)` for exact, latency-aligned dry samples in clean and seeded modes. The wet kernel keeps running. A centered mix can use 0.5. Controls that retain gain, distance or difference monitoring can have no exact dry setting.

## Tape and drive

ToTape6 takes Input, Soften, Head Bump, Flutter, Output and Dry/Wet.
Convert either gain with `db / 24.0 + 0.5`. One seeded flutter trajectory drives
both channels. Seed zero uses 123456789. The wet mix follows the delayed input
even when edited every frame. Delay parallel branches by `latency_frames()`.

PurestDrive accepts separate intensities on every frame and has zero latency.
Both specialized paths apply frame controls without host ramps. Supply your
own smoothing for abrupt edits.
