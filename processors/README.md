# Airwindows processors for Rust

The `airwindows-processors` library lets a Rust program apply Airwindows
effects directly to audio buffers. You can build an effects chain in a
live audio graph or render a file offline. Both use the same processing
code as the [native plug-ins](../README.md).

Choose just the effects you need at compile time. The library needs
Rust 1.101.0 or later. It has no editor or plug-in SDK dependencies and
requires no installed plug-ins.

[API reference](https://robhanlon22.github.io/rsAirwindows/api/airwindows_processors/) ·
[Timing and controls](#planning-a-graph) · [Consumer tests](tests/)

## Render a delayed impulse

This example sends the first frame through PurestDrive with different
intensities on the two channels. It passes the result through ToTape6 at
0% wet. The dry signal should arrive intact at the reported delay.

From the directory **containing** the `rsAirwindows` source folder, run
`cargo new --bin tape-check`. Append this table to `tape-check/Cargo.toml`.
Adjust `path` if your source folder has a build number in its name.

```toml
[dependencies.airwindows-processors]
path = "../rsAirwindows/processors"
default-features = false
features = ["purest_drive", "to_tape6"]
```

Replace `tape-check/src/main.rs` with the following program.

```rust
use airwindows_processors::{Controls, Mode, find};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let rate = 48_000.0;
    let drive = find("PurestDrive").ok_or("missing PurestDrive")?;
    let mut drive = drive.prepare(rate, Mode::Clean)?;
    let intensity = Controls::Independent(&[[0.25, 0.75]]);
    let hit = drive.process_frame([0.2, -0.3], intensity)?;

    let tape = find("ToTape6").ok_or("missing ToTape6")?;
    let mode = Mode::Seeded(42);
    let delay = tape.latency_frames(rate, mode)? as usize;
    let mut tape = tape.prepare(rate, mode)?;
    let dry = Controls::Shared(&[0.5, 0.5, 0.5, 0.4, 0.5, 0.0]);

    let mut left = vec![0.0; delay + 1];
    let mut right = vec![0.0; delay + 1];
    left[0] = hit[0];
    right[0] = hit[1];
    tape.process(dry, &mut left, &mut right)?;
    assert_eq!([left[delay], right[delay]], hit);
    println!("Dry signal arrived after {delay} frames");
    Ok(())
}
```

Run `cargo run --manifest-path tape-check/Cargo.toml`. At 48 kHz the
program prints `Dry signal arrived after 53 frames`. Change `rate` to
`44_100.0` and run again to see zero frames of tape delay.

`find` accepts exact catalog names with or without `rs`. A missing entry
usually means the feature was omitted. Feature names match the
[plug-in directories](../plugins/). Remove `default-features` and
`features` from the table to link all 568. `entries()` iterates the linked
subset in catalog order.

## Choosing a path

| Goal | Mode | Limits |
| --- | --- | --- |
| Compare with the native double path, including ramps, noise, and callback timing | `Mode::Plugin` | All 568 at 44.1–192 kHz. Shared controls only. |
| Render reproducibly without incidental input noise or output dither | `Mode::Clean` | All 568 at 44.1–192 kHz. 541 also run down to 8 kHz. |
| Select the starting sequence for a random process that affects the sound | `Mode::Seeded(u32)` | 80 processors, at the same rates as their clean paths. |

Ask `entry.rates(mode)` before preparing. It returns an inclusive range
in Hz or a capability error. `entry.activation_rate(rate, mode)` gives the
clock passed to the kernel. Below 44.1 kHz, some kernels run directly
and others use a band-limited round trip to 44.1 kHz. The kernel can
still have its own internal [design clock](../PORTING.md#measurements-and-timing).

The other 27 require at least 44.1 kHz. A return filter would change
the exact output codes of the [quantizers](profiles.rs). Apply those
last at a supported delivery rate. For Madoggy’s setup-dependent delay,
resample the branch to a supported rate and compensate both converters.
An unsupported request returns `Error::UnsupportedRate`.

## Planning a graph

1. Choose the rate and mode. Use `entry.descriptor().params` for control
   names and normalized defaults in declaration order.
2. Ask for `entry.latency_frames(rate, mode)` at defaults or
   `entry.configured_latency_frames(rate, mode, controls)` with a full
   set of controls. Both calls return graph frames without allocating a
   processor. The second validates every control even for fixed delay.
3. Align parallel paths using that graph delay. For example, at 8 kHz
   ADClip7 has zero intrinsic plug-in delay. Its clean graph path needs
   47 frames for conversion.
4. Prepare and drop each processor off the audio thread. Prepare a new
   instance for a rate change. Reuse the existing instance across blocks.

Use `entry.descriptor().setup_parameter()` to find a control that must
stay fixed until you can update compensation. Only Madoggy’s
**Oversampling** menu needs this. Its **Input Circuit** menu can change
every frame. The [crate example](src/lib.rs) uses `menu_value` to select
8× and predict the delay. A prepared `processor.latency_frames()` reports
the default until the first nonempty render and again after `reset()`.
An empty block cannot install a setup value.

## Rendering

`process` replaces two equal-length `f64` slices in place. Controls are
normalized `f32` values held for that call. Split at each edit or use
`process_frame` for a different setting every frame.

- `Controls::Shared` takes one value per parameter. For
  `Controls::Independent`, check `entry.supports_independent(mode)` and
  pass one `[left, right]` pair per parameter. Repeat a shared setting in
  both lanes. Setup values must match exactly.
- Finite controls clamp to 0–1. Unequal lengths, unsupported independent
  controls, wrong control counts, and nonfinite settings return an error
  before changing audio or history. Clean and seeded paths replace
  nonfinite inputs and magnitudes above `f32::MAX` with zero.
- Clean and seeded renders give identical results across block splits
  for the same control timeline. A kernel may still smooth, quantize, or
  read settings on internal ticks. In plug-in mode, a one-frame call
  counts as a separate callback. For Meltdown, use `Mode::Plugin`
  and supply whole buffers to get the original peak scan. In clean
  mode Meltdown sees one frame at a time. At full Wet it can bring
  every individual sample above its noise floor to full scale.
- `reset()` clears history and restores the initial seed without
  reallocating. Seed zero selects the original sequence. Some processors
  use only part of a seed or draw at phase wraps.

### Silence, tails, and the dry path

`entry.may_generate()` identifies intentional output from silence after
reset, including clocks, tape dust, room tone, and dither effects. A
processor without that flag can still have a live tail. Keep sending
zeros when rendering the decay.

`entry.dry_setting()` returns a parameter index and normalized value for
exact, latency-aligned dry audio in clean and seeded modes, if available.
The wet kernel continues running. The dry point can be 0.5 on a centered
mix control. A mix that retains gain, distance, or difference monitoring
may offer no exact dry point.

### Tape and drive

ToTape6 takes **Input**, **Soften**, **Head Bump**, **Flutter**, **Output**,
and **Dry/Wet**, in that order. Convert either gain with `db / 24.0 + 0.5`.
One flutter trajectory drives both channels. Seed zero uses 123456789.
The mix travels with the delayed input even when edited every frame.

PurestDrive has zero latency and accepts separate intensities on each
frame. Both specialized paths accept frame controls without host ramps.
Smooth abrupt edits in the caller if needed. The
[tape and drive tests](tests/clean.rs) show linked flutter replay, dry
alignment through mix changes, and rendering without allocation.
