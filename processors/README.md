# Airwindows processors for Rust

Link the full catalog or select individual processors. The library uses
Rust 1.93.1 and the same source files as the native plug-ins. It needs no host,
plug-in SDK or installed bundles.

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
    let mut processor = tape.prepare(48_000., Mode::Seeded(42))?;
    let delay = processor.latency_frames() as usize;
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

## Rendering

- Prepare and drop off the audio thread. Create a new instance for a rate change. Call `reset()` to clear histories and restore the initial seed without reallocating. Zero selects the original seed. Some algorithms use a smaller state space or draw only after a phase wrap.
- Pass normalized `f32` settings in `entry.descriptor().params` order. Finite values clamp to 0–1. Both channels must have equal length. Invalid calls leave audio and history untouched. Clean inputs outside ±`f32::MAX` or nonfinite become zero.
- Split a clean or seeded block at any edit, including every frame. The standard adapter uses one-frame callbacks and retains the kernel’s time-based smoothing. `entry.supports_independent(mode)` identifies the mono pairs, SampleUndelay and PurestDrive that accept separate settings for each channel.
- `entry.may_generate()` identifies intentional output from silence, including dither modes, clocks, tape dust and room tone. A silent input can also follow a live signal. Continue feeding zeros to render tails.
- `entry.dry_setting()` returns an optional `(parameter_index, normalized_value)` for exact, latency-aligned dry samples in clean and seeded modes. The wet kernel keeps running. A centered mix can use 0.5. Controls that retain gain, distance or difference monitoring can have no exact dry setting.
- For a setup menu use `entry.descriptor().configured_latency(rate, |i| params[i])` before rendering. The processor reports the factory delay until the first nonempty call and again after reset.

## Tape and drive

ToTape6 takes Input, Soften, Head Bump, Flutter, Output and Dry/Wet.
Convert either gain with `db / 24.0 + 0.5`. One seeded flutter trajectory drives
both channels. Seed zero uses 123456789. The wet mix follows the delayed input
even when edited every frame. Delay parallel branches by `latency_frames()`.

PurestDrive accepts separate intensities on every frame and has zero latency.
Both specialized paths apply frame controls without host ramps. Supply your
own smoothing for abrupt edits.
