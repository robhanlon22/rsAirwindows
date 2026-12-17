# Fix provenance

[Browse the 233 records](provenance.csv) or download the CSV to filter by effect, origin or area.

Coverage starts at [the original C++ tree](https://github.com/robhanlon22/rsAirwindows/tree/6d87013e5091dbc907af7d62ab9451c0afb44b6e) and runs through [PR #95](https://github.com/robhanlon22/rsAirwindows/pull/95) and the [Aura changes](https://github.com/robhanlon22/rsAirwindows/tree/2e2d5580d03b0009c689f93368870661b642d260). The audit includes mistakes caught during development, so the totals cannot tell us how many defects reached users.

| Origin | Records | What the audit found |
| --- | ---: | --- |
| Upstream (U) | 142 | The failure mechanism appears in the inherited algorithm or implementation. |
| Port (P) | 57 | Fork-specific issues in processors, shared APIs, native adapters, builds and checks. |
| Port · development (D) | 19 | Intermediate revisions introduced thirteen processor errors, two control conversion errors, two host errors and two tooling errors. |
| Intentional (I) | 15 | Selected changes to sound, timing, identity or compatibility. |
| Unresolved (X) | 0 | The five original questions are [resolved below](#resolved-attributions). |

The audit attributes **218 defect families**. The 76 port findings span 14 processor changes, 12 shared API issues, 32 host integration issues and 18 build or validation issues. The upstream and fork counts cover different kinds of work.

## How to read a record

Each ID groups one mechanism across effects. For example, twelve reverbs advanced the same right-channel delay twice. That counts once. Using the wrong accumulator on the right channel is a separate defect, even in a reverb affected by both. The effects column gives examples where a family is large.

- **PR and Commits** identify the change or the surrounding work. Multiple entries follow the same order. Changes awaiting a merge link to the tested revision below or in Audit. A squash can hide the failing intermediate version. For the initial port, see the [original release notes](https://github.com/robhanlon22/rsAirwindows/blob/f9be3b76c67ad523f55744498fae40e87ee0fefb/CHANGELOG.md).
- **Corrections and Audit** pair one-based row numbers with permanent links to the C++ correction table at the cited revision. Count from the first processor after the header. Rows can move between revisions. A row may cover multiple defects and several rows may describe one defect.
- **Original** links to representative files at the C++ baseline. The reference uses Linux VST processing where available and Mac AU for [27 additional effects](au-only.txt).
- **Evidence** distinguishes corrected references, source and history, development notes and design decisions. For development findings, the linked merge may preserve only the corrected code.

Of the 142 upstream findings, 117 map to a C++ correction. The other 25 rely on original source and historical records. A corrected reference documents a difference but cannot by itself prove an original binary failed. Some judgments depend on the expected range of input levels or automation. See [how to compare with unmodified upstream](README.md#auditing-behavior-changes).

Keep these IDs stable. If a later investigation changes an attribution, record the supporting revision and explain the change.

## Since the first 79 pull requests

The [previous snapshot](https://github.com/robhanlon22/rsAirwindows/blob/494fa78c09adb5058ac5619ce8d567bc43234b82/validation/PROVENANCE.md) attributed 198 defect families. [PR #85](https://github.com/robhanlon22/rsAirwindows/pull/85) added six more. [PR #87](https://github.com/robhanlon22/rsAirwindows/pull/87) added five. [PR #88](https://github.com/robhanlon22/rsAirwindows/pull/88) extended three existing families. [PR #90](https://github.com/robhanlon22/rsAirwindows/pull/90) added one timing defect. [PR #91](https://github.com/robhanlon22/rsAirwindows/pull/91) added one Rust API issue. [PR #92](https://github.com/robhanlon22/rsAirwindows/pull/92) added three upstream findings. [PR #93](https://github.com/robhanlon22/rsAirwindows/pull/93) extended U073 and I014 to more processors. [PR #94](https://github.com/robhanlon22/rsAirwindows/pull/94) extended U029 and U049. [PR #95](https://github.com/robhanlon22/rsAirwindows/pull/95) added one upstream defect and two development findings. The Aura review extended U049 and added U142. The [validation record](../VALIDATION.md) gives the test inputs and measurements.

| IDs | Evidence |
| --- | --- |
| U017, U073, I014 | [PR #80](https://github.com/robhanlon22/rsAirwindows/pull/80) extended the stationary-control and skipped-stage fixes to ConsoleX3 and its mono version. AngleFilter shared the stale-pole problem. The grace period is a tuning decision. |
| P052 | [Holt's Rust retuning step](https://github.com/robhanlon22/rsAirwindows/blob/617846d469e38c6c4db86421f19870d872e92956/dsp/src/filters/holt.rs#L96-L116) repeatedly scaled a dormant trend. A [regression test](https://github.com/robhanlon22/rsAirwindows/blob/4fb4e0ed2e771c50d4d471ca11157998e3accae0/dsp/src/filters/holt.rs#L185) checks both Holt versions for subnormals. |
| U028, U056, U095 | [PR #82](https://github.com/robhanlon22/rsAirwindows/pull/82) addressed both the noise that excited Cabs and the DC correction that sustained it. Cabs and BussColors4 shared the detector window error with PowerSag2. [PR #84](https://github.com/robhanlon22/rsAirwindows/pull/84) extended that correction to PowerSag and Desk4. |
| U134 | [Logical4's clock](https://github.com/robhanlon22/rsAirwindows/blob/6d87013e5091dbc907af7d62ab9451c0afb44b6e/plugins/LinuxVST/src/Logical4/Logical4Proc.cpp#L127-L128) kept advancing while [bypassed stages](https://github.com/robhanlon22/rsAirwindows/blob/6d87013e5091dbc907af7d62ab9451c0afb44b6e/plugins/LinuxVST/src/Logical4/Logical4Proc.cpp#L362-L368) stopped updating. Varying the [length of the rest](https://github.com/robhanlon22/rsAirwindows/blob/ab96c047ef72619e06babbdbdf7d89d4a19dafdb/validation/host/tests/native/envelopes.rs#L407-L444) changed the next note even at a fixed detector width. |
| D015 | A trial PowerSag fix included an expired overload when widening the window. The [test](https://github.com/robhanlon22/rsAirwindows/blob/ab96c047ef72619e06babbdbdf7d89d4a19dafdb/validation/host/tests/native/envelopes.rs#L380-L404) checks the precision loss. The [landed code](https://github.com/robhanlon22/rsAirwindows/blob/ab96c047ef72619e06babbdbdf7d89d4a19dafdb/dsp/src/sag.rs#L156-L168) excludes that tap. |
| U049, D016 | Eleven more processors needed to transfer filter history between tunings. The [first SlewSonic change](https://github.com/robhanlon22/rsAirwindows/blob/493acd252bd48970033ef4db24ba975a54a80152/dsp/src/filters/sections.rs#L68-L79) also retuned dry sections. [Reopening the filter](https://github.com/robhanlon22/rsAirwindows/blob/679d3eed926d3b6df72841c0ae904ac31de89af5/validation/host/tests/native/silent_filters.rs#L366) now gives the same samples whether Mute moved during bypass or stayed still. |
| U135 | [MidBump](https://github.com/robhanlon22/rsAirwindows/blob/6d87013e5091dbc907af7d62ab9451c0afb44b6e/plugins/LinuxVST/src/MidBump/MidBumpProc.cpp#L22-L38) and both ConsoleR versions can amplify a previous note through makeup gain. A [three-sample input](https://github.com/robhanlon22/rsAirwindows/blob/679d3eed926d3b6df72841c0ae904ac31de89af5/validation/host/tests/native/silent_filters.rs#L300) cancels both pole delays. Only the smoothing taps remain, isolating this cause from U049. |
| U136 | [ConsoleR](https://github.com/robhanlon22/rsAirwindows/blob/6d87013e5091dbc907af7d62ab9451c0afb44b6e/plugins/LinuxVST/src/ConsoleR/ConsoleRProc.cpp#L109-L121) and [ConsoleRMono](https://github.com/robhanlon22/rsAirwindows/blob/6d87013e5091dbc907af7d62ab9451c0afb44b6e/plugins/MacAU/ConsoleRMono/ConsoleRMono.cpp#L401-L414) also interpolate endpoint gains separately from their poles. The [new-input test](https://github.com/robhanlon22/rsAirwindows/blob/679d3eed926d3b6df72841c0ae904ac31de89af5/validation/host/tests/native/silent_filters.rs#L319) starts from silence and still produces a burst before the fix. |

### Native adapters after PR #85

| IDs | Evidence |
| --- | --- |
| P010, P019 | An empty or rejected call could [discard a valid render](https://github.com/robhanlon22/rsAirwindows/blob/96fb188e70af4e089d042b4dfdc88f603fbf7ef5/au/src/render/tests.rs#L366). A setup conflict could leave a [schedule for the wrong block](https://github.com/robhanlon22/rsAirwindows/blob/96fb188e70af4e089d042b4dfdc88f603fbf7ef5/au/src/render/tests.rs#L275). |
| P016, P056 | A listener could miss [an error during a setup change](https://github.com/robhanlon22/rsAirwindows/blob/96fb188e70af4e089d042b4dfdc88f603fbf7ef5/au/src/lib.rs#L412). Separately, a processor panic skipped the [post-render callback itself](https://github.com/robhanlon22/rsAirwindows/blob/96fb188e70af4e089d042b4dfdc88f603fbf7ef5/au/src/render/tests.rs#L504). |
| P053 | The [interrupted reset](https://github.com/robhanlon22/rsAirwindows/blob/96fb188e70af4e089d042b4dfdc88f603fbf7ef5/au/src/kernel.rs#L575) changes state before failing. Processing must stay suspended until a successful reset. |
| P054, D017 | A [batch submitted after the final automation boundary](https://github.com/robhanlon22/rsAirwindows/blob/96fb188e70af4e089d042b4dfdc88f603fbf7ef5/au/src/kernel.rs#L499) must reach the next block. An intermediate version confused [an invalid frame count](https://github.com/robhanlon22/rsAirwindows/blob/96fb188e70af4e089d042b4dfdc88f603fbf7ef5/au/src/render/tests.rs#L305) with the marker for an idle processor. |
| P055 | A [rejected VST3 audio call](https://github.com/robhanlon22/rsAirwindows/blob/96fb188e70af4e089d042b4dfdc88f603fbf7ef5/validation/host/src/vst.rs#L195) could change Madoggy's reported delay from zero to 84 samples. A [failed reset](https://github.com/robhanlon22/rsAirwindows/blob/96fb188e70af4e089d042b4dfdc88f603fbf7ef5/vst3/src/engine.rs#L219) also prevents restarting the processor until it recovers. |
| P029 | The [queue test](https://github.com/robhanlon22/rsAirwindows/blob/96fb188e70af4e089d042b4dfdc88f603fbf7ef5/vst3/src/processor.rs#L756) simulates a missing queue on a later read. A point the host already provided must still take effect at its offset. |

### Tape and high-gain processors after PR #87

| IDs | Evidence |
| --- | --- |
| U049 | A [change in head frequency on a steady input](https://github.com/robhanlon22/rsAirwindows/blob/0d4baa4a325d57941d58471fada80a3c80a0fc39/validation/host/tests/native/tape_decay.rs#L123) produced a burst in DubSub2 and both versions of ToTape7, ToTape8 and ToTape9. The band-pass [preserves both integrators](https://github.com/robhanlon22/rsAirwindows/blob/0d4baa4a325d57941d58471fada80a3c80a0fc39/dsp/src/biquad.rs#L254) across the change. |
| U028, U045 | The [silent input test](https://github.com/robhanlon22/rsAirwindows/blob/0d4baa4a325d57941d58471fada80a3c80a0fc39/validation/host/tests/native/silent_filters.rs#L614) covers eight more processors. In DubSub2, the guard excited the bass feedback path. The other seven amplified it at high drive. |

### Modulation and reverb after PR #89

| IDs | Evidence |
| --- | --- |
| U137 | [GalacticVibe’s C++ tap](https://github.com/robhanlon22/rsAirwindows/blob/6d87013e5091dbc907af7d62ab9451c0afb44b6e/plugins/LinuxVST/src/GalacticVibe/GalacticVibeProc.cpp#L44-L51) rounds the sum of the cursor and offset when they are very close to an integer. The [three-frame test](https://github.com/robhanlon22/rsAirwindows/blob/be6f9c710f075206a71387cc62ee32c7916a8e44/validation/host/tests/native/modulation.rs#L5) plays one impulse twice in the old version. |
| U044 | Opening a [predelay](https://github.com/robhanlon22/rsAirwindows/blob/be6f9c710f075206a71387cc62ee32c7916a8e44/validation/host/tests/native/delay_history.rs#L443) or [enlarging a room](https://github.com/robhanlon22/rsAirwindows/blob/be6f9c710f075206a71387cc62ee32c7916a8e44/validation/host/tests/native/delay_history.rs#L458) could read an abandoned slot after a long silence. This is the same mechanism as in TapeDelay. |
| I015 | The [per-slot comparison](https://github.com/robhanlon22/rsAirwindows/blob/be6f9c710f075206a71387cc62ee32c7916a8e44/dsp/src/reverb/history.rs#L230) checks the chosen retention period. Chamber2 [keeps its deliberate recall](https://github.com/robhanlon22/rsAirwindows/blob/be6f9c710f075206a71387cc62ee32c7916a8e44/validation/host/tests/native/delay_history.rs#L470) when Thick returns to zero. |

### Early reflections and predelay after PR #90

| IDs | Evidence |
| --- | --- |
| U044, I015 | The same abandoned slots could return in the [three Ultralight predelays](https://github.com/robhanlon22/rsAirwindows/blob/a833337f052f81d816cacbd75c85c23c77b55a93/validation/host/tests/native/delay_history.rs#L498), [MatrixVerb and Reverb](https://github.com/robhanlon22/rsAirwindows/blob/a833337f052f81d816cacbd75c85c23c77b55a93/validation/host/tests/native/delay_history.rs#L510) and [five rooms with moving early reflections](https://github.com/robhanlon22/rsAirwindows/blob/a833337f052f81d816cacbd75c85c23c77b55a93/validation/host/tests/native/delay_history.rs#L521). A [per-slot model](https://github.com/robhanlon22/rsAirwindows/blob/a833337f052f81d816cacbd75c85c23c77b55a93/dsp/src/reverb/history.rs#L249) checks the shared retention interval for arbitrary reads. |
| P057 | The [previous Rust delay](https://github.com/robhanlon22/rsAirwindows/blob/0a265ce90dce88e39a292c8e2c358a9f1354edee/dsp/src/reverb/ultralight.rs#L14-L30) indexed past its single slot with zero maximum delay. The [regression](https://github.com/robhanlon22/rsAirwindows/blob/a833337f052f81d816cacbd75c85c23c77b55a93/dsp/src/reverb/ultralight.rs#L269) covers construction and reset. No shipping processor requested that maximum. |

The [quiet position test](https://github.com/robhanlon22/rsAirwindows/blob/a833337f052f81d816cacbd75c85c23c77b55a93/dsp/src/reverb/matrix.rs#L247) covers the cost of clearing a buffer in kCyberCity and both kRockstar versions. The new code preserves the audio and quiet threshold. This performance change adds no defect to the count.

### Clock timing after PR #91

| IDs | Evidence |
| --- | --- |
| U110, U138 | Count zero had two separate problems in all three SoftClocks. The formula for beat zero divided by zero. Beat one kept the previous accent after a change of Count. The [native comparison](https://github.com/robhanlon22/rsAirwindows/blob/3978d85c5fc809e23ab1c8685ebcb06897fdaa29/validation/host/tests/native/clock.rs#L6) isolates the second problem with an otherwise silent pattern. |
| U139 | The [silent-pulse test](https://github.com/robhanlon22/rsAirwindows/blob/3978d85c5fc809e23ab1c8685ebcb06897fdaa29/dsp/src/clock.rs#L328) follows the oscillator into silence. The internal increment could become subnormal in either envelope branch. |
| U140 | At 120 BPM, Tuple 4 and Tuple 7 drifted three samples apart in two seconds at 44.1 kHz. The [timing test](https://github.com/robhanlon22/rsAirwindows/blob/3978d85c5fc809e23ab1c8685ebcb06897fdaa29/validation/host/tests/native/clock.rs#L41) checks four subdivisions in both precisions at two sample rates. |

The [tempo curve test](https://github.com/robhanlon22/rsAirwindows/blob/3978d85c5fc809e23ab1c8685ebcb06897fdaa29/plugins/soft_clock3/src/lib.rs#L94) checks all 201 tempo settings in SoftClock3. The faster curve evaluation and smaller pattern state preserve the corrected signal and add no defect to the count.

### Filter history after PR #92

U073 covers filters that retain an earlier note when bypassed. I014 records the choice of when and how to release that history. The [room filter test](https://github.com/robhanlon22/rsAirwindows/blob/64bc50a7717d5330c0a7879cebe6402dba2bc879/validation/host/tests/native/delay_history.rs#L1086) covers both continuous and intermittent bypass in kCathedral4 and kGuitarHall2. The 2,048-frame reset counts reverb updates, so Derez affects the time until reset.

The [biquad test](https://github.com/robhanlon22/rsAirwindows/blob/64bc50a7717d5330c0a7879cebe6402dba2bc879/validation/host/tests/native/idle_stages.rs#L770) and [Z filter test](https://github.com/robhanlon22/rsAirwindows/blob/64bc50a7717d5330c0a7879cebe6402dba2bc879/validation/host/tests/native/idle_stages.rs#L777) keep one side live. The other side goes silent while automation returns briefly to the previous filter setting. BiquadHiLo, Channel9, SlewSonic and the five second-generation Z filters release the quiet side at each section’s last active pole radius. The [short-tail check](https://github.com/robhanlon22/rsAirwindows/blob/64bc50a7717d5330c0a7879cebe6402dba2bc879/dsp/src/stages.rs#L379) distinguishes this release from clearing all history at every change.

### Crossover automation after PR #93

U049 also applies to SmoothEQ and SmoothEQ2. The original crossovers kept both delays unchanged when the cutoff moved. The [native test](https://github.com/robhanlon22/rsAirwindows/blob/3c7ad112ddb9e96988f061e30d49d64418d65c3f/validation/host/tests/recovery.rs#L10) keeps moving the controls after a note and checks the decay. The Rust port’s earlier bound on the two delays limited their size but still allowed large bursts on silence. The [SmoothEQ kernel test](https://github.com/robhanlon22/rsAirwindows/blob/3c7ad112ddb9e96988f061e30d49d64418d65c3f/plugins/smooth_eq/src/lib.rs#L55) checks the signal before host conversion.

U029 also applies to the final low-pass in SmoothEQ2. When LMidF and BassF both reach zero, the old sample has weight one and the input has weight zero. The [direct test](https://github.com/robhanlon22/rsAirwindows/blob/3c7ad112ddb9e96988f061e30d49d64418d65c3f/plugins/smooth_eq2/src/lib.rs#L56) covers both the endpoint and a setting just above it.

### Strip and compressor recovery after PR #94

U141 covers a compressor that stays active. [ButterComp](https://github.com/robhanlon22/rsAirwindows/blob/6d87013e5091dbc907af7d62ab9451c0afb44b6e/plugins/LinuxVST/src/ButterComp/ButterCompProc.cpp#L106-L130) updates one gain at a time. Its positive denormal noise leaves the negative gain untouched throughout a silent interval. [ButterComp2](https://github.com/robhanlon22/rsAirwindows/blob/6d87013e5091dbc907af7d62ab9451c0afb44b6e/plugins/LinuxVST/src/ButterComp2/ButterComp2Proc.cpp#L105-L132) alternates gain banks and its residue can also be zero. The two sides recover at different rates. The [native rest test](https://github.com/robhanlon22/rsAirwindows/blob/7c0833c058bf9de87a8231546e12b68aeb520816/validation/host/tests/recovery.rs#L88) compares both signs and both alternating banks with a fresh instance. U033 covers a separate problem with reciprocal gain on the next polarity change.

U035 also covers both ButterComp versions when Compress reaches zero. The [fixed](https://github.com/robhanlon22/rsAirwindows/blob/6d87013e5091dbc907af7d62ab9451c0afb44b6e/plugins/LinuxVST/src/ButterComp/ButterCompProc.cpp#L48-L51) and [adaptive](https://github.com/robhanlon22/rsAirwindows/blob/6d87013e5091dbc907af7d62ab9451c0afb44b6e/plugins/LinuxVST/src/ButterComp2/ButterComp2Proc.cpp#L78-L82) update rates both become zero. [CStrip](https://github.com/robhanlon22/rsAirwindows/blob/6d87013e5091dbc907af7d62ab9451c0afb44b6e/plugins/LinuxVST/src/CStrip/CStripProc.cpp#L285) and [CStrip2](https://github.com/robhanlon22/rsAirwindows/blob/6d87013e5091dbc907af7d62ab9451c0afb44b6e/plugins/LinuxVST/src/CStrip2/CStrip2Proc.cpp#L193) skip the compressor entirely. Brief returns during silence could keep stale gain and gate state alive. The [gate and compressor test](https://github.com/robhanlon22/rsAirwindows/blob/7c0833c058bf9de87a8231546e12b68aeb520816/validation/host/tests/native/idle_stages.rs#L827) checks the first quiet note. The [filter test](https://github.com/robhanlon22/rsAirwindows/blob/7c0833c058bf9de87a8231546e12b68aeb520816/validation/host/tests/native/idle_stages.rs#L802) extends U073 and I014 to both strips and EQ.

D018 and D019 arose during development. A [closed gate](https://github.com/robhanlon22/rsAirwindows/blob/7c0833c058bf9de87a8231546e12b68aeb520816/plugins/c_strip/src/lib.rs#L167) can silence a live input and a [slow filter](https://github.com/robhanlon22/rsAirwindows/blob/7c0833c058bf9de87a8231546e12b68aeb520816/plugins/c_strip2/src/lib.rs#L122) can keep playing after a note ends. Even after the detector input falls silent, [stored level](https://github.com/robhanlon22/rsAirwindows/blob/7c0833c058bf9de87a8231546e12b68aeb520816/dsp/src/linked/butter.rs#L160) can still require gain reduction.

### Aura automation after PR #95

U049 also covers Aura. [Changing the filter](https://github.com/robhanlon22/rsAirwindows/blob/6d87013e5091dbc907af7d62ab9451c0afb44b6e/plugins/LinuxVST/src/Aura/AuraProc.cpp#L24-L30) kept the velocity and all previous corrections at full strength under the new tuning. Switching either control could amplify the filter’s own residual signal during silence. The [offline test](https://github.com/robhanlon22/rsAirwindows/blob/2e2d5580d03b0009c689f93368870661b642d260/validation/host/tests/recovery.rs#L204) exercises both controls in AU and VST3 and the [processor test](https://github.com/robhanlon22/rsAirwindows/blob/2e2d5580d03b0009c689f93368870661b642d260/plugins/aura/src/lib.rs#L92) checks the state even when the output is fully dry.

U142 also occurs at a fixed setting. At maximum Voicing and full dry, the [ten equal taps](https://github.com/robhanlon22/rsAirwindows/blob/6d87013e5091dbc907af7d62ab9451c0afb44b6e/plugins/LinuxVST/src/Aura/AuraProc.cpp#L90-L127) cancel an alternating sequence. The velocity then changes sign at every sample without losing level. The [dry endpoint test](https://github.com/robhanlon22/rsAirwindows/blob/2e2d5580d03b0009c689f93368870661b642d260/plugins/aura/src/lib.rs#L128) checks that a previous note cannot reappear after a pause and that the channel still playing is untouched.

## Resolved attributions

The [first audit](https://github.com/robhanlon22/rsAirwindows/blob/ea21ecc8df913b543c0e2018081ffe1bb6dd475d/validation/provenance.csv) reserved five X IDs. [PR #83](https://github.com/robhanlon22/rsAirwindows/pull/83) replaced those rows with five distinct findings and linked two overlapping reports to existing IDs. That investigation covered changes through PR #79.

| Original ID | Ledger IDs | Evidence |
| --- | --- | --- |
| X001 | D013, D014 | The two delay controls used different conversions. See the examples below. |
| X002 | U118, U131 | [Thunder](https://github.com/robhanlon22/rsAirwindows/blob/6d87013e5091dbc907af7d62ab9451c0afb44b6e/plugins/LinuxVST/src/Thunder/ThunderProc.cpp#L63-L64) shares the cubic feedback defect in U118. [Galactic2](https://github.com/robhanlon22/rsAirwindows/blob/6d87013e5091dbc907af7d62ab9451c0afb44b6e/plugins/LinuxVST/src/Galactic2/Galactic2Proc.cpp#L86-L104) clamps gain before a fourth-power update, then uses the updated value to set the filter weight. Only Galactic2 adds a family. |
| X003 | U132 | [FatEQ](https://github.com/robhanlon22/rsAirwindows/blob/6d87013e5091dbc907af7d62ab9451c0afb44b6e/plugins/LinuxVST/src/FatEQ/FatEQProc.cpp#L79-L107) uses the full input in the cut polynomial even after limiting its other factor. Evaluating the original first-frame equations at 44.1 kHz with all four bands at full cut and an input of 256 overflows the fourth stage. This is an extreme overload case. |
| X004 | U050 | The startup report matches the existing zero divisor. [ConsoleX3](https://github.com/robhanlon22/rsAirwindows/blob/6d87013e5091dbc907af7d62ab9451c0afb44b6e/plugins/LinuxVST/src/ConsoleX3/ConsoleX3Proc.cpp#L54-L58) reads a [zero-initialized threshold](https://github.com/robhanlon22/rsAirwindows/blob/6d87013e5091dbc907af7d62ab9451c0afb44b6e/plugins/LinuxVST/src/ConsoleX3/ConsoleX3.cpp#L42) and [divides by it](https://github.com/robhanlon22/rsAirwindows/blob/6d87013e5091dbc907af7d62ab9451c0afb44b6e/plugins/LinuxVST/src/ConsoleX3/ConsoleX3Proc.cpp#L238-L247). [ConsoleX3Mono](https://github.com/robhanlon22/rsAirwindows/blob/6d87013e5091dbc907af7d62ab9451c0afb44b6e/plugins/MacAU/ConsoleX3Mono/ConsoleX3Mono.cpp#L545-L546) uses the same calculation. |
| X005 | U133 | [DeRez5](https://github.com/robhanlon22/rsAirwindows/blob/6d87013e5091dbc907af7d62ab9451c0afb44b6e/plugins/LinuxVST/src/DeRez5/DeRez5Proc.cpp#L93-L104) updates its step only after a capture. Clearing old audio (U073) still leaves the previous interval in force. The [timing regression test](https://github.com/robhanlon22/rsAirwindows/blob/575dc64254a02e88883cf6e6679666ccd2c7d023/validation/host/tests/native/de_rez.rs#L74-L105) checks the first capture after 2,048 bypassed frames. |

### Delay control conversions

The early Rust port used the [original SampleDelay display](https://github.com/robhanlon22/rsAirwindows/blob/6d87013e5091dbc907af7d62ab9451c0afb44b6e/plugins/LinuxVST/src/SampleDelay/SampleDelay.cpp#L114-L115) to convert text back to a control position. Inverting a floored scale selected the midpoint of the zero bin, equivalent to 0.5 ms on the coarse control. No bin represented 12.5 ms.

SampleUndelay rounded a normalized 0.005 stored as Float32 after multiplying by 100. The display used the double-precision product, about 0.499999989, and showed 0. Playback converted the product to Float32 first, giving 0.5 and rounding to 1 sample.

Both issues were found in a pre-merge snapshot. The [merged tests](https://github.com/robhanlon22/rsAirwindows/blob/f9be3b76c67ad523f55744498fae40e87ee0fefb/dsp/tests/display.rs#L76-L85) preserve the corrected behavior. The original failure cases were checked against the earlier conversion logic.
