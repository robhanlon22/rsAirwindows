# CLAP plug-ins

The CLAP plug-ins let a host load and automate individual rsAirwindows
effects. Each `.clap` contains one effect. On macOS, copy the complete
bundle. On Windows and Linux, copy the single file. See the
[installation paths](../INSTALL.txt).

## Build and verify

From the workspace root, build one effect, test the adapter, and compare
the packaged plug-in with its Rust processor. The verifier reads
`dist/clap/` and leaves installed copies alone.

```sh
cargo xtask package clap rsPurestGain
cargo test --locked -p airwindows-clap
cargo xtask verify clap rsPurestGain
```

Omit the effect name from `package` and `verify` to select all 568 effects.
Use `--out DIR` on both to change the output directory. For a
[32-bit x86 host](../CONTRIBUTING.md#32-bit-hosts) on Windows or Linux,
add `--i686` to both. The default output then moves to `dist/i686/clap/`.

## Host behavior

- One factory exposes one effect. For example, `rsPurestGain` has ID
  `rsAirwindows.PurestGain`. The 13 consoles have embedded
  [editors](src/gui.rs). Linux hosts must supply an X11 parent and timer
  support. Hosts can also display the parameters in a generic editor.
- The main stereo ports accept in-place or separate buffers. Both ports
  use the same precision, 32-bit or 64-bit float, at 44.1 through 192 kHz.
  Mono processors keep independent histories for the two channels.
- Linear controls use the declared range. **Gain** on rsPurestGain accepts
  −40 to +40 dB. [BussColors4](../plugins/buss_colors4/src/metadata.rs)
  uses a CLAP-specific range of ±18 for its two trims. Nonlinear controls
  use normalized travel from 0 to 1 and display the mapped value with its
  unit. Menus expose zero-based
  integer choices. The catalog supplies their labels. Control IDs follow
  catalog order from zero, with `0x7fffffff` reserved for bypass.
- Global parameter events take effect at their sample offsets. For several
  edits to one control at one offset, the last valid value wins. A control
  echo or a bypass switch leaves the current wet ramp intact.
- Bypass keeps processing and delays the dry input by the reported latency.
  Reset clears the wet and dry histories while retaining control values.
  The processor stays available during silence for tails and generators.
- rsMadoggy’s **Oversampling** menu affects delay compensation. Editing it while
  active requests a host restart. The old setting and delay stay in use
  until reactivation. **Input Circuit** defaults to **1202**.

## State and real-time behavior

[Clack](https://github.com/prokopyl/clack) manages the plug-in lifecycle.
The [entry module](src/entry.rs) confines the unsafe CLAP callbacks to the
adapter. Each effect crate keeps its ban on unsafe code. The
[audio processor](src/audio.rs) reserves audio and bypass storage at
activation. It reads automation directly from the host’s event list.

[State](src/state.rs) starts with `rsC2`, the [eight-byte effect key](../dsp/src/identity.rs) and a
little-endian 32-bit control count including bypass. The payload contains
normalized little-endian Float32 values in order, then bypass. An incomplete
or invalid load leaves the prior preset active. Complete changes reach the
audio processor at the next block boundary.

## What the tests cover

The adapter tests cover same-offset automation,
callback allocations, menu conversions, invalid activation and preset
loads. `cargo xtask test` also loads every test library and checks ports,
identity, controls and state. It compares automation and reset with VST3
and, on macOS, the Audio Unit across five block lengths. The [native verifier](../validation/host/src/clap.rs)
compares packaged audio with direct Rust renders at six rates, including
mid-block control and bypass changes and a latency-changing reactivation.
The [validation record](../VALIDATION.md) describes the independent validator’s
coverage and limits.
