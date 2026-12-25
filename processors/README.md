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

| Mode | Processors | Graph rate | Controls and state |
| --- | --- | --- | --- |
| `Plugin` | All | 44.1–192 kHz | Shared controls, original double path with its noise, ramps and block timing |
| `Clean` | PurestDrive | 8–192 kHz | Shared or independent intensity, zero latency |
| `Clean` or `Seeded(u32)` | ToTape6 | 8–192 kHz | Shared controls, linked flutter, latency-compensated mix |

- Query `entry.rates(mode)` and `entry.supports_independent(mode)` at setup. Unsupported requests return errors. To use a plug-in path below 44.1 kHz, resample the graph branch to a supported rate and back, accounting for both converters and the processor delay.
- Prepare and drop off the audio thread. Create a new instance for a rate change. Render equal-length planar `f64` slices or a single stereo frame. Bad control counts, nonfinite controls and mismatched lengths leave state and audio untouched.
- Pass normalized `f32` controls in `entry.descriptor().params` order. Finite values clamp to 0–1. ToTape6 uses Input, Soften, Head Bump, Flutter, Output and Dry/Wet. Convert either gain with `db / 24.0 + 0.5`.
- In clean mode, split freely at control changes, including every frame. Supply your own smoothing for abrupt edits. Silence stays silent from reset. Feed zeros to render existing tails. Clean inputs outside ±`f32::MAX` or nonfinite become zero.
- For ToTape6, seed zero selects the default seed (123456789). Reset replays the original seed. At 0% mix the exact input emerges after `latency_frames()`, including when mix changes. The wet state keeps running. Delay parallel branches by that many graph frames. Flutter itself is part of the sound.
- For a plug-in with a setup menu, use `entry.descriptor().configured_latency(rate, |i| params[i])` before rendering. `latency_frames()` reflects the last nonempty call or the factory default after preparation and reset.
