# Porting Airwindows

Each Airwindows effect has one implementation of its audio processing.
The [native plug-ins](README.md#build) and the
[direct Rust library](processors/README.md) both run that code. This
guide follows a control from its displayed value to the samples you
hear. To add or change an effect, see
[Contributing](CONTRIBUTING.md#declaring-an-effect).

## Where the behavior lives

An **effect** is a choice in the catalog. A **processor** is one running
instance with its own history. Its **kernel** is the code that changes
the samples. A format adapter translates between the host and that code.

| Question | Start here |
| --- | --- |
| Which controls, defaults, and latency does the host see? | [Effect metadata](plugins/tape_delay2/src/metadata.rs) and the [catalog](catalog/src/lib.rs) |
| How does the effect change a sample? | [Effect kernel](plugins/tape_delay2/src/lib.rs) and [shared DSP](dsp/src/lib.rs) |
| How does a Rust graph choose kernels and timing? | [Feature selection](processors/build.rs) and the [direct API](dsp/src/direct.rs) |
| Where do the controls and descriptions appear? | [Console editors](editor/README.md) and the [offline manual](manual/README.md) |
| How do I compare renders? | [Native and C++ checks](validation/README.md) and [measured results](VALIDATION.md) |

### What the host sends

The [TapeDelay2 controls](plugins/tape_delay2/src/metadata.rs) are
percentages. Each format has its own convention for representing them.
For example, if **Time** reads 68%, CLAP and LV2 receive `68`. VST3 and
both Audio Units receive `0.68`. The adapters give the
[kernel](plugins/tape_delay2/src/lib.rs) the same normalized value.

A direct Rust caller passes
`Controls::Shared(&[0.68, 0.0, 0.5, 0.0, 0.0, 1.0])` for that setting
with the other controls at their defaults. Use `Mode::Plugin` and match
the host’s buffer boundaries for the native double-precision path.

Control travel and the audible result can differ considerably. At
68% the tape runs at about a quarter of its maximum speed. The
[developer guide](https://robhanlon22.github.io/rsAirwindows/developers/#signal-path)
works through the relationship between tape speed and echo time.

A percentage usually describes control travel. A bipolar control reads
0% at its center. A gain readout of 0 dB means unity, and −∞ dB means
silence. Check the [individual controls](https://robhanlon22.github.io/rsAirwindows/)
before treating a percentage as an amplitude or mix ratio.

## Measurements and timing

The **host rate** is the project clock. The plug-ins accept 44.1 through
192 kHz. An effect’s **reference rate** is the clock used to check its
original tuning. It can differ between effects in the same project.

The [design-rate table](validation/design-rates.csv) gives the evidence
for each choice. For example, PurestGain’s gain chase uses a 44.1 kHz
reference. ConsoleR’s integrator uses 48 kHz. ConsoleX3’s high-rate stages
use a 96 kHz reference. A blank rate marked **Independent** can describe
a static operation like reversing polarity. The transition into a setting
can still take time.

Some effects deliberately count host samples. For example, MV shortens
its echoes at higher rates and MV2 keeps their spacing in seconds. The
[character comparisons](validation/README.md#compare-intentional-behavior-with-unmodified-upstream)
check these choices directly against the original implementations.

Some stages rescale coefficients or delays. Others convert a part of the
signal, or the whole effect, to a fixed clock and back. Conversion can
cost CPU time, limit wet bandwidth, and add delay. Use the reported
latency to align parallel paths. In a Rust graph, ask for
[graph frames](processors/README.md#planning-a-graph) at the graph rate.

**Latency** delays the signal. A **tail** is sound left after input stops.
Bypass can play aligned dry samples while the wet processor keeps running.
A reverb can therefore still have a tail when you re-enable it.

- Six routing or gain effects and Meltdown declare zero tail. SampleDelay
  and SampleUndelay declare a rate-dependent bound.
- For the other effects, VST3 reports an infinite tail, AUv2 omits the
  property, and [AUv3](auv3/src/unit.rs) returns zero for an unknown bound.
  None of these defaults measures when a particular reverb goes quiet.
  Give offline renders an explicit end time and listen through the decay.

## Native formats

Individual CLAP, VST3, and AUv2 builds link one effect and one adapter.
AUv3, LV2, and Rack register the catalog in one package per format.
Each entry has a [separate identity](CONTRIBUTING.md#plug-in-identity).
[Consolidated](https://robhanlon22.github.io/rsAirwindows/consolidated/)
saves the chosen effect inside a single plug-in instance.

| Adapter | Audio | Control timing |
| --- | --- | --- |
| [CLAP](clap/README.md) | Stereo float or double | Global events apply at sample offsets. Linear controls usually use plain units. |
| [VST3](vst3/README.md) | Stereo float or double | Normalized continuous points interpolate. Menus and bypass step. |
| [AUv2](au/README.md) | Mono or stereo float, fixed by the effect | Immediate changes can carry offsets. Menus use zero-based indices. |
| [AUv3](au/README.md#auv3-extension) | Stereo float, also mono for mono processors | Normalized steps and continuous ramps. Menus accept steps. |
| [LV2](lv2/src/plugin.rs) | Stereo float | Input controls are read once per call. |
| [VCV Rack 2](rack/README.md) | Up to 16 stereo voices | Knobs and CV are sampled at the last frame of each block. |

Mono processors in stereo layouts keep separate left and right histories.
Block timing can matter even at the same sample rate. A host callback can
start an internal ramp. Splitting it into several calls can change that
ramp. Meltdown scans for peaks in each host callback, so a change in
buffer size can change earlier gain in that block. Before splitting a
callback for automation, offer the complete sanitized input to
[`scan_block`](dsp/src/processor.rs) once. LV2 uses the same hook before
writing the first 8,192-frame chunk of a long callback. Channel5 bleeds
a small part of its float rounding history at the end of the buffer.
For repeatable offline graphs, [clean and seeded modes](processors/README.md#choosing-a-path)
keep the result stable across splits for the same control timeline.

### LV2 control ports

The [manifest](lv2/src/manifest.rs) puts left and right inputs on ports
0 and 1 and outputs on 2 and 3. Controls follow in declaration order as
`p1`, `p2`, and so on. [Linear values](lv2/src/lib.rs) use physical units,
menus use zero-based choices, and nonlinear values keep normalized travel.
SampleDelay preserves its original fine and fractional port ranges in
both LV2 and CLAP. A port value of 1/44.1 millisecond at the original
44.1 kHz calibration selects one project sample at any rate. The editor
displays samples.

The final ports are `enabled` and `latency`. A zero-frame call can update
the delay without consuming audio. Switching bypass crossfades against
the delayed input over two milliseconds.

### Saved sessions and automation

Keep the control order, defaults, and identity stable. A preset for one
product or Audio Unit subtype cannot select the equivalent entry in
another. The manual provides starting presets for eight effects, with a
separate file for each product and AU format. Processor histories are transient.

## Real-time behavior and unsafe boundaries

Create the processor, allocate histories, and prepare bypass storage before
rendering. Retain state across calls. Clear histories in place on reset.
The [DSP boundary](dsp/src/processor.rs) checks channel lengths, settings,
and sample rates. The adapters handle host memory and lifetimes. Keep
file access, locks, allocation, and destruction off the audio thread.

The [console taps](dsp/src/console/meter.rs) capture the signal before
output dither. The [panel interface](editor/bridge/src/lib.rs) passes
readings to the desk without calling the host UI from the audio thread.
[airwindows-gpui](gpui/README.md) owns the child window. A host can call
back during an edit or resize, so release mutable UI borrows first.

## Shared product support

[Consolidated](https://github.com/robhanlon22/rsAirwindowsConsolidated),
[Plus](https://github.com/robhanlon22/rsAirwindowsPlus),
and [Meter](https://github.com/robhanlon22/rsMeter) pin shared crates to
one suite revision per project. Each product owns its IDs, state,
parameter layout, audio, editor policy, and independent host checks.

- [CLAP](clap/core/) manages child windows and queued gestures.
  [VST3](vst3/core/) shares factories, class IDs, automation queues, and
  parent window conversion. [LV2](lv2/core/) provides feature lookup,
  stereo scratch buffers, and X11 UI support.
- [AUv2](au/core/) handles planar buffers, pulls, timestamps, and
  notifications. [AUv3](auv3/core/) handles buses, render events, and
  state dictionaries. The [suite extension](auv3/src/) selects a
  processor by subtype.
- [Rack](rack/core/) buffers voices and applies CV. The
  [suite adapter](rack/src/) owns slugs, widgets, and patch keys. Its
  parameter indices follow descriptor order, then CV depths and two trims.
- [airwindows-host-kit](host-kit/README.md) loads local VST3 modules and
  supplies native editor test windows. [airwindows-packaging](packaging/core/README.md)
  shares target selection, archive checks, and [desktop packaging](packaging/core/src/desktop.rs).
  The [suite packager](packaging/src/portable.rs) preserves other
  architectures in the staging directory when replacing a native binary.
  [airwindows-build](build/src/lib.rs) stamps each project’s
  own source release. These tools stay out of the direct processor library.

## Fork variants

Starting with v694, [rsAirwindowsPlus](https://github.com/robhanlon22/rsAirwindowsPlus)
maintains rsClipOnly3Mod, rsMadoggy, and rsSlew4Mod. Their parents
[ClipOnly3](plugins/clip_only3/), [Mackity](plugins/mackity/), and
[Slew4](plugins/slew4/) remain here. Each variant has its own identity.
Substituting the parent changes the sound and cannot restore the variant’s state.

- **CLAP, VST3, and AUv2.** Build the same variant in Plus and replace the
  earlier plug-in of that format. Its name, ID, and parameter order stay
  the same. Keep only one copy of each ID in the host’s scan paths.
- **AUv3, LV2, and Rack.** Before replacing the catalog package, check that
  your replacement supplies the same effect, format, and identity. Keep
  [v693](https://github.com/robhanlon22/rsAirwindows/releases/tag/v693)
  for sessions that still need the earlier package.
- **Consolidated.** Use a build with the optional `plus` feature to recall
  variants. Standalone plug-ins and Consolidated use different preset formats.
- **Rust.** Use the Plus registry for the three variants. The
  `clip_only3_mod`, `madoggy`, and `slew4_mod` features have left
  `airwindows-processors`. Save processor keys or names instead of array positions.

The original [measurements](VALIDATION.md#fork-variants) remain here.
See [parent comparisons](validation/README.md#fork-variants) when changing
a shared signal path.

## Code and credits

Chris Johnson wrote [Airwindows](https://github.com/airwindows/airwindows/tree/2b01569fde968f0ff7cd6c8caa0cbb5bea7eff89),
the [Airwindopedia](Airwindopedia.txt), and [effect summaries](what.txt).
See the [MIT license](LICENSE) and
[record of intentional differences](validation/PROVENANCE.md).

Paul Walker’s [Airwindows Consolidated](https://github.com/baconpaul/airwin2rack)
supplies the [browser registry](manual/registry.tsv) and informs Rack
routing and CV. The [registry notice](manual/LICENSE), [Meter license](https://github.com/robhanlon22/rsMeter/blob/main/LICENSE),
and [dependency notices](THIRD_PARTY.txt) credit the shared code, assets,
and libraries. The [Rack adapter](rack/README.md) uses the separately
distributed [VCV Rack 2 SDK](https://vcvrack.com/manual/Building).
