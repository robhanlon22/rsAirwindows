# Mac Audio Units

Each effect has its own optimized AUv2 bundle in `dist/au`. For example,
`rsSlew4.component` contains the executable `Contents/MacOS/rsSlew4`.
It registers as `rsAirwindows: rsSlew4` and saves `rsSlew4` as the preset name.

Run these commands from the workspace root on macOS to build, ad hoc sign
and verify the bundles, then exercise them with the native host.

```sh
cargo xtask package au
cargo test --locked -p airwindows-au
cargo xtask verify au
```

To verify selected bundles in `dist/au/`, give the verifier the same
format and effect names you built. Original case-sensitive names also work.
For custom output, pass the same `--out DIR` to both commands.

```sh
cargo xtask package au rsSlew4 rsSampleUndelay
cargo xtask verify au rsSlew4 rsSampleUndelay
```

The [native host](../validation/host/src/au.rs)
loads each trusted local bundle in the corresponding effect’s test executable.
It compares 64 variable-size blocks with the Rust kernel and repeats the
sequence after resetting both instances.

The host checks that each manifest declares one effect and its factory
rejects every other catalog subtype. It registers components only in the
test process and keeps the libraries loaded until exit. It installs nothing.
Core Audio instantiates, configures and renders each selected effect at
44.1, 48, 88.2, 96, 132.3 and 192 kHz. The host checks
parameter defaults and text conversion, preset names and restoration with
both the original and prefixed names, invalid state, sample-offset changes,
bypass latency and reset. For oversized requests and short output buffers the
input callback returns a distinct error if invoked. This catches accidental
reads from an upstream unit on a rejected render.

Wet renders are compared to a fresh instance of the Rust processor.
Each block is requested twice, alternating AU and host output storage. A
48 kHz graph connects two instances and checks that a rejected bus change
leaves the original connection intact.
See the [reference tests](../validation/README.md) for comparisons with
Airwindows. System discovery and `auval` require installation.

## Identity and processing

AUv2 uses effect type `aufx`, manufacturer `rsAw` and a four-character subtype
derived from the [effect key](../dsp/src/identity.rs). For example,
`rsPurestGain` registers as `aufx D9PL rsAw`. Its bundle ID is
`rsAirwindows.PurestGain.au`. The catalog checks every subtype for collisions.

The host provides the editor. Each effect accepts noninterleaved 32-bit float
audio in its declared mono or stereo layout. The engine keeps processing
during bypass and delays the dry signal by the reported latency. Continuous
controls accept normalized Float32 values and expose units through text
conversion. Menus expose zero-based indices and [choice strings](https://developer.apple.com/documentation/audiotoolbox/kaudiounitproperty_parametervaluestrings).
Direct and scheduled edits use the same ranges.

`AudioUnitSetParameter` and
`AudioUnitScheduleParameters` share storage for up to 2,048 pending
sample-offset changes per render. The latter accepts batches of immediate
events for real-time controls. It validates the batch before applying any
changes. Both APIs check offsets against the actual block length during
pre-render. Out-of-order changes are sorted once in place before processing.
Queued changes at the same offset keep their submission order. The last
write to a control wins, including a direct write after a queued frame-zero
change. Only an actual change starts a new processing interval, so repeating
a value cannot shorten a filter ramp.
A cached or failed pull discards its schedule, including frame-zero events.
Direct parameter writes survive a cached pull. The unit does not advertise
ramps.

BitDualPan, BitShiftGain, BitShiftPan, Flipity, LeftoMono and RightoMono
advertise zero tail. Meltdown, SampleDelay and SampleUndelay report a
rate-dependent bound in seconds. The other 561 effects omit the Tail Time
property because they have no declared bound.

Madoggy marks Oversampling as non-real-time and rejects changes at nonzero
sample offsets. Setting it directly or recalling a preset updates the
latency property and notifies listeners if the delay changes. The dry
history uses the same oversampling setting as the wet block.

An input connection adopts the upstream bus's supported format. Configure
the output for the same sample rate before initialization. Replacing a
source while initialized requires the current rate.

Before `AudioUnitRender` requests input, the adapter checks every output
channel and any pending automation offsets against this block’s length.
The callback can submit more events. The adapter checks the final batch
and the host’s output headers again before processing.

The unit keeps the last successful block private.
Requests with the same valid sample time and frame count reuse it. Host time
is the fallback when sample time is unavailable. Resetting or changing the
source invalidates it. `AudioUnitProcess` always consumes its supplied audio.

PresentPreset exposes the current user preset name. New instances use the
plug-in name. ClassInfo stores that name with the component identity and a
data payload. The payload contains `rs01`, one bypass byte and a little-endian
normalized `f32` for each parameter in catalog order. The loader checks
identity, length, version and every value before updating controls. Audio
history is transient.

## Host boundary

The AU entry points use Apple's C calling convention. The host owns the
instance from its creation until Close, retains callback contexts and
provides storage matching each advertised property and buffer size. The Rust
adapter checks sizes, copies samples into preallocated storage before writing
outputs and allows only one mutable render at a time. Unsafe operations are
limited to the factory export, host property and buffer memory, Core Foundation
type conversion and callbacks. The processing and automation module forbids
unsafe code.
