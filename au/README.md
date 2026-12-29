# Audio Units on macOS

Audio Units let a Mac recording app load rsAirwindows effects. Choose
AUv2 to install a few effects as separate components. On macOS 14 or
later, choose AUv3 to get all 568 in one app extension. Your host lists
each effect separately in either case. The two formats have different
plug-in IDs. Load the preset for the product and Audio Unit version
you opened.

## Build and verify

From the workspace root, build two AUv2 components, test the adapter,
and compare both components with their processors.

```sh
cargo xtask package au rsSlew4 rsSampleUndelay
cargo test --locked -p airwindows-au
cargo xtask verify au rsSlew4 rsSampleUndelay
```

The packager signs each bundle ad hoc. For example, the executable in
`dist/au/rsSlew4.component/` is `Contents/MacOS/rsSlew4`. It registers
as `rsAirwindows: rsSlew4` and uses `rsSlew4` as the initial preset name.

Give `package` and `verify` the same case-sensitive names. The `rs` prefix
is optional. Omit the names from both commands for all 568 components.
Use `--out DIR` on both to change the output directory.

For AUv3, run the following on a logged-in desktop **before** moving the
app from `dist/auv3/`. The [AUv3 checks](../VALIDATION.md#auv3-on-macos)
load the factory, render every processor, and exercise the editor views.

```sh
cargo xtask package auv3
cargo xtask verify auv3
```

Follow [INSTALL.txt](../INSTALL.txt) for system discovery. The local
verifiers need no installation.

## AUv2 checks

The [native host](../validation/host/src/au.rs)
loads each trusted local bundle in the corresponding effect’s test executable.
It compares 64 variable-size blocks with the Rust kernel and repeats the
sequence after resetting both instances.

For AUv2, the host checks that each manifest declares one effect and its factory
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
leaves the original connection intact. The host exercises both input and
global scope for bus zero's render callback and connection. A host can
request AU storage with empty plane headers. Caller-provided samples
still require a single channel per plane and room for the whole block.

The Cocoa editor uses the host's preferred shape when supplied. On a small
screen the initial view leaves room for the host. Live resizes still use
the individual console's own layout limits.
See the [reference tests](../validation/README.md) for comparisons with
Airwindows. System discovery and `auval` require installation.

## Identity and processing

AUv2 uses effect type `aufx`, manufacturer `rsAw` and a four-character subtype
derived from the [effect key](../dsp/src/identity.rs). For example,
`rsPurestGain` registers as `aufx D9PL rsAw`. Its bundle ID is
`rsAirwindows.PurestGain.au`. The catalog checks every subtype for collisions.

The 13 consoles provide a [Cocoa view](src/cocoa.rs). Hosts can also use
their own controls. Each effect accepts noninterleaved 32-bit float
audio in its declared mono or stereo layout. The engine keeps processing
during bypass and delays the dry signal by the reported latency. Continuous
controls accept normalized Float32 values and expose units through text
conversion. Menus expose zero-based indices and [choice strings](https://developer.apple.com/documentation/audiotoolbox/kaudiounitproperty_parametervaluestrings).
Direct and scheduled edits use the same ranges.

### Scheduled edits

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

BitDualPan, BitShiftGain, BitShiftPan, Flipity, LeftoMono, Meltdown and
RightoMono advertise zero tail. SampleDelay and SampleUndelay report a
rate-dependent bound in seconds. Effects without a bound omit the Tail Time
property.

Madoggy marks **Oversampling** as non-real-time and rejects changes at nonzero
sample offsets. Setting it directly or recalling a preset updates the
latency property and notifies listeners if the delay changes. The dry
history uses the same oversampling setting as the wet block.

### Input and saved state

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

### Host boundary

The AU entry points use Apple's C calling convention. The host owns the
instance from its creation until Close, retains callback contexts and
provides storage matching each advertised property and buffer size. The Rust
adapter checks sizes, copies samples into preallocated storage before writing
outputs and allows only one mutable render at a time. Unsafe operations are
limited to the factory export, host property and buffer memory, Core Foundation
type conversion and callbacks. The processing and automation module forbids
unsafe code.

## AUv3 extension

The [factory](../auv3/src/lib.rs) selects a processor by subtype.
The [Audio Unit](../auv3/src/unit.rs) accepts matching input and output
rates from 44.1 to 192 kHz and planar 32-bit float audio. All effects
accept stereo. Mono effects also accept a mono bus. The
[view controller](../auv3/src/controller.rs) embeds a desk for a console
and uses the system parameter view for other effects with controls.

[Parameter addresses](../auv3/src/parameters.rs) are zero-based descriptor
indices. Values stay normalized, including menus. The processor converts
text and menu labels. Hosts can send steps and continuous ramps across
blocks. A menu ignores a ramp with nonzero duration. **Oversampling** on
Madoggy is a setup edit and cannot be scheduled on the render thread.

The [event reader](../auv3/core/src/events.rs) accepts up to 8,192 linked
events per render. It reads the SDK’s four-byte-aligned event records
and keeps one active ramp per control. An immediate offset is in the
range 0–4,095. Use absolute sample times for later positions in a block.

During a ramp the parameter tree exposes the scheduled destination.
[State capture](../auv3/src/session.rs) uses the last rendered value.
Reset and resource deallocation cancel the ramp and keep the destination.
The extension uses the same `rs01` payload layout as AUv2 but validates
its own [component identity](../auv3/core/src/state.rs). Check the
[manual presets](../docs/manual/README.md#update-a-preset) in the matching format.
