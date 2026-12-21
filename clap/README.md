# CLAP plug-ins

Build a single effect and compare it with its Rust processor. The verifier
opens the files in `dist/clap/` without changing your plug-in folders.

```sh
cargo xtask package clap rsPurestGain
cargo xtask verify clap rsPurestGain
```

Omit the effect name to build or check all 568. Use `--out DIR` after
`clap` on both commands to change the output directory. The plug-in is a
`.clap` bundle on macOS and a single `.clap` file on Windows and Linux.
See the [installation paths](../INSTALL.txt).

## Host behavior

- One factory exposes one effect. For example, `rsPurestGain` has ID
  `rsAirwindows.PurestGain`. The host supplies the editor.
- The main stereo ports accept in-place or separate buffers. Both ports
  use the same precision, 32-bit or 64-bit float, at 44.1 through 192 kHz.
  Mono processors keep independent histories for the two channels.
- Linear controls report their plain range. For example, rsPurestGain’s Gain
  accepts −40 to +40 dB. Nonlinear controls retain normalized travel from
  0 to 1 and display the mapped value with its unit. Menus expose zero-based
  integer choices. The catalog supplies their labels. Control IDs follow
  catalog order from zero, with `0x7fffffff` reserved for bypass.
- Global parameter events take effect at their sample offsets. For several
  edits to one control at one offset, the last valid value wins. A control
  echo or a bypass switch leaves the current wet ramp intact.
- Bypass keeps processing and delays the dry input by the reported latency.
  Reset clears the wet and dry histories while retaining control values.
  The processor stays available during silence for tails and generators.
- rsMadoggy’s Oversampling menu affects delay compensation. Editing it while
  active requests a host restart. The old setting and delay stay in use
  until reactivation. Input Circuit defaults to 1202.

## Implementation and verification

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

`cargo test --locked -p airwindows-clap` covers same-offset automation,
callback allocations, menu conversions, invalid activation and preset
loads. `cargo xtask test` also loads every test library and checks ports,
identity, controls and state. It compares automation and reset with VST3
and, on macOS, the Audio Unit across five block lengths. The [native verifier](../validation/host/src/clap.rs)
compares packaged audio with direct Rust renders at six rates, including
mid-block control and bypass changes and a latency-changing reactivation.
The [validation record](../VALIDATION.md) describes the independent validator’s
coverage and limits.
