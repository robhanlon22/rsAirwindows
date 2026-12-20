# VST3 plug-ins

Each effect has its own module under `dist/vst3/`. Both the processor and
controller report the same effect name and vendor `rsAirwindows`. The module
layout depends on the OS. For example, inside `rsPocketVerbs.vst3/` the native
binary on each CI runner is

| Platform | Binary |
| --- | --- |
| macOS | `Contents/MacOS/rsPocketVerbs` |
| Windows x64 | `Contents/x86_64-win/rsPocketVerbs.vst3` |
| Linux x64 | `Contents/x86_64-linux/rsPocketVerbs.so` |

On macOS the packager sets the bundle ID `rsAirwindows.PocketVerbs.vst3`,
signs the bundle ad hoc and verifies the signature. On Windows the SDK uses
COM byte order for class IDs. The bytes written to saved state stay the same
across platforms.

Run these commands from the workspace root to package and test the full
catalog. The test host loads the binaries directly without installation.

```sh
cargo xtask package vst3
cargo test --locked -p airwindows-vst3
cargo xtask verify vst3
```

To verify selected bundles in `dist/vst3/`, give the verifier the same
format and effect names you built. Original case-sensitive names also work.
For custom output, pass the same `--out DIR` to both commands.

```sh
cargo xtask package vst3 rsPocketVerbs rsSlew4
cargo xtask verify vst3 rsPocketVerbs rsSlew4
```

The [native host](../validation/host/src/vst.rs)
loads each trusted local bundle in the corresponding effect’s test executable.
It compares 64 variable-size blocks with the Rust kernel and repeats the
sequence after resetting both instances.

The host checks names, vendor and class IDs through both factory interfaces.
Each factory must expose only its own processor and controller and reject
both class IDs of every other effect. The host opens the pair, checks
defaults and text conversions, and renders stereo at 44.1, 48, 88.2, 96, 132.3 and 192 kHz.
It tests separate 32-bit buffers and in-place 64-bit buffers with bypass
changes at frames 53 and 221. For wet samples it compares the binary to a
second instance of the Rust DSP rendering uninterrupted across the bypass
points. For dry samples it verifies latency
compensation. See the [reference tests](../validation/README.md) for
independent comparisons with upstream.

## Interface and state

- The processor’s 16-byte class ID starts with `rsAWproc` and the controller’s
  starts with `rsAWctrl`. Both end in the same [eight-byte effect key](../dsp/src/identity.rs).
  Display labels, bundle layout and catalog order do not affect those IDs.
- The host gets a full control name, a compact title and a separate unit.
  The controller maps normalized automation to linear plain values or menu
  indices. Nonlinear controls keep normalized travel and format their values
  in the declared units. Text edits use the same scale as the readout.
- The host provides the parameter editor. Automation points take effect at
  their sample offsets. The final parameter controls bypass. Effects continue
  processing during bypass to preserve their history. A bypass point switches
  between delayed dry and processed audio without splitting the wet render.
  A repeated control value also leaves an existing filter ramp intact.
- Madoggy exposes Oversampling as a setup menu without the automation flag.
  A connected controller sends the selection to its own processor before
  requesting a latency update. While that edit is pending, older queued
  settings cannot undo it. Hosts without a controller connection can
  deliver a parameter-only flush. The last valid setup point in a block
  applies to the entire block. Change this setting with playback stopped.
- The state chunk has four bytes of magic (`rsV1`), the 16-byte processor ID,
  a little-endian `u32` parameter count and one little-endian normalized
  `f32` per parameter including bypass. Loading validates every field before
  updating parameters. Delay lines and other signal history remain transient.
- BitDualPan, BitShiftGain, BitShiftPan, Flipity, LeftoMono and RightoMono
  report zero tail. Meltdown, SampleDelay and SampleUndelay report a bound
  in frames at the current sample rate. The other 561 effects report
  `kInfiniteTail`. Choose an explicit export end time if the host waits
  for automatic tail detection.

## Host boundary

The VST3 SDK uses COM interfaces, raw pointers and three fixed export names.
The Rust bindings declare the interface methods unsafe. The controller retains COM
references for setup changes until disconnection or termination. The adapter
borrows the audio buffers and copies inputs into private storage before writing
outputs, including in-place hosts. Audio blocks must match the sample format
selected at setup. The adapter checks alignment of setup and process data,
active buses, channel tables and sample addresses before accessing them.
The host must keep the declared storage live for the call.

Hosts can flush controls with zero frames, no buses or zero channels.
Disabling the input feeds silence so tails can finish.
Disabling the output leaves its buffers untouched and still accepts controls.

The adapter uses a nonblocking borrow for render
state and keeps host-controlled parameter values atomic. Render memory is
allocated during setup and activation. The engine and DSP forbid unsafe code.
