# Changelog

For a numbered build, use the `rsAirwindows-N.tar.gz` source file on
the [release page](https://github.com/robhanlon22/rsAirwindows/releases)
and [build locally](README.md#build). Each project numbers its own
builds. The earlier 0.x entries use the versions from those checkouts.

## Unreleased

- BezEQ2 again runs its crossovers at the host rate with their original, setting-dependent predelays. Removed roughly 93 ms of fixed padding. Gain and crossover edits retain their safety handling; the host no longer receives a fixed latency for this varying effect delay.
- Silken restores the original asymmetric FIR window and variable dry tap. The zero-amount factory setting delays audio by 20 samples at 44.1 kHz rather than 168; live filter and dry-tap changes still crossfade.
- Restore the native project-rate signal path in Biquad2, BiquadPlus, BiquadHiLo and BiquadStack. Their physical cutoff controls and existing safeguards remain; no resampling latency is added.
- Baxandall, Baxandall2 and Baxandall3 again process their gain-dependent shelves and interleaved filter banks at the project rate. Independent gain ramps retain their timing and the plug-ins no longer require a resampling delay.

## [v694] — 2026-12-29

- Moved rsClipOnly3Mod, rsMadoggy, and rsSlew4Mod to
  [rsAirwindowsPlus](https://github.com/robhanlon22/rsAirwindowsPlus).
  For sessions that use these effects, [check your format](PORTING.md#fork-variants)
  before replacing older bundles.
- The 565 Airwindows ports keep their original order, plug-in IDs, controls,
  and processing. Rust callers can append separate pages to the
  [offline browser](manual/README.md#extend-a-directory).

## [v692] — 2026-12-29

- Restored timing and control behavior in [89 processors](validation/PROVENANCE.md#restoring-documented-behavior).
  Some saved sessions will sound different, especially above 48 kHz.
  Allow your host to refresh delay compensation.
- Meltdown looks ahead inside each buffer again, with no added delay.
  Changing the buffer size can change the gain. At full Wet even a
  quiet isolated peak can reach full scale.
- The original Isolator, YNot and Z filters respond to abrupt edits.
  PurestEcho switches time immediately. Fracture2 steps between orders
  and the three dedicated bit shift tools select exact gains. Large
  changes can click.
- MV, Infinity, Infinity2 and NonlinearSpace use the project’s sample clock again.
  MV2 keeps its room timing in seconds. SampleDelay’s Fine and Fractional
  controls count project samples. Existing CLAP and LV2 automation keeps
  its saved values.
- The six original Biquad variants listed in the decision record now
  show Frequency as a percentage of Nyquist. The two Capacitors recover
  their notch at one third of the project rate. Distortion changes its
  averaging stages with the project rate.
- BrightAmbience and BrightAmbience2 get shorter at higher rates.
  DitherMeTimbers, DitherMeDiskers, RawTimbers and RawGlitters have one
  sample of latency at every rate.
- Console8 and PurestConsole2 skip ultrasonic filtering at low rates.
  Aura responds without pre-ringing. The original tap counts are back in
  the tape, slew and averaging effects listed in the decision record.
- Podcast holds gain through ordinary pauses. Gatelope and Gatelinked
  pass the start of an attack. Point retains its strong expansion.
  Persistent bias, numerical noise and overload still have separate
  safeguards.
- The [new regression suite](validation/README.md#compare-intentional-behavior-with-unmodified-upstream)
  compares the native plug-ins with unmodified Airwindows sources
  alongside the corrected references.

## [v688] — 2026-12-28

- Console editors skip redraws when the highlight and meter stay
  the same. History cursors still advance during silence, and the X3
  display responds when you drag **Display**.

## [v687] — 2026-12-27

- AUv2 editors fit the visible screen when they open. Hosts can send
  audio to bus zero with input callbacks or connections on either
  global or input scope.

## [v686] — 2026-12-27

- The [console editors](editor/README.md), meters, and Rack panels
  follow the window appearance. Keyboard focus, text entry, and
  clipping have separate indicators. Each app supplies its own
  artwork to the macOS packager.

## [v685] — 2026-12-27

- The macOS apps have distinct Dock icons. Builds with Xcode include
  light and dark versions. Builds with the Command Line Tools use
  the standard icon.

## [v684] — 2026-12-27

- The console controls use less color at rest so you can see which
  control has focus and which meters show activity or clipping.

## [v681] — 2026-12-27

- The [13 console editors](editor/README.md) rearrange their controls as
  the window changes shape. Shrink ConsoleX3 or ConsoleX3Mono to keep
  only the meter.
- Console readouts and keyboard entry use dB, Hz and milliseconds where
  the controls have a physical scale. The X3 tape lamp follows the signal
  entering the tape stage. Host parameters and audio are unchanged.

## [v676] — 2026-12-26

- [LV2 on Linux](https://robhanlon22.github.io/rsAirwindows/start/#lv2) provides all 568
  effects in one bundle. Both x86-64 and 32-bit x86 builds include the
  13 X11 console editors.

## [v675] — 2026-12-26

- [VCV Rack 2](rack/README.md) on Apple silicon and x86-64 Linux now
  offers one module per effect. Each control has a CV input. Each
  module supports up to 16 stereo voices and six routing modes.

## [v674] — 2026-12-26

- On macOS 14 or later, [one AUv3 extension](https://robhanlon22.github.io/rsAirwindows/start/#auv3)
  registers all 568 effects separately. Each has its own subtype and
  uses the same processor as its AUv2 counterpart. The manual offers
  separate presets for each format.

## [v673] — 2026-12-26

- On X11, closing an editor or failing to open one now waits for its
  window thread to finish before the host can unload the plug-in.

## [v672] — 2026-12-26

- Windows editors now use Vulkan or Direct3D 12. Windows and Linux
  editors release GPU resources without starting detached cleanup
  threads that could outlive the plug-in.

## [v671] — 2026-12-26

- Windows and Linux can build [CLAP and VST3 for 32-bit x86 hosts](CONTRIBUTING.md#32-bit-hosts)
  with `--i686`. These builds use the same kernels, editors, and IDs
  as their 64-bit counterparts.
- Fixed a lost first drag in X11 editors. Clicking a control keeps
  the gesture active while the editor receives keyboard focus.
  Moving focus away still ends the edit.

## [v670] — 2026-12-26

- The [manual](https://robhanlon22.github.io/rsAirwindows/) keeps all
  navigation links available on small screens when JavaScript is off
  or fails to load.

## [v669] — 2026-12-25

- The manual now covers individual plug-ins,
  [Consolidated](https://robhanlon22.github.io/rsAirwindows/consolidated/),
  and [Meter](https://robhanlon22.github.io/rsAirwindows/meter/).
  Search expanded to include Chris Johnson’s Airwindopedia. You
  could switch between two directories and choose an AUv2 preset for
  an individual plug-in or an AUv2 or AUv3 preset for Consolidated.
  The current manual has one shared
  [effect directory](https://robhanlon22.github.io/rsAirwindows/).
- [airwindows-manual](manual/README.md) supplies the offline browser and
  web directory from one catalog. The projects share host adapters,
  native validation helpers, packaging, and release tools. The processor
  kernels, plug-in IDs, and automation mappings are unchanged.

## [v668] — 2026-12-25

- Maintainers can [rehearse a source release](CONTRIBUTING.md#numbered-builds)
  with `cargo xtask release`. A publication retry can resume a draft
  even if its tag has yet to be created.

## [v667] — 2026-12-25

- Verified changes on `main` now produce numbered source releases.
  CLAP and VST3 show the build number. Cargo and the macOS bundle
  short version use `N.0.0`. A Git checkout reports build `0`.

[v692]: https://github.com/robhanlon22/rsAirwindows/releases/tag/v692
[v688]: https://github.com/robhanlon22/rsAirwindows/releases/tag/v688
[v687]: https://github.com/robhanlon22/rsAirwindows/releases/tag/v687
[v686]: https://github.com/robhanlon22/rsAirwindows/releases/tag/v686
[v685]: https://github.com/robhanlon22/rsAirwindows/releases/tag/v685
[v684]: https://github.com/robhanlon22/rsAirwindows/releases/tag/v684
[v681]: https://github.com/robhanlon22/rsAirwindows/releases/tag/v681
[v676]: https://github.com/robhanlon22/rsAirwindows/releases/tag/v676
[v675]: https://github.com/robhanlon22/rsAirwindows/releases/tag/v675
[v674]: https://github.com/robhanlon22/rsAirwindows/releases/tag/v674
[v673]: https://github.com/robhanlon22/rsAirwindows/releases/tag/v673
[v672]: https://github.com/robhanlon22/rsAirwindows/releases/tag/v672
[v671]: https://github.com/robhanlon22/rsAirwindows/releases/tag/v671
[v670]: https://github.com/robhanlon22/rsAirwindows/releases/tag/v670
[v669]: https://github.com/robhanlon22/rsAirwindows/releases/tag/v669
[v668]: https://github.com/robhanlon22/rsAirwindows/releases/tag/v668
[v667]: https://github.com/robhanlon22/rsAirwindows/releases/tag/v667

## 0.10.1

- Fixed a macOS build error when compiling an Audio Unit without a console editor. The AU adapter now requests both AppKit features needed for `NSView`. Audio processing and plug-in IDs are unchanged.

## 0.10.0

- [Thirteen consoles](editor/README.md) now open resizable GPUI editors in CLAP, VST3 and Audio Units. Adjust controls by dragging, scrolling or typing a value. Existing sessions keep their parameter IDs, defaults and automation.
- ConsoleX has its centre-out colour strip. ConsoleH and ConsoleX2 plot peaks and zero crossings over time. ConsoleX3 blends three views and tints its dark background according to the signal. ConsoleR keeps its meter-free layout.
- [airwindows-gpui](gpui/README.md) embeds a GPUI view or scene in a host window. Direct Rust processors keep their existing dependency set. See the [verification results](VALIDATION.md#0100).

## 0.9.0

- Rust hosts can now plan delay compensation without allocating a processor. [airwindows-processors](processors/README.md#planning-a-graph) reports graph frames for factory defaults or supplied controls, including rate conversion and Madoggy’s oversampling setting.
- The [control guide](processors/README.md#planning-a-graph) explains which settings need stable compensation, which can change every frame and when the left and right channels can use separate values.
- Building from source now requires Rust 1.101.0. The native plug-ins keep their controls, defaults and IDs. See the [verification results](VALIDATION.md#090).

## 0.8.0

- Rust applications can use [airwindows-processors](processors/README.md) to link any of the 568 processors, query latency and render stereo audio without a plug-in host.
- Clean rendering works across the catalog. It removes incidental noise and output dither while preserving deliberate sounds like room tone, tape dust and dither effects. Split blocks down to one frame and reset for repeatable renders.
- 541 processors accept graph rates down to 8 kHz. Check each processor’s rate range, exact dry setting and control layout before rendering. 80 processors accept a seed, including ToTape6 for linked stereo flutter. PurestDrive accepts separate left and right intensities on every frame.
- The native plug-ins keep their existing sound, controls, rates and IDs. See the [verification results](VALIDATION.md#080).

## 0.7.0

- kCyberCity, kRockstar and kRockstar2 keep a low background sound in the room even when the input is silent. Ultralight, Ultralight2 and Ultralight3 let individual echoes ring out more strongly while limiting the combined feedback.
- These six rooms also soften extreme peaks above +18 dBFS before they can enter the delays and play back seconds later. The dry signal keeps its level.
- BigAmp, MidAmp, FireAmp, LeadAmp and the left input of CrickBass regain the moving speaker reflections heard on sustained notes. The movement keeps the same speed at different project rates.
- Point gives quiet drum hits more punch at high expansion settings. Strong peaks still ease into a limit. Leave headroom after the plug-in.
- TapeFat brings back the bass boost on the Fat side and the stronger subtraction on the Lean side. The difference is largest at Depth 3. TapeDelay keeps its existing feedback level.
- ToTape9Mono applies Input twice, as in the original mono Audio Unit. Start at 0 dB and check the level in projects with other settings. Stereo ToTape9 is unchanged.
- Eight pages in the manual now offer optional presets for the original Airwindows AU settings. New instances and saved projects keep their existing controls, IDs and defaults. The 14 effects above can sound different at the same settings. See the [measurements and preset values](VALIDATION.md#070).

## 0.6.0

- PitchNasty's record and playback heads drift past one another again, even at unison. The level on each side controls how strongly you hear the repeating glitch. Moving Grind still blends between slice lengths.
- GlitchShifter and TripleSpread switch grains in one internal sample at steady settings. High Tightness brings back the rougher edges. Window edits still fade between live readers.
- DeRez and DeRez2 recover the original shape of the softened steps. DeRez4 captures at whole intervals again, and DeRez4 and DeRez5 use the original Bass Cut subdivisions. The timing stays the same across project rates.
- PitchNasty now reports 53 frames of delay at 48 kHz and 105 at 96 kHz to align dry audio with the processed signal. At 44.1 kHz it still reports zero. Reopen the project if your host caches delay compensation.
- Existing sessions keep their controls, defaults and plug-in IDs. The seven effects above can sound different at the same settings. See the [comparisons with Airwindows and 0.5.0](VALIDATION.md#060).

## 0.5.0

- Removed rsPurestConsole4Channel and rsPurestConsole4Buss to match [Airwindows](https://github.com/airwindows/airwindows/commit/2b01569fde968f0ff7cd6c8caa0cbb5bea7eff89). rsPurestConsole4 and rsPurestConsole4Mono still offer both modes through Channel/Bus.
- The manual now lists [TapeDustFix](https://www.airwindows.com/tapedustfix/) under Noise and marks it as recommended in place of TapeDust. Both effects were already available. Their sound and controls are unchanged.

## 0.4.0

- On macOS, different AU, CLAP and VST3 plug-ins in the same process can now share identical sample-rate conversion filters. Each plug-in still works on its own. Closing the first instance leaves the filters available to the remaining instances.
- Reduced the cost of rate conversion and fast automation, especially on the ConsoleX and ConsoleH strips, short averaging filters and groove wear effects. Moving controls can now share work while others settle independently. Control ramps still advance at the original resolution.
- On an Apple M4 Pro at 48 kHz with 32-frame calls, the 570 processors together used 17.8% less time sweeping and 11.9% less time with controls held than in 0.3.0. See [measurements and exceptions](VALIDATION.md#040) for the per-effect results and remaining costs.
- Guitar stages, cabinets, EQs and modulation effects can process adjacent samples together. Stereo convolution uses a single copy of the audio history. ADClip7, ADClip8 and ADClip9 share more work across interpolation phases or skip intermediate outputs that cannot be heard.
- Mono editions hosted in stereo share control and conversion work while keeping independent channel dynamics. PrimeFIR, Silken and the shared wet and mix paths reserve shorter histories where the project rate allows.
- At 48 kHz, 328 effects now report one frame less delay. The conversion filters keep their full response. Hosts that cache plug-in delay may need to reopen the project to refresh compensation.
- Fixed a reverb timing error when the host sends negative zero. CreamCoat, kBeyond, kCathedral3, kCathedral4, kGuitarHall, kPlate140 and kPlate240 now use the same slowest subdivision for either sign of zero.

## 0.3.0

- Plug-ins prepare their conversion filters and delay buffers for the project sample rate when the host activates them. This reduces the memory used by the first instance and by additional instances.
- CLAP uses less memory for bypass. With a maximum block size of 2,048 frames, each instance saves 32 KiB.
- Reduced the CPU cost of sample-rate conversion, fast automation and long delay lines. The design rates, parameter mappings and reported delays from 0.2.0 are unchanged.

## 0.2.0

Existing projects and presets keep their plug-in identifiers, control order and saved values. **Some existing sessions will sound different.** If you need to recall a mix exactly, keep a copy of the old plug-ins and render the tracks before upgrading. Listen especially to fast automation, the length of reverb tails, pitch shifts and sessions at higher sample rates.

- AU, CLAP and VST3 handle scheduled edits, preset recall and bypass changes more consistently. The adapters reject invalid values before they reach the processing state.
- Filter changes, moving delays, monitor switches and stage selections now overlap or ramp through the transition. Stepped controls still reach their selected values.
- Corrected rate-dependent delays, modulation, filter tuning and capture timing. PitchNasty keeps the requested pitch as the read and write heads wrap. Chamber2 retains its deliberate recalled echo.
- Fixed stale audio, incorrect channel routing, unstable feedback and recovery after large or nonfinite samples.
- Each effect has a [design-rate record](validation/design-rates.csv). Controls that tracked the project rate, including some upstream sample counts and fractions of Nyquist, now keep a fixed physical calibration. Some wet paths have a bandwidth limit at the chosen rate. Timing, gain and filter changes can also increase CPU use.
- Keep host delay compensation on. For example, Edge and Creature run directly at 44.1 kHz and add 62 frames at 48 kHz or 122 at 96 kHz. Meltdown now uses a fixed 256-frame interval at 44.1 kHz regardless of the host block size.
- AU and VST3 report bounded tails where known. Fixed a Mac crash when many different plug-ins were loaded and multiple instances started at once.
- BezEQ2 now reports about 92.83 ms of crossover delay plus any rate conversion delay. Silken reports a fixed delay for the session rate. Enable host delay compensation when using either on a parallel path.
- BussColors4 shows the actual trim range of about ±25.7 dB. Fracture shows intermediate fold settings. The saved control values keep their meaning.

See [fix provenance](validation/PROVENANCE.md#audio-and-host-changes-in-020) for the original C++ sources, Rust changes and regression tests.

## 0.1.0

The first release includes all 567 effects in Chris Johnson’s [upstream Mac catalog](https://github.com/airwindows/airwindows/tree/6d87013e5091dbc907af7d62ab9451c0afb44b6e). The [three fork variants](#three-new-fork-variants) bring the total to 570. The notes below cover corrections to the original processors and issues found while developing the Rust port. Upstream ports are listed under their original names.

See the [installation guide](INSTALL.txt), [plug-in directory](https://robhanlon22.github.io/rsAirwindows/) and [validation results](VALIDATION.md).

### Control names and readouts

- Hosts show full control names and 77 labeled menus. The two channels of **RingModulator** have separate frequency labels. **Pop3** and **Pop3Mono** identify the compressor and gate thresholds. **StoneFireComp** distinguishes the controls for its two bands.
- Calibrated controls show their actual units. Other continuous controls show position as a percentage. The [manual](https://robhanlon22.github.io/rsAirwindows/) lists each effect’s controls in order, with their defaults and units.
- **ADT** shows the output ceiling at 100%. **Biquad2** shows the minimum Q of 1. **PitchNasty** and **BitShiftGain** now show the same step the processor selects at rounding boundaries.
- AU menus support named selections and scheduled changes. Fixed a Mac build problem that could prevent hosts from loading a plug-in with a menu.

### Plug-in formats and builds

- All 570 effects build as CLAP and VST3 on macOS, Windows and Linux, plus Audio Units on macOS. Each file or bundle contains one effect.
- `cargo xtask package` and `cargo xtask verify` select every per-effect format. Choose `clap`, `vst3` or `au` for one format. On macOS, `both` selects AU and VST3. The packager checks the destination before replacing a native file and leaves other VST3 architectures untouched.
- A manual CI run builds the full catalog. Pull requests and pushes to main check eight effects per platform.
- CLAP follows sample-offset automation and delays the bypass signal to match the processor. Edits that cancel at the same sample leave gain ramps intact. Changing rsMadoggy’s Oversampling takes effect when the CLAP host reactivates the plug-in and updates its delay compensation.

### Audio safety and automation

- **Pressure4, Pressure4Mono, Pressure5 and VariMu** could stay quiet after a peak during a Speed change. Where the gain detectors alternate, every other sample could come back at a different level, adding a second pitch to a steady tone. A single peak can no longer set an arbitrarily long recovery time. The same fix protects **Thunder, Pop, BlockParty and PurestSquish** after extreme overloads.

- **Dynamics2 and Dynamics2Mono** could chop up a steady signal above the gate threshold. At high sample rates the gate could also stay partly closed. It now opens fully and closes within seven seconds below threshold, even with Attack and Release at their defaults.

- **DeNoise** could stay muted when you turned down a band after it closed, especially at zero Speed. Setting a band threshold to zero now restores its full level immediately.

- **SoftGate and SoftGateMono** could leave a DC offset after a quiet signal faded out. The filter now releases its last sample as the gate closes.

- **Slew2, Density2, MultiBandDistortion and DeNoise** now clear tiny residual values that could persist during quiet passages.

- **TapeDust and TapeDustFix** use less processing time. TapeDust still varies the level of the current sample. TapeDustFix still blends earlier samples into the output.

- **BigAmp, MidAmp, FireAmp, LeadAmp and CrickBass** could add a faint extra pitch to a sustained tone. The speaker reflections now stay at fixed delays. In CrickBass this change affects only the bass amp on the left input.

- **BigAmp, MidAmp, LilAmp, FireAmp, LeadAmp and GrindAmp** could burst into noise after an overload, even if you had Output and Dry/Wet at zero while the signal was loud. Raising both controls could reveal the overload stored in the cabinet. The cabinet now softens the dry feed above about +6 dBFS before blending it with the amp. The dry signal at the output keeps its original level.

- **BigAmp, MidAmp, LilAmp, CrickBass, GrindAmp and LeadAmp** could keep ringing after an extreme overload. The preamp now softens its input above about +18 dBFS. This also reduces the burst when opening Tone after an overload in BigAmp, MidAmp and LilAmp.

- **BigAmp, MidAmp, LilAmp, FireAmp and LeadAmp** could bring back old audio after the input fell quiet. This could happen when raising Tone, raising Output on models with speaker reflections, or raising Gain in FireAmp and LeadAmp. Each channel now lets its slowest filters discharge after the first 2,048 quiet frames.

- **Desk, Desk4, TransDesk and TubeDesk** could build up a DC offset on repeated ramps. The signal could stay loud after the input stopped. In Desk4, turning Overdrive down could expose the offset as a sudden burst. The console stage now releases the excess as the input falls. Watch the output level with High Choke turned up.

- **Desk4** could send two large spikes through the next quieter signal after an overload with High Choke low. The delayed correction now tapers off for extreme changes between samples. The output still allows peaks above full scale.

- **Dark and Beam** could turn a quiet signal into a loud step when you changed Bit Depth or Resolution Loss. Switching to a coarser setting now starts with a fresh rounding history. With 16-bit selected, a steady input near −78 dBFS could jump to −18 dBFS when Resolution Loss went from 0% to 75%.

- **Dark, Beam, Monitoring2 and Dark mode in Mastering, Mastering2 and MasteringMono** could hold a step as a signal faded into low background noise. Each channel now releases the old step after 2,048 consecutive samples below half an output step at the quantizer. This can make the end of a fade quieter.

- **Output dither** could add a small pulse of noise when a signal faded to zero. On a 32-bit render, that noise could keep a sensitive compressor working after a gate closed. Dither now leaves samples alone when they round to zero. This also applies to processors that dither on a 64-bit render. Check the level after a gate reopens if the next compressor has a very low threshold. The signal can come back much louder. Noise generators and the stepped levels at high Offset Exponent in DitherFloat still work.

- **Pop3, StoneFireComp, ConsoleXPre, ConsoleXChannel and ConsoleXBuss** could keep turning both channels down after just one side crossed the compressor threshold. Quiet audio now recovers at the selected release speed. Check levels with fast attacks and slow releases.

- **Pop3, Pop3Mono, StoneFireComp, ConsoleXPre, ConsoleXChannel and ConsoleXBuss** could turn down new audio after silence if you raised a very low compressor threshold. The internal noise that triggered compression could also hold the gates open in Pop3, Pop3Mono and ConsoleX. At a threshold of zero, the gate still opens for any nonzero input to its detector.

- **ToTape7, ToTape8, ToTape9 and their mono versions** could bring back a buzz or a low thump when repeatedly moving Bias away from center or Head Bump up from zero during silence. The stages now release the old signal on each quiet channel. Turning Tape Drive or Input all the way down also works. Brief changes still preserve the tail.

- **ShortBuss** could turn a loud, steady input into a much louder, one-sided signal at high positive Feedback. The feedback now preserves polarity, including during overload on the reverse setting. Returning Feedback to zero also lets the old distortion fade. Positive settings can still raise peaks above full scale.

- **ConsoleHBuss, ConsoleX2Buss and ConsoleX2Channel** could suppress both channels when you lowered Threshold after leaving it at 1. A long bypass or repeated brief changes during silence now clear the old gain reduction. Short bypasses retain it.

- **PurestSquish** could leave one side of a stereo signal much quieter after lowering Bass Bloom to or near zero. The old bass estimate now releases as the detector cutoff approaches zero.

- **Creature** could produce a loud burst in silence when you repeatedly lowered and restored Depth at high Drive. After 2,048 quiet samples, the stages skipped on that channel now forget the old signal.

- **Pear, Pear2, AverMatrix and EverySlew** could bring back an earlier sound when you raised Stages or Depth after briefly returning to higher settings during silence. Short changes still keep the filter tail.

- **GrooveWear, CrunchyGrooveWear and Disintegrate** could replay part of a transient after repeated changes to Dry/Wet, Depth or Layers. The channel carrying continuous audio keeps its history.

- **MV and MV2** could replay an earlier echo when you raised Depth again or bring back a pulse when you lowered Brightness after a long gap. Brief changes still preserve the tail. Feedback can still sustain a real input.

- **PocketVerbs** could feed an old sound back into the reverb when you switched from Tiled, Room or Stretch to Zarathustra. Zarathustra now uses the most recent audio.

- **kRockstar2** could bring back a burst of the old reverb when you raised Distance after the tail had faded. The returning filters now start from the current level.

- **EQ and CStrip** could replay old audio when fast automation switched a filter or tone band on every second or third sample. CStrip could also alternate between two gain levels after rapid changes to Compression. Only the parts of the filter or compressor that missed the signal now pick up from the active ones.

- **CStrip2** could bring back an old bass sound when Compression started alternating between EQ filters again. In both strips, cycling Bass with the input cut by Gate or Highpass now lets the old sound fade.

- **BiquadOneHalf, Baxandall, Baxandall2, Baxandall3 and DubPlate2** use two filters on alternate samples. An edit lasting one sample could cut off the other filter’s tail or bring back a bright tick. Each filter now follows only the settings it actually uses.

- **XRegion, ZRegion and ZRegion2** preserve the ringing of briefly bypassed bands. Moving Last Frequency while Filter Depth was down could change the tail even after you put Last Frequency back. The first time you raise Filter Depth, unused settings no longer reduce the level of the active band.

- **Dynamics and DynamicsMono** now pass an attack that starts above zero. A mostly one-sided signal with occasional changes of sign could make quiet audio much louder after silence. Both halves of the compressor now recover.

- **CStrip, Dynamics, DynamicsMono, PointyGuitar and PunchyGuitar** keep a steady signal just above the gate threshold from repeatedly fading out and coming back. On CStrip, treble boost can no longer let audio through a closed gate.

- **Logical4** could turn silence into a loud burst after a sustained negative signal. Each compressor stage now bounds the boost it stores when the waveform changes sign. Both halves recover during silence, even if Ratio briefly brings a stage back in. A lower processing rate also clears the influence of samples outside the shorter power-supply window.

- **Acceleration2** could produce a loud burst during rapid changes to Limit, even on a steady tone. The smoothing filter now adjusts its stored state when the cutoff changes. Lowering the sample rate also clears samples outside the detector’s shorter window.

- **Rust processors** now keep filter tails stable through repeated sample-rate changes in the ultrasonic and infrasonic cuts, Console8, Pressure5, Coils2, Focus, Srsly, the Y and Z filters, PurestWarm2 and Shape. See the [offline measurements](VALIDATION.md#alternating-sample-rates).

- **CreamCoat, kBeyond, kCathedral3, kCathedral4, kCosmos, kGuitarHall, kPlate140 and kPlate240** keep recent reflections when you change processing resolution. Raising it after a long pause no longer replays old audio through the predelay or bass path.

- **Reverb, Console7, ConsoleH, MackEQ, Mackity, PurestConsole2 and SmoothEQ3** carry filter state safely between sample rates in the Rust processors. Repeated rate changes could amplify residual filter output even with silent input. **kChamberAR, kCathedral, ClearCoat and CloudCoat** also drop stale samples when the rate changes.

- **Smooth** releases the reduction from a previous passage when you turn Smooth down to zero or close to it. **Preponderant** keeps the stereo image centered when identical signals return on both channels after silence.

- **ADT** settles on the same delay tap whether you glide there or start there. **SubTight** drops old bass in the quiet channel when you move Steepness repeatedly across a stage boundary.

- **curve, curvemono and Recurve** regain level on quiet material after an overload drives their gain to the bottom of its range. **kPlateA through kPlateD** also recover at the input. On those plates, **kCathedral** and **kChamberAR**, either side of the reverb can recover after a strong reflection. Gain returns slowly under new material so the old tail stays quiet.

- **Biquad2** keeps a high-Q sweep from building a tone on silence. Changing Filter Type while the filter rings preserves the existing tail. Highpass and Notch no longer fade out at the top of the Frequency knob.

- **kCathedral3 and kGuitarHall** stay quiet when you move Rate Reduction quickly on an empty track. **kPlate140 and kPlate240** let a DC offset fade after a polarity reversal at maximum Feedback.

- **kPlateA, kPlateB, kPlateC, kPlateD, kPlate140 and kPlate240** keep recent reflections when you change the predelay. Reopening it after a long silence no longer replays audio from before the pause.

- **NonlinearSpace** keeps the taps of each comb filter together when you shorten the room with Internal Rate. Returning to a larger room after a long silence drops old echoes. Turning Treble all the way down releases the previous sound.

- **CreamCoat, CrunchCoat and NonlinearSpace** can still sustain reflections at maximum feedback. They no longer build up a steady offset from silence. **CrunchCoat** follows Rate Reduction changes even after a loud passage has pushed the reverb clock ahead.

- **Infinity and Infinity2** no longer build up sound on an empty track when you move Damping quickly. Shrinking and reopening the room drops old samples while recent reflections continue.

- **BrightAmbience2** can shorten a dense cluster without a burst. **BrightAmbience3** no longer restarts a drone from a filter residue after a long pause. Full feedback can still sustain the input signal in BrightAmbience3 and **Echojam**. **ADT** no longer records amplified noise at very low Headroom settings.

- **Console5Channel, Console5DarkCh and Console5Buss** shed the DC offset left by an overload. **Channel5** carries only the last rounding error into the next sample and clears it when you mute Output.

- **Monitoring, Monitoring2 and Monitoring3** start with a fresh quantizer when entering or leaving 16-bit Output. Sub Bass and Voice Trick stay quiet on silence. In **Monitoring2 and Monitoring3**, Small Speaker Right and Small Speaker Left keep the unused speaker silent. **Monitoring3** and the **Mastering** family keep a sustained tone from building up a large alternating error. The Mastering editions and **Righteous4** no longer replay a correction after floating-point output.

- **RawGlitters, RawTimbers and NotJustAnotherDither** keep background noise from becoming loud steps at coarse Resolution Loss settings. Several quantizers now preserve exact codes and take adjacent steps around zero. **DitherFloat** keeps the largest finite float when dither would push it past the limit.

- **ConsoleH and ConsoleX2** release old EQ tails between short bursts of automation. Their preamp and channel versions also forget old tape samples, and ConsoleH clears the idle crush bands behind EQ Blend.

- **Apicolypse, Calibre, Cider, Crystal, Elation, Luxor, Neverland and Precious** let the old preamp tail fade even if you keep switching the coloration on during a pause. **Air2 and Energy2** release idle bands on the quiet channel while the other channel carries audio.

- **PitchDelay** and **BrightAmbience3** no longer start a loud tone from digital silence. A very quiet sound can still start a sustained tone at high feedback. **MV** and **MV2** no longer build a DC offset from silence at zero Depth and maximum Feedback.

- **PitchNasty** keeps expired grains from returning when you change Grind or raise the sample rate. Maximum feedback still sustains incoming audio and stays quiet on silent input.

- **Overheads** releases gain reduction when you turn Compression down to zero or keep both inputs quiet for long enough, even with low background noise.

- **AutoPan** starts at the selected speed. **Slew4** keeps its smoothing windows in step on long sessions. Slew4 and Slew4Mod let the detector settle completely on a constant input.

- **Aura** stays quiet when you automate Voicing or Dry/Wet over silence. At maximum Voicing, turning the wet signal back up after a pause no longer brings back a high ringing tone, even if a little noise comes through during the pause.

- **ButterComp, ButterComp2, CStrip and CStrip2** recover on both halves of the waveform during a long silence. Turning Compression down to zero on either ButterComp now releases the previous gain reduction even with continuous input.

- **EQ, CStrip and CStrip2** let residual audio fade when automation briefly brings a filter back during silence. The strips also release a bypassed compressor. CStrip’s gate can close between brief returns.

- **SmoothEQ and SmoothEQ2** no longer amplify the filter tail when you move the crossovers rapidly. **SmoothEQ2** also releases a held offset when you turn Low Mid Frequency and Bass Frequency all the way down.

- **ZBandpass2, ZHighpass2, ZLowpass2, ZNotch2 and ZRegion2** let unused filter stages fade during silence even when Filter Depth briefly reopens them. The first stage keeps running.

- **BiquadHiLo, SlewSonic and Channel9** let a quiet channel fade when automation keeps briefly switching filters back on. An active channel keeps its filter history.

- **kCathedral4 and kGuitarHall2** let you turn Filter back down from maximum after silence without hearing audio from before the gap.

- **SoftClock, SoftClock2 and SoftClock3** keep subdivisions together over long takes. Carrying the fractional sample time between beats prevents drift of up to one sample per pulse.

- **SoftClock, SoftClock2 and SoftClock3** clear the downbeat accent when you select 0 (Unaccented) in Pattern. The underlying pulse still follows Accents or Flavor.

- **kAlienSpaceship, kCathedral5, kGuitarHall2, kStation and kWoodRoom** retire old early reflections when you move Position. Returning to an earlier position after a long silence no longer repeats old audio.

- **MatrixVerb and Reverb** keep old audio out of the predelay and the modulated taps after a large room has been closed down for an extended silence.

- **Ultralight, Ultralight2 and Ultralight3** let you turn the predelay back up after a long silence without hearing audio from before the gap.

- **Chamber, Verbity and Verbity2** keep recording as you shrink the room. Enlarging it after a long silence no longer brings back old echoes. Chamber2 keeps its intentional glitch effect.

- **CreamCoat, kBeyond, kCathedral3, kCathedral4, kCosmos and kGuitarHall** let you lengthen the predelay after a long silence without bringing back old audio. Short changes keep the recent audio.

- **GalacticVibe, Galactic, Galactic3, MatrixVerb and Reverb** keep both interpolation samples aligned when a modulated delay lands just below a whole sample. A rounding error could play a transient twice.

- **Density, Density2, Edge, MultiBandDistortion, XNotch, DubSub2, ConsoleX2Channel and ConsoleX2Pre** lower the noise used to prevent denormals. At high gain the previous level could produce a tone or hiss when both inputs were silent.

- **DubSub2, ToTape7, ToTape8, ToTape9 and their mono tape versions** keep a change of Head Bump Frequency from turning a steady input into a low-frequency transient. The two band-pass filters now carry their state into the new tuning.

- **ConsoleR and ConsoleRMono** calculate EQ gain from the current frequency and Q as the knobs move. A sweep could take a quiet tone above full scale even when the filter started empty.
- **ConsoleXPre and ConsoleXChannel** keep the high-pass and low-pass filters quiet during repeated cutoff changes, even when the host holds one value for several hundred samples.
- **MidBump, ConsoleR and ConsoleRMono** prevent a burst when frequency and resonance change together. The filters could amplify silence or a quiet tail to eight times full scale.
- **BiquadStack, Parametric, Exciter and the three ConsoleX EQs** keep fast automation from starting an oscillation on silent tracks. BiquadStack still moves through the intermediate frequencies over each block.
- **Channel9 and SlewSonic** stay quiet when you switch console models or sweep Mute rapidly. Repeated changes could trigger a burst with both inputs silent.
- **Logical4** lets the supply recover in compressor stages that Ratio has switched off. Restoring a stage could otherwise change the gain when input resumed depending on the exact length of the pause.
- **PowerSag and Desk4** let the supply recover when Speed or Frequency changes during silence. An overload at the edge of the new window no longer affects the first sample after silence.
- **Cabs and BussColors4** adjust their level detectors when Cabinet Size or Console Type changes the averaging window. An earlier peak could otherwise change the response after a long pause.
- **Cabs** computes both speaker responses together. With Intensity at zero it keeps recording the input and skips the tap calculations.
- **Cabs** no longer generates a bass signal from silence at high Off Axis settings. The resonance now decays symmetrically on quiet signals. Room Loud keeps its different rise and fall rates.
- **Holt and Holt2** clear tiny filter values when repeated retuning would otherwise push unused stages into the subnormal range.
- **AngleFilter, ConsoleX3 and ConsoleX3Mono** release inactive filter stages during sustained silence. Brief pulses of filter depth could keep bringing back old audio.
- **ConsoleX3 and ConsoleX3Mono** keep the low-pass fully bypassed at its maximum cutoff. They also skip interpolation when the controls are stationary.
- **Dynamics3, ConsoleX3 and their mono versions** let the compressor release while the threshold is at bypass. Turning inverse compression back on after a long pause could produce a loud transient. Inverse compression also uses a lower noise floor to avoid hiss on silent channels and after loud passages.
- **Dynamics3, Dynamics4 and their mono versions** start with unity gain after reset. Previously full compression could mute the first sample.
- **ConsoleX3Mono** fixes runaway gain on sustained negative signals. The compressor measures magnitude on each independent channel. Watch the output level with a low threshold and a partial wet mix.
- **BigAmp, FireAmp, GrindAmp, LeadAmp, LilAmp, MidAmp, CrickBass, ZAcidLowpass and ZOutputStage** reduce the hiss that high drive could bring up on a silent track.
- **Chamber, Galactic and Galactic3** let a closed filter release the last sample. Moving Lightness or Darkness to an endpoint in Chamber could previously leave a full-scale DC offset even with Decay at zero. Both Galactic effects had a similar problem at minimum brightness.
- **Desk4, TransDesk and TubeDesk** let the first peak leave the power supply detector on time. Previously, one sample per trip around the buffer could change the response to later input.
- **LRConvolve, LRConvolve2, SweetWide and SquareRoot** keep silent inputs quiet. In particular, a loud signal on one side can no longer turn silence on the other side into a burst in both outputs of LRConvolve2.
- **RingModulator and RingModulatorMono** keep silence quiet at high Soar. A fixed carrier frequency now gives the same modulation across host buffer sizes. The carrier keeps running while the input is silent or the mix is dry.
- **BitGlitter** rounds a held pair of samples once and reuses it until the next capture. This reduces CPU use, especially at high Glitter settings.
- **TakeCare** lets the modulation settle fully when Depth reaches zero. The oscillator keeps moving so that raising Depth again starts at the right phase.
- **DeBez, DeRez3, Pockey, TakeCare and ZAcidLowpass** keep the same sample timing across buffer sizes when the controls are steady. Previously a rounding error could move a capture or an echo by one frame.
- **TapeDelay2** keeps Flutter moving after a large input spike. The oscillator now wraps even if the input advances it by several cycles at once.
- **PitchDelay** shares its moving heads across both channels while keeping their echoes independent. **TapeDelay2** skips the flutter calculation at zero depth. Both delays retune their filters only when the tape moves.
- **PurestGain and PurestFade** return to bit-exact unity after a gain or fade move. A fully muted float channel stays silent, including at the end of a long fade.
- **Holt and Holt2** let the filter decay on a silent channel when Poles briefly reopens the filter. Only the last active pole needs a dry/wet mix.
- **FastDistance, Ultralight and Ultralight2** start long-idle distance stages at the incoming signal level. Raising Distance after a long break no longer brings back the previous sound.
- **PhaseNudge** starts at the loaded setting and moves smoothly between the ends of the dial. A return from zero to maximum delay no longer replays old audio.
- **Compresaturator** could stay much quieter after a high Drive setting, even after silence, quiet background audio or a stretch with Clamp off. Once the loud signal leaves the detector window, it no longer holds the level down. At maximum Expand the 5,000-sample window also retires the oldest peak before overwriting it.
- **LRConvolve3** lets the gate close after a loud trigger. A silent channel no longer produces a hiss when the other channel carries audio. **ADClip7** fades leftover bass when Enhance closes, including in Clip Only mode.
- **DeBess and DeEss** clear residual audio when Filter or Frequency closes. **DeBess** now follows the recent signal as Sharpness narrows and widens. It also avoids rebuilding the whole detector history for each sample.
- **DeRez4 and DeRez5** could replay a sound when you brought Brightness, Bass Cut or sample-rate reduction back in. The fix covers a long bypass and repeated brief changes during silence. A slow clock keeps the sample it is holding. DeRez5 takes the first new sample on time when reduction resumes.
- **Air2 and Energy2** discard a band's old audio after 2,048 idle frames. A short pause still holds the band's response. This also covers changes between processing steps at high sample rates.
- **AngleEQ**, **ChimeyGuitar**, **ChimeyGuitar2**, **PointyGuitar** and **PunchyGuitar** let residual audio decay on a silent channel even if brief cutoff changes keep reopening the filter. The other channel keeps its full response.
- **DigitalBlack, PointyGuitar and PunchyGuitar** let a positive first attack open the gate. The two guitar effects also keep the noise floor low while a gate closes after a loud peak.
- **ChimeyGuitar and ChimeyGuitar2** release the previous compression when all stages have been off for 2,048 frames. This keeps the compressor from damping the next attack.

- **Channel9** clears bypassed ultrasonic filters before a desk change can replay stored audio. **Apicolypse, Calibre, Cider, Crystal, Elation, Luxor, Neverland and Precious** clear the old response after 2,048 frames with personality at zero. Short pauses retain the response.
- **Highpass2 and Lowpass2** track each alternating filter bank separately. A one-frame change to Poles can no longer bring back audio from the other bank.

- **CStrip and CStrip2** keep the compressor from applying extreme gain when a sustained signal changes polarity.
- **Weight** keeps repeated Frequency moves from turning silence or a single impulse into a loud tone.
- **Ultralight** keeps its infinite sustain with Damping at zero and prevents the wall filters from amplifying the tail on each pass. **Ultralight2 and Ultralight3** let the room decay while you monitor Predelay Index with Damping at zero. All three soften strong feedback. Leave headroom on the return for long, loud tails.
- **FastDistance2 and Ultralight3** release the previous sound as Distance reaches its maximum.

- **ButterComp and ButterComp2** no longer apply extreme gain when the waveform changes polarity after sustained one-sided input. **Dynamics3Mono** now responds equally to positive and negative signals.
- **BrightAmbience** preserves polarity when many taps reinforce each other. The wet return softens above twice full scale. Fully dry blocks skip the sum and keep recording the input. **BrightAmbience2** lets old echoes fade when Feedback closes. **Verbity** releases stored output at full Darkness.

- **TapeDelay** no longer starts an echo from silence at high Feedback or replays a discarded sample when the delay grows. Real repeats can still build up. **TapeFat and TapeDelay** count the current sample in the average, preserve each tap across the buffer wrap and handle louder inputs without reversing polarity.
- **ChimeyGuitar and ChimeyDeluxe** keep high EQ boosts from turning input noise into a tone on a silent track.

- **ChimeyGuitar, ChimeyGuitar2, PointyDeluxe, PointyGuitar, PunchyDeluxe and PunchyGuitar** let bypassed EQ stages decay after silence even when short bursts of drive keep reopening them. ChimeyGuitar also holds Speed steady across host buffer sizes.
- **ToTape5** no longer replays old head resonance after rapid Fatter changes leave a delay slot untouched.

- **ADClip9** keeps quiet samples quiet at low Noise. Changing Boost, Match Gain or Mode no longer applies the new gain to the previous sample. The one-frame delay stays the same.
- **Pockey** no longer turns silence on either channel into a constant offset at coarse Resolution settings.

- **XHighpass** can close and reopen the limiter with Filter Depth at high Target Frequency without starting a sustained tone. In the original X and Z filters, including XRegion and ZRegion, a briefly enabled stage can no longer replay stored audio indefinitely. The original Z filters and both Region effects feed less noise into high gain.
- **Dirt, Edge and Isolator** keep rapid cutoff changes from turning silent input into a loud tone. **XRegion and ZRegion** account for the gain of later bands when First Frequency or Last Frequency moves. Leave headroom when several bands line up at low frequencies.
- **Infinity, Infinity2 and MatrixVerb** keep the reverb tail through fast Filter sweeps without the burst that could accompany a large cutoff change.

- **BigAmp, CrickBass, FireAmp, GrindAmp, LeadAmp, LilAmp and MidAmp** keep the six internal filters stable during fast Tone changes. FireAmp and LeadAmp now open the power-stage tone filter over up to 8 ms to prevent a jump when the preamp is already driven. Lowering Tone still takes effect immediately.
- **The Y and YNot filters, ZBandpass2, ZHighpass2, ZLowpass2 and ZNotch2** keep cutoff changes from generating sound on a silent channel. The four Z filters also reduce the noise fed into high gain.

- **BiquadHiLo, BiquadNonLin, BiquadPlus, PitchDelay and TapeDelay2** keep a quick filter sweep from starting a loud oscillation on a quiet or silent track. BiquadNonLin now fades both outer taps when switching Filter Type.
- **ZRegion2** keeps the filter tail from jumping in level as the bands move apart and reduces the noise that high gain could amplify on silence. Widely spaced bands with high Filter Depth can still overload on live input.

- **Dattorro, Donut and Suzan** stop rapid cutoff and resonance changes from building up a loud tone on a silent input. Closing Frequency in Dattorro or Suzan now lets the filter tail decay.

- **Holt and Holt2** keep rapid Frequency and Resonance changes from turning quiet input or even silence into a loud tone. A sustained signal can still overload the filters at high resonance.

- **Coils2** keeps the filter and hysteresis levels consistent when Saturation or Resonance moves. Lowering Saturation could push even a very quiet tail past full scale.
- **DarkNoise** no longer turns a downward Frequency sweep into a burst or a persistent offset. A maximum random draw now replaces the last active sample.
- **Distance** keeps the tail of a sound from jumping in level when Distance increases. High settings can still add substantial gain to incoming audio.

- **XBandpass, XHighpass, XLowpass, XNotch, ZBandpass, ZHighpass, ZLowpass and ZNotch** keep filter ringing from jumping in level when you sweep the cutoff. XBandpass also stays quiet on a silent channel at high Filter Depth. These filters can still overload with strong drive.

- **Biquad, BiquadDouble, BiquadOneHalf, BiquadStereo and BiquadTriple** keep the filter tail at a more consistent level when Filter Type, Relative Frequency or Q changes. A quiet signal could previously turn into sustained clipping. Fixed filter settings sound the same. High Q can still overload the double and triple filters.

- **Preponderant** keeps the three filters ringing at a controlled level when you sweep Narrow Frequency, Medium Frequency, Wide Frequency or Narrow Band Q. A change as the input stopped could produce a loud burst during silence. Fixed settings retain the original response.

- **BigAmp, FireAmp, GrindAmp, LeadAmp, LilAmp, MidAmp, Doublelay and StereoDoubler** mix the dry signal at the host rate. At 88.2 kHz and above, the dry path could miss short attacks and shift high frequencies down in pitch. The six amp models still apply Output to both paths.
- **SampleUndelay** now delays the dry signal by the 50 ms reported to the host. With delay compensation on, blending in dry no longer adds a copy 50 ms early. The zero offset also stays aligned at rates such as 46,560 Hz.

- **GlitchShifter and TripleSpread** keep a single attack at neutral pitch and no longer replay old audio when Tightness changes. Both readers follow fractional delays continuously. Loud high-frequency signals could trigger an escalating prediction even with feedback off. Overloaded taps now soften above full scale.
- **GlitchShifter** tunes Note in equal semitones. Trim keeps its original response with Note at zero and bends the selected interval by the same ratio at every Note. At the lowest settings playback slows to a quarter speed.

- **StereoDoubler and Doublelay** play one attack per voice at startup. With Detune centered, an unintended second copy could appear about 52 ms later at 44.1 kHz. A pitch change now fades between two complete taps. The rising voice still starts later than the falling voice when Detune is off center.
- **Doublelay** rejects DC in the feedback loop and softens loud returns. Full Feedback with short delays could turn a quiet input into a growing tone or offset.
- **Chorus, ChorusEnsemble, Doublelay, Ensemble, GlitchShifter, StereoChorus, StereoDoubler, TripleSpread and Vibrato** use less high-frequency boost near Nyquist. The former boost could leave a DC offset after a loud high-frequency signal or cause a burst when moving Dry/Wet.

- **DeCrackle** now reports a fixed delay for each sample rate, about 2.25 ms. Moving Window can no longer skip a sample or replay old audio. Maximum Window still catches clicks and releases after them. Surface treats both polarities alike, which removes a DC offset on quiet and one-sided material. Dry/Wet at zero still plays just the removed clicks.

- **Isolator2, Isolator3, ConsoleHBuss and ConsoleXBuss** keep filter energy under control during fast sweeps. A cutoff change as the input stopped could produce a burst hundreds of times above full scale. The filters retain their response at fixed settings.
- **Baxandall, Baxandall2, Baxandall3 and DubPlate2** keep the two alternating filter banks at the correct level when a shelf moves. Baxandall2 still offers up to 24 dB of boost. Leave room for peaks.
- **Discontinuity, Distance3, ConsoleXChannel, ConsoleXPre, ConsoleXBuss, kCathedral3 and kGuitarHall** preserve the level of delayed samples when Operating Level changes. Lowering it used to amplify an earlier sample by the entire gain change. The same fix applies to Tape Drive in **Discontapeity, ConsoleHChannel, ConsoleHPre, ConsoleX2Channel and ConsoleX2Pre**.

- **BezEQ2** no longer amplifies delayed highs when Mid rises from near zero. Across [72 changes to Mid](VALIDATION.md#bezeq2-band-levels), the largest peak fell from 5,446.596 to 0.250431. Mid at zero leaves Treble audible. Moving the crossovers can no longer bring back audio from a previous delay setting.

- **ADClip8** reports six samples of latency in every mode. Changing Mode can no longer drop frames or replay audio from a deeper clipping stage. Boost, Ceiling and the gain correction in Gain Match mode follow the frame that entered the plug-in. Mode remains automatable.
- **Pop2** delays the dry signal by one sample to line up with the clipped signal. Half mixes now retain high frequencies. The host sees one sample of latency, including at full dry.

- **StudioTan** keeps the pending audio at its original level when switching between 16 and 24 bits. A quiet input could cause a full-scale click. Studio Tan and Dither Me Timbers now measure rounding error against the original sample, so Dither Me Timbers no longer drifts on steady signals. Not Just Another Dither now delays the output by one sample to align all six choices.
- **Ditherbox** no longer sends a stored Paul dither value into SlewOnly or Silhouette. Switching modes on silence could produce a full-scale click. **Monitoring**, **Monitoring2** and **Monitoring3** also use consecutive input samples for Slew and clear inactive listening paths when selected again.

- **HipCrush, ConsoleHChannel and ConsoleHPre** no longer turn digital silence into loud steps in the positive Crush range. Quiet *audio* can still become loud. Lower the monitor level before raising Crush.
- **ConsoleH and ConsoleX2** clear stored audio after extended EQ or Tape Drive bypass. ConsoleH also clears the inactive EQ bands when EQ Blend is down. **ConsoleX2 and X2Buss** release the lowest crossover near zero. Fast frequency changes in those crossovers and the Crush bands no longer build a tone from silence. Leave room for boosted transients during automation.

- **ToTape9Mono** applies Input once, before the encoder. The original mono AU applied it twice. On a [quiet tone](VALIDATION.md#tape-controls-across-pauses-and-changes-in-drive), the Rust port measured about 28 dB louder at −28 dB Input and 12 dB louder at −12 dB. Unity gain is unchanged. Above 0 dB the level and saturation fall.
- **ToTape7, ToTape8 and ToTape9**, including mono, no longer replay old audio when Flutter, Bias or Head Bump returns after a long pause. ToTape7 also tracks the signal with Encode Amount or Decode Amount turned down. **TapeBias** and all six tape processors release a lingering DC offset at low Bias. Very quiet tails can change.

- **BassAmp, Deckwrecka, FromTape and ToTape5** release old bass and DC offsets during pauses. Moving FromTape’s Softer or Weight to maximum could hold an offset indefinitely. BassAmp's Dub and Sub and ToTape5's Fatter could bring back old bass content. In very quiet passages the bass decay is shorter. Check levels before playing ToTape5 at high Louder and Fatter settings.

- **BassKit** releases both resonators and their filters when the input stops. Raising Bass Output and Sub Output after the input stopped could produce a louder peak in the pause than during playback. High Sub Output settings still need headroom.
- **FathomFive** tapers the DC correction near silence. Quiet signals keep their polarity and the processor can settle to zero when Root Note and Sub Octave are down.

- **DubSub** now uses signed Grind Output, Bass Output and Sub Output in both precisions. The fully wet default is silent. Center mutes a band and turning left inverts it.
- **DubSub and DubCenter** release the bass and octave when the gate closes. At minimum voicing the resonators could keep oscillating at extreme levels. The resonators now limit feedback internally. High drive and output settings can still clip downstream.
- **VerbTiny** restores the missing 6.02 dB of wet gain in double-precision processing. Leave headroom on a fully wet return. **Lowpass2** now stays closed at zero cutoff regardless of Soft/Hard in double-precision processing.
- **DustBunny** reads the same float bits at both precisions. When processing 32-bit float input at double precision, it used to drop every sample. **Tape** now applies negative Slam before filtering at single precision. **Compresaturator** uses the displayed Expand window in both precisions, from 50 to 5,000 samples. At single precision the default window increases from 625 to 1,250 samples.

- **PitchDelay** updates Feedback as the heads move. **kCosmos** starts the reverb clock at the loaded Rate Reduction setting. Changing the host buffer size could change repeats or the first reflections at steady settings.
- **NonlinearSpace** measures 256 frames at a time. At zero Nonlinearity the decay is unchanged. With positive or negative Nonlinearity, the feedback calculation runs independently of the host buffer size.

- **Golem** records each microphone separately, including at zero Offset. **Wider** keeps recording the side signal when Width and Center match. Check any automation that crosses these settings.
- **ChorusEnsemble** no longer repeats the input about 185 ms later at 44.1 kHz when Range is near zero. **StereoEnsemble** reads all twelve taps from one stereo history, so increasing Depth can no longer bring back old audio.
- **TakeCare** interpolates across the buffer boundary and clears newly opened slots as Buffer grows. **Disintegrate** keeps recent samples as Buffer Size changes, retires idle layers after 2,048 frames and lets a closed Filter release DC.

- **SubTight** scales its bass history when Steepness adds stages. A quiet signal could trigger a much louder thump on the next slope change. High Trim can still drive sustained bass above full scale.
- **AverMatrix** records all ten taps even at a narrow Average setting. Widening the filter now uses recent samples. **ClearCoat** lets the last traces of bass decay to zero.
- After 2,048 inactive frames, **AngleFilter**, **AverMatrix**, **BiquadHiLo**, **Creature**, **CrunchyGrooveWear**, **EverySlew**, **GrooveWear**, **Highpass2**, **Holt**, **Holt2**, **Lowpass2**, **Pear**, **Pear2**, **SlewSonic** and **SubTight** discard old audio before bringing a stage back into the signal.

- **Capacitor**, **Capacitor2**, **VoiceTrick** and **Tremolo** keep the same smoothing speed when the host splits a buffer. **AngleFilter**, both **Capacitor** versions, **VoiceTrick** and **CStrip2** let old audio fade out when a cutoff closes.
- Lowering and later raising Filter Depth could replay stored audio at full volume. The **X** and **Z** bandpass, highpass, lowpass, notch and Region processors, including the second-generation **Z** filters, now forget a stage after 2,048 inactive frames. Short changes still preserve feedback.
- **CStrip**, **CStrip2** and **EQ** discard stale filter or detector state after a long bypass. **CStrip** opens its gate on either polarity when the signal starts and keeps recording into the delay at zero Time Shift. Check the gate on the first transient and listen for changes when automating Time Shift.

- **Dattorro**, **Donut**, **Fracture2**, **Suzan** and **ZAcidLowpass** now start muted when Output is zero. **Galactic2** starts fully wet when set that way.
- **AngleFilter**, **ChimeyGuitar**, **DeBez**, **DeRez3**, **Pear2**, **Pockey**, **PurestDualPan**, **RingModulator**, **RingModulatorMono**, **Stonefire** and **TakeCare** start with the controls saved in the session. Previously the first buffer could change the attack, stereo placement or timing. Later control changes still glide.

- **Console6Channel**, the five **Console8** outputs and Lite processors, **Console9** including mono, **ConsoleLA**, **ConsoleMC**, **ConsoleMD**, **ConsoleH**, **ConsoleX**, **ConsoleX2** and **X2Buss** now honor a muted preset from the first frame. Pan and gain start at the loaded settings. Later fader rides still glide.
- **X2Buss** now accepts an ordinary mix in both precisions. The original double-precision VST applied an extra console decoder. At default settings, a quarter-scale click is 3.72 dB louder without that decoder. The difference depends on the input level. **ConsoleX2Buss** still decodes signals from **ConsoleX2Channel**.

- **Isolator2**, **Isolator3**, **YBandpass**, **YHighpass**, **YLowpass**, **YNotch**, **ZBandpass2**, **ZHighpass2**, **ZLowpass2**, **ZNotch2** and **ZRegion2** now start at the loaded filter response. Larger audio buffers used to soften or lose the first transient. Later changes still glide over a block.

- **ConsoleR**, **ConsoleX3**, their mono versions, all four **PurestConsole4** variants, **Spiral3** and **Weave** now pass the opening transient after a load or reset. **TapeHack3** starts at the selected wet mix. Smooth still affects later moves.
- **ConsoleX3** and **ConsoleX3Mono** now follow the compressor threshold and mix at each sample. Changing a host’s buffer size could previously change the compression, even with the controls held still.

- **AngleEQ**, **Air4**, **Kalman**, the guitar amp models and effects with adjustable one-pole filters now let residual audio fade when a cutoff moves almost to zero. This also fixes a DC offset when audio resumes in **Density**, **Drive**, **Highpass**, **Hermepass** and **Mastering2**, among others. **Noise** fades the previous filter output when lowering High Cut would trap it. Maximum Decay still sustains the generator.

- **Chorus**, **ChorusEnsemble**, **Ensemble**, **DustBunny**, **FastDistance2** and all three **Ultralight** versions now reject extreme samples before they can corrupt their single-precision histories. Dither skips values at the float limit. The Rust single-precision API silences an output that overflows during conversion, matching the plug-in hosts.

- **Air3**, **Air4** and **Stonefire** soften extreme high-frequency peaks at high sample rates. **ConsoleHPre** now uses the same overload curve as ConsoleX2Pre. **BiquadStack** and **Parametric** apply it to the boosted bands before mixing them back into the dry signal. Leave headroom after these effects.
- **ChromeOxide**, **Density3** and **Sweeten** limit the nonlinear terms that could multiply an already overloaded signal many times over. Check the tone of hot signals, particularly when pushing Intensity in ChromeOxide.

- **Cabs2**, **ConsoleHChannel**, **ConsoleHPre**, **ConsoleX2Channel**, **ConsoleX2Pre**, **ConsoleX3**, **ConsoleX3Mono**, **ConsoleR**, **ConsoleRMono** and **RetroBass** now release old audio when a cutoff moves close to zero. Previously, the signal could return with a large DC offset. Both ConsoleX3 variants also clear filter stages after 2,048 unused frames, so raising Q after a pause no longer brings back old audio.

- **Point** at center now passes the trimmed input immediately, including after a single sample at center. Expansion gain above 2× now approaches 4× smoothly. Input Trim remains independent.
- **ConsoleX2Pre** keeps the full range of clean Trim. When stacked boosts push a sample above 8× full scale, the output now bends toward 16×. Both effects can still overload the next processor.

- **ResEQ** now tunes the full response in 30 samples. **PocketVerbs** starts with both banks set to the chosen Size, then retunes one stage per sample. Continuous Size changes no longer leave 25 stages behind, and a move that keeps a delay at the same length preserves its echoes.
- **PurestWarm2**, **Surge**, **SurgeMono**, **OneCornerClip** and **kCosmos** now carry their filter, detector, clipping or reverb history across buffers. **Fracture2** holds a steady Drive exactly, even at maximum Fracture. Changing the host buffer size could previously alter these sounds with the controls held still.
- **OneCornerClip** now passes unclipped stereo input unchanged at 0 dB and uses the intended curve at the default Voicing.
- At sample rates from 132.3 kHz to just below 176.4 kHz, 35 effects now play the intermediate samples of each ramp in order. This reduces high-frequency images. See the [full list and measurements](VALIDATION.md#three-frame-reconstruction) for Air2, BrightAmbience3, six Amp models and the other affected processors. Returning to a higher sample rate can no longer recall old audio from the interpolator.

- **BrassRider** can no longer invert the signal after a dry passage. Dry/Wet now limits the output gain without changing the detector history.
- **PowerSag2** now tracks the full 16,384-sample window at maximum Range. Sustained sounds can be much quieter at that setting. Changing Range uses the actual recent samples. **PowerSag**, **Logical4**, **Cabs** and **BussColors4** now retire each level reading once as their buffers wrap.
- **Melt** and **PurestEcho** no longer drop a sample at startup and on each delay wrap. Melt also recovers from sustained overload that could turn its damping into runaway feedback.
- The Rust processing API treats subnormal input as silence at the selected precision, matching the AU and VST3 adapters. This stops **DeRez**, **DeRez2** and **DitherMeDiskers** from turning those values into quantization steps.
- AU and VST3 now ignore redundant control changes when dividing a render into blocks. A later VST3 bypass point can no longer change the sound before that point. A direct AU write supersedes an earlier queued write to the same control at frame zero.
- **Thunder** and **Galactic2** recover from sustained overload without poisoning their feedback histories. **BassAmp** now uses the stable channel weights from its single-precision path in double precision too.
- **Distance2** cancels its own control-dependent offset, even at maximum Atmosphere. **OneCornerClip** no longer holds a clipped sample through silence after a polarity reversal at full Voicing or a zero threshold. **Cans**, **Texturize**, **TexturizeMS**, the [tape processors](validation/host/tests/native/tape_decay.rs) and [filters](validation/host/tests/native/closed_filters.rs) release held samples on silence. **AngleEQ** and the guitar processors discard dormant filter history after 2,048 idle frames.
- **Creature**, **XLowpass**, **ChimeyGuitar2**, both **PointyDeluxe** and both **PunchyDeluxe** models no longer amplify the denormal guard into audible sound on silent channels. XLowpass also reduces excess feedback on sustained silence. **DeRez** and **DeRez2** no longer round injected noise up to a quantization step. VST3 filters subnormal 32-bit inputs before widening them.
- **PrimeFIR** and **Silken** prepare their window tables at setup, reducing CPU use when automating Window. Instances of the same plug-in share the tables. Changing Pattern in **Echojam** and **CreamCoat** clears delay slots as needed, avoiding a full buffer clear on a single audio frame.

### Automation, delay and recovery fixes

- **StarChild** and **StarChild2** keep the pitch sweep running across host buffers. Their delay lines now have room for the full sweep. Both effects and **BrightAmbience** retain attacks that previously disappeared at startup and on each delay wrap.
- **ADClip7** preserves enhancement on the first clipped transient and protects its filters from extreme input after Boost. **NodeDither** now uses the correct earlier noise sample across a wrap. At maximum Frequency and rates of 96 kHz and up, **Hull** uses all 2,001 samples in its longest average.
- **Biquad2** now recalculates the filter coefficients when either Frequency or Q changes. With Q held steady, this changes the resonance during a sweep. It also prevents the filter from producing nonfinite samples and failing to recover on silence.

- **PitchDelay and TapeDelay2** could hang the audio thread when a fractional speed change put the record head just past zero. Both delays now finish the wrap in a bounded number of writes.
- **DeHiss** carries the previous slope across host blocks. A quiet transition no longer depends on whether it straddles a block boundary.
- **Podcast and PodcastDeluxe** recover from loud passages that could push a gain stage through zero and leave quiet speech distorted. **Compresaturator** keeps its detector finite when an extreme sample would overflow the single-precision history.
- **NonlinearSpace** limits what it writes back into the combs. Sustained overload or rapid changes to the room settings could otherwise produce a tail many orders of magnitude louder than the input.
- Rapid automation could produce runaway gain or nonfinite samples in [these filters, amps and reverbs](validation/host/tests/native/retuning.rs), as well as Acceleration2, BiquadHiLo, ConsoleH, ConsoleX, Dattorro, Donut, Holt and Suzan. The fixes act on each stage’s internal history. Resonant peaks can still exceed full scale.
- The plug-ins now reset their delay storage in place. Related processors share filter banks, pitch and tape transports, gain detectors and console stages.

### Reverb overload

- **kCathedral, kCathedral2 and kGuitarHall** now limit gain in their sub-bass histories. Previously, a sustained extreme overload could make the reverb return nonfinite even after the input fell silent. The [regression test](validation/host/tests/native/cathedral.rs) exercises both precisions without resetting the tail.

### Three new fork variants

The [three variants](PORTING.md#fork-variants) have their own IDs and session state. You can load each one alongside its parent effect.

- **rsClipOnly3Mod** keeps a separate clipping decision for each delayed sample and bounds the release after abrupt polarity changes. Its optional Moving Ceiling starts off. It reports one to four samples of delay depending on sample rate.
- **rsMadoggy** defaults to **1202**. Choose **Mackity** in **Input Circuit** for the original bass response. Both use Mackity’s drive curve, smoothed trim and pad, and switchable 1× to 8× oversampling with 4× selected by default. The adapters report the selected latency and align bypass when the setup changes.
- **rsSlew4Mod** keeps every smoothing stage current on each channel. It oversamples at 4× below 88.2 kHz and 2× from 88.2 kHz up. Filtering only the difference preserves the dry bandwidth. See the [render comparisons](VALIDATION.md#fork-variants) for the effect on transients.
- Upstream comparisons still cover the full 567-effect catalog. The sync inventory flags each variant when its parent changes.

### Plug-ins and controls

- The 567 ports use 540 VST processing paths and 27 additional Mac Audio Units. All formats support 44.1 through 192 kHz. The host supplies the editor. Mono processors use independent state per channel in stereo hosts.
- Only Audio Units need four-character subtypes. The AU manufacturer is `rsAw`. The [catalog checks](catalog/tests/catalog.rs) reject duplicate identifiers.
- Moved units, conversion curves, text edits and menus into each effect's control declarations. All 77 menus use the same selection rules in the display and processor. Removed the 37-control display limit and added compile-time checks for control counts, defaults, ranges and menus.
- **EveryConsole** now selects all twelve models. Rounding before scaling made only two accessible. Start at a low monitoring level when comparing models or driving the input hard.
- **SoftClock3** shows **On** when Triplet reaches its switching threshold. Choosing **Off** reliably disables triplets.
- **SampleDelay** accepts zero and fractional offsets. **SampleUndelay** uses the same rounding for typed offsets and playback. Both reach the full delay range at 176.4 and 192 kHz, including fine adjustment.

### Audio corrections

| Effects | What changed |
| --- | --- |
| Highpass, Lowpass | Apply 32-bit dither to the filtered output, preserving zero samples. Previously the dither went into a discarded input sample. The 64-bit path is unchanged. |
| Shape | Preserve low-pass filter history between buffers so a host block boundary no longer restarts the filter. |
| Logical4 | The third compressor stage now tracks positive right-channel peaks in the right detector. It previously updated the left detector twice. |
| Meltdown | Ramp gain smoothly toward each channel's peak. Integer division previously held the initial gain until the peak. Keep denormal noise out of the gain calculation and the wet signal so silence around a quiet peak stays quiet. |
| SoftClock3 | Changing Flavor now updates swing even when the tempo stays fixed. |
| Cabs | The speaker delay now covers all 87 taps. High Power Stack, Vintage Stack, Boutique Stack and Large Combo previously ended at tap 82. Small Combo and Bass Amp retain their original lengths. |
| MasteringMono | Advance the random generator on every Paul Dither sample. Reusing one draw cancelled the dither on steady signals. |
| kChamberAR | Reserve a full second of predelay at the internal sample rate. Intermediate host rates such as 57.6 and 64 kHz could overrun the old buffer. A fractional delay that rounds up on wrap can no longer leave the write cursor chasing an unreachable position. |
| kPlateA, kPlateB, kPlateC, kPlateD | Reserve the full half-second predelay at intermediate sample rates. Maximum predelay at 64 kHz could stop rendering with an out-of-bounds access. |
| kPlate140, kPlate240 | Bound the gain in the bass feedback path so extreme overload cannot leave the reverb producing NaNs. |
| DeRez, DeRez2 | Bound the quantizer loop. Very large samples could previously stall the audio thread. Above 4,096 steps the quantizer skips whole bins with a remainder, which can change rounding on overloaded signals. |
| FastDistance, Ultralight, Ultralight2 | Avoid overflow when averaging or interpolating near the limits of 32-bit floating-point audio. |
| ResEQ | ResEQ reports zero samples of latency, so host compensation and bypass follow the undelayed dry signal. The wet filter and dry/wet mix are unchanged. |
| BitShiftPan | Zero volume stays muted even when automation approaches the hard-left limit. An attenuation calculation could overflow into gain. |
| Slew4 | Each channel uses its own filter depth. The processor reports its two-sample lookahead. |
| Compresaturator | The 32-bit path updates the two channel envelopes independently before advancing the buffer index. |
| AverMatrix | Maximum width uses all ten taps. Inverting the wet signal leaves the dry gain at unity. |
| BassAmp, DeBess | BassAmp applies the left channel's own filter correction in both phases. DeBess checks the correct second-phase gain ratio on each channel. |
| ConsoleX3, ConsoleX3Mono | The compressor starts at unity gain with the selected threshold, removing a startup pulse. |
| ZHighpass | The 64-bit input trim applies once. |
| NotJustAnotherDither | The 32-bit path returns each channel's selected quantized sample. |
| Mastering, Mastering2, MasteringMono | Not Just Another Dither now outputs the selected 24-bit sample on each channel. Mastering and Mastering2 also correct a one-position offset between the Dither menu and the processor. In those two effects, the default Dither setting (**Bypass**) skips 24-bit quantization. |
| RawGlitters, RawTimbers | Both report one sample of latency. They keep delayed samples unscaled and quantize the three-sample window at the current setting. Changing Bit Depth or Resolution Loss no longer produces scale-change spikes. |
| Disintegrate | Preserve the levels of delayed taps and output filter history as Operating Level changes. |
| PocketVerbs | Room mode applies each channel's gate only at the final mix. The right channel no longer gates the left channel's internal taps. |
| Ultralight3 | Zero damping bypasses the reverb matrix before the wet/dry mix. |
| kAlienSpaceship, kCathedral5, kStation | The right reverb accumulator combines the current and previous right samples. |
| SoftClock, Hype | SoftClock handles a zero beat count. Hype updates its filter spacing for the active sample rate. |

Twelve reverbs now advance the right ZA and ZB delays once each. The fifth stage previously advanced ZB twice and left ZA stationary. This affects **kAlienSpaceship, kBeyond, kCathedral4, kCathedral5, kCyberCity, kGuitarHall2, kRockstar, kRockstar2, kStation, kWoodRoom, VerbSixes and VerbSevens**.

### DSP maintenance

- **Direct Rust processing** could bring back audio when a sample-rate change reactivated a filter or a longer delay. The affected processors include BussColors4, PeaksOnly, PodcastDeluxe, Pop, Sweeten, Distortion, ConsoleMCChannel, MidBump, ConsoleR, Hype and the Console8 inputs. The Mac plug-ins already reset on reconfiguration.

- **TapeHack2, ToTape9, ToTape9Mono and the ConsoleH and ConsoleX2 series** now share smaller moving averages. Direct Rust callers that lower the sample rate and then raise it without resetting could hear a brief return of old audio. The AU and VST3 adapters already start with fresh histories when the rate changes.

- The clocks now calculate the active beat on demand. **SoftClock3** calculates swing depth once per tempo and keeps Flavor responsive at a fixed tempo.

- **SoftClock, SoftClock2 and SoftClock3** let a silent oscillator come to rest before it can produce subnormal values.

- **kCyberCity, kRockstar and kRockstar2** change quiet reflection taps without clearing whole delay buffers in the audio callback. Their output and the timing of position changes stay the same.

- Large processors clear their histories in place on reset. NonlinearSpace, Pop and ResEQ2 reserve only the delays their controls can reach. Flutter and ToTape6 share one clock across their two channels.

- The 24 mono plug-ins and SampleUndelay now use a [one-channel kernel](dsp/src/processor.rs). Independent instances cannot access each other’s input through the processing interface.
- ConsoleXPre and ConsoleXChannel share their strip, with encoding kept in Channel. ConsoleX2 variants retain their individual detector and bypass behavior. The Isolators and amp filters now keep coefficients and signal histories separate.
- Doublelay and StereoDoubler share pitch tracking. Reverb delays now manage their own buffers and cursors. PaulDither, TapeDither and Monitoring control when they draw random numbers. Recurve applies its own limiter.
- Added [bit-for-bit Rust comparisons](validation/README.md#comparing-rust-revisions) for automation, latency, long histories and reset across all 570 processors.
- **Pockey**, **DeRez**, **DeRez2** and **BitGlitter** skip repeated quantizer subtractions where the rounding step stays constant. DeRez and DeRez2 also clear subnormal values in the resolution smoother.
- Finished splitting the long sample loops into named stages across all 567 effects. Related effects now share parameter ramps, interpolation, clipping, tape processing, response tables, filters, reverb networks and dithering.
- ConsoleR, ConsoleX3 and several dynamics processors share their signal paths with their mono versions. In stereo, linked compressors still advance the detector once per frame. The mono versions keep independent histories.
- MV and MV2 now use one stereo delay per all-pass stage, reducing the delay samples stored per instance from 3,782,784 bytes to 1,890,976 bytes.

### One-sample lookahead

These processors now report the one sample they hold for clipping or quantization. Hosts can align parallel tracks, and bypass keeps the same timing. The delay added by tape flutter still varies with the controls.

- **Clippers** — ClipOnly, ClipOnly2, ClipOnly3, ClipSoftly, FinalClip and ADClip9.
- **Dynamics and tone** — BeziComp, BeziCompMono, Console8BussOut, Console8LiteBuss, FatEQ, Isolator3, PointyDeluxe, Pressure5, PunchyDeluxe2 and X2Buss.
- **Mastering and dither** — Mastering, Mastering2, MasteringMono, DitherMeDiskers, DitherMeTimbers and StudioTan.
- **Tape** — ToTape7, ToTape8, ToTape9 and their Mono versions.

### Stability under automation and overload

- **Dirt** and **ConsoleX2Pre** limit the energy carried into a new filter tuning. Rapid cutoff changes could produce large spikes even after input stopped. **Distance** rescales its detector history when the distance or sample rate changes.
- **Console8** keeps the offset follower stable on sustained overload. **FatEQ** limits its cut curve before it reaches the next crossover. **ToTape5** clears unstable head bump feedback. These changes prevent nonfinite samples from persisting after a loud passage.
- **PurestConsole3Channel**, **PurestConsole3Buss** and the Bit Shift Channel and Bit Shift Bus modes in **EveryConsole** bound their ninth-order curves. **PurestWarm3**, **RetroBass**, **ConsoleR** and **ConsoleRMono** share ChannelX’s bounded bias curve. **HardVacuum** limits the wet signal between drive stages. These guards change the sound when those stages overload.
- **StereoChorus** uses a wider accumulator for interpolation. Adjacent delay samples with opposite polarities could wrap the correction or panic in debug builds.
- **BassKit, Deckwrecka and DubSub2** contain runaway bass feedback after extreme transients. **Channel8, Channel9 and ChannelX** clear the affected filter history if overload would make the bass filter unstable. ChannelX also bounds the bias and drive stages to prevent infinite 32-bit output after a large impulse.
- **PunchyGuitar** now allocates history for all 16 stages. The old 12-stage buffer was too short even at the default setting.
- Delay lines in the **ConsoleH, ConsoleX and ConsoleX2** families, **Distance3, Discontapeity, Discontinuity, kCathedral3 and kGuitarHall** wrap negative buffer positions safely.
- **Ditherbox, NotJustAnotherCD, Righteous4 and StudioTan** handle out-of-range values during leading-digit conversion.
- **Infinity and Infinity2** stop feedback attenuation at zero to prevent a loud return from reversing polarity and growing on every pass. **kCathedral3, SubTight** and related bass filters limit gain on stored state. **VariMu** keeps smoothing times at or above one sample at high rates.
- **BassAmp, FathomFive, Dirt and FireAmp** keep cubic stages in their stable range. **AngleFilter, DeEss, Fracture2, PointyGuitar and Verbity2** handle excessive levels in nonlinear stages.
- **Huge, Pafnuty and Pafnuty2** limit the inputs to the harmonic polynomials while preserving the direct signal. Huge applies trim before the split.
- **DubCenter, DubSub, Capacitor2 and TapeDelay** limit internal feedback. **MidBump, ConsoleR and ConsoleRMono** attenuate overloaded resonator history together.
- **Edge, the ConsoleX and ConsoleX2 filters, SmoothEQ, SmoothEQ2, BiquadNonLin, BiquadStack, Parametric, Baxandall2, PitchDelay, TapeDelay2, Isolator2 and Preponderant** constrain stored filter energy during rapid retuning. Paired filter values scale together to preserve their ratio.

### Host behavior

- **VST3** rejects a new processing setup while the component is active. A host must deactivate before changing sample rate, precision or maximum block size. A rejected request leaves playback and latency unchanged.

- **VST3** keeps a future automation point even if the host later fails to return its queue. Each queue's ID and length are read once per call. Entirely wet buffers skip the final bypass scan.

- **VST3** rejects audio for inactive processors before applying automation. A failed call could change Madoggy's oversampling and reported latency. Hosts can still send parameter changes without audio while stopped.

- **Audio Units** keep events submitted for the next buffer while processing the final segment of the current buffer. A cached or rejected render retires its own scheduled events and preserves direct parameter changes.

- **Audio Units** keep the last rendered audio available to a second consumer if an empty call or rejected buffer intervenes. An interrupted reset suspends processing until a successful reset. A failed render still reports its error to listeners, even during a setup edit.

- **Mono Audio Units** run a single processor. VST3 keeps a separate processor for each channel. Both formats avoid redundant sample conversions, and the AU automation queue uses 16 KiB less storage.

- **AUv2** checks output buffers and pending automation before asking the source for audio. A rejected block could advance the source and skip audio on a retry.
- **AUv2 and VST3** reject misaligned render arguments before reading them. VST3 checks active buses, channel tables and samples at the selected precision.
- **VST3** applies a loaded preset at the next audio block. Automation still queued in the current block could previously override the new preset’s bypass switch and cause a sudden jump in level. Latency queries and session saves see the loaded settings immediately.
- **AUv2** accepts immediate edits outside rendering even when the queue for future changes is full. If a batch needs more slots than remain, the entire batch is rejected.
- **VST3** accepts Unicode parameter edits, including narrow spaces before units, and keeps complete characters when shortening labels.
- Menu text edits and bypass delay reservations use the same choices as the processor, including menus with uneven thresholds. A fixed delay now replaces any earlier setup or rate rule.

- **AUv2** checks direct sample offsets against the current render length, discards schedules after rejected pulls and clears stale silence flags before pulling fresh input. Out-of-order events are sorted once in place, preserving host order for ties.
- **VST3** honors bus deactivation and the sample format chosen at setup. Hosts can flush parameter changes with zero channels. The processor reads each automation point once and still applies valid changes after a failed point read.
- **AUv2** now reuses a successful render when another consumer requests the same timestamp and frame count. Each consumer gets its own copy. Repeated requests preserve direct parameter changes without pulling new input or advancing the filters and bypass delay.
- **AUv2** supports user preset names through `PresentPreset` and saves them in `ClassInfo`. It validates each batch of immediate `AudioUnitScheduleParameters` events before applying it. Changes scheduled in a pre-render callback apply only to that block. Cached and failed renders discard those events, including changes at frame zero.
- **AUv2** negotiates the input format from the connected source bus. Connecting a 48 kHz source to a unit with 48 kHz output now works without separately setting the input rate. Invalid replacements preserve the working connection.
- **AUv2** restores controls and bypass together, clears stale automation and accepts old preset names. Invalid offsets no longer affect the next block. Non-string parameter edits are rejected. Short property reads preserve the caller's buffer and the last error. Post-render observers can read the current error once. Invalid bus requests also set `LastRenderError`.
- **VST3** resumes partial state transfers, rejects stalled streams and validates the entire state before applying it. Menu indices round-trip through plain values. Invalid automation points no longer split blocks or hide later changes. Parameter-only calls work with no audio frames.
- Both formats apply automation at sample offsets, keep processor history current during bypass and delay the dry path by the reported latency. Resets clear signal history while retaining controls. Malformed DSP blocks leave audio and processor state intact.

### Build and verification

- Native verification now fails when a kernel's output overflows a float. It also checks that the hall reverbs still produce a tail after overload.
- The C++ comparator checks each reference file's processor, render format and correction profile before loading the plug-in. Regenerate older reference files with `make-reference`.

- The C++ comparison checks the complete VST and MacAU inventories. Native tests verify precision across delayed bypass transitions and a filter’s response to fresh input after rapid automation. The Rust timing tool excludes activation and measures one latency check per block.

- One [`plugin!` declaration](CONTRIBUTING.md#declaring-an-effect) per effect now defines the processor descriptor, AU and VST3 entry points and shared tests.
- Each effect is a standalone `cdylib`. The AU and VST3 builds use separate features and output directories. The [catalog](catalog/src/lib.rs) shares the effect’s metadata with the adapters, packaging tool and manual. Rust callers can use `CATALOG` for metadata or `entries()` for the matching crate and library names. The constructor belongs to the effect crate.
- `cargo xtask verify` compares signed bundles with each effect’s Rust kernel. It now fails if any selected effect or format is skipped or checked twice. Signal, automation, reset and C++ reference tests now exercise native binaries. Record a new [VST3 baseline](validation/README.md#comparing-rust-revisions) for revision comparisons.
- Packaging checks exported symbols and cleans incomplete builds after failures. The reference reader rejects invalid blocks and sample rates before loading plug-ins.

- The packager and test hosts now use the same plug-in name lookup. Packaging checks that each compiler input belongs to the checkout and reports lock contention separately from file errors.
- The comparison tools reject malformed audio blocks, invalid rates or controls, duplicate requests and incomplete recordings. Both recorders publish their lists of effects only after all renders succeed.

- Added command-specific `--help` and argument validation to the runner, packager, reference tools and native test hosts. Packaging rejects missing or repeated `--out` values before starting a build.
- Replaced the shell scripts with `cargo xtask check`, `cargo xtask test` and `cargo xtask package`. The packager reads binaries from the selected target’s build directory so a Cargo target override cannot select a stale build.

- Added a [per-processor allocation test](validation/src/checks.rs) for rendering and resetting processors. The counting allocator is confined to the test binary.
- Each bundle contains one optimized processor. The packager uses full link-time optimization and dead stripping, checks each compiler input list, strips local build paths, signs each bundle ad hoc and verifies the archives.
- Added selective builds and native tests accepting either spelling of each effect name. Fixed standalone module-name collisions with Biquad, Noise and Reverb. Each selection ZIP contains only the selected effects and notices.
- Check all requested outputs for symlinks, unrelated files, conflicting bundle IDs and incompatible ZIPs before replacing any bundle. Retry temporary-directory cleanup once if Finder creates a file during removal.
- Shared Rust modules now handle processing, noise and dither, delay storage, reverb networks, gain calculations and bypass. Resets reuse allocations. PocketVerbs shares delay storage across modes and TakeCare shares a cursor across 18 delay paths. The DSP and packaging crates forbid unsafe Rust.
- Pinned the Rust toolchain and added rustfmt and Clippy checks to the local runner and macOS CI, with explicit Rust modules so `cargo fmt` reaches every effect. Added native host tests, automation stress tests and a reproducible [C++ comparison harness](validation/README.md). See [validation results](VALIDATION.md) for coverage and limits.
- Cached Cargo dependencies and compiled workspace artifacts in macOS CI. PR updates run one check and supersede older runs on the same PR. Push checks run only on `main`.
