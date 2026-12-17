# Fix provenance through PR #79

[Browse the 212 records](provenance.csv) or download the CSV to filter by effect, origin or area.

This snapshot covers the port from [the original C++ tree](https://github.com/robhanlon22/rsAirwindows/tree/6d87013e5091dbc907af7d62ab9451c0afb44b6e) through [PR #79](https://github.com/robhanlon22/rsAirwindows/pull/79). It includes mistakes caught before merge. The counts describe the audit, so they cannot tell us how many defects reached users.

| Origin | Records | What the audit found |
| --- | ---: | --- |
| Upstream (U) | 133 | The failure mechanism appears in the inherited algorithm or implementation. |
| Port (P) | 51 | Fork-specific issues in shared APIs, native adapters, builds and checks. |
| Port · development (D) | 14 | Intermediate revisions introduced nine processor errors, two control conversion errors, one host error and two tooling errors. |
| Intentional (I) | 14 | Selected changes to sound, timing, identity or compatibility. |
| Unresolved (X) | 0 | The five original questions are [resolved below](#resolved-attributions). |

The audit attributes 198 defect families. The 65 port findings span 9 processor rewrites, 11 shared API issues, 27 host integration issues and 18 build or validation issues. The upstream and fork counts cover different kinds of work.

## How to read a record

Each ID groups one mechanism across effects. For example, twelve reverbs advanced the same right-channel delay twice. That counts once. Using the wrong accumulator on the right channel is a separate defect, even in a reverb affected by both. The effects column gives examples where a family is large.

- **PR and Commits** identify the change or the surrounding work. Multiple entries follow the same order. A squash can hide the failing intermediate version. For the initial port, see the [original release notes](https://github.com/robhanlon22/rsAirwindows/blob/f9be3b76c67ad523f55744498fae40e87ee0fefb/CHANGELOG.md).
- **Corrections and Audit** pair one-based row numbers with permanent links to the [C++ correction table at PR #79](https://github.com/robhanlon22/rsAirwindows/blob/617846d469e38c6c4db86421f19870d872e92956/validation/README.md#L103-L232). A row may cover multiple defects. Several rows may describe one defect.
- **Original** links to representative files at the C++ baseline. The reference uses Linux VST processing where available and Mac AU for [27 additional effects](au-only.txt).
- **Evidence** distinguishes corrected references, source and history, development notes and design decisions. For development findings, the linked merge may preserve only the corrected code.

Of the 133 upstream findings, 108 map to a C++ correction. The remaining 25 rely on original source and historical records. A corrected reference documents a difference but cannot by itself prove an original binary failed. This review did not rerun the audio tests. Some judgments depend on the expected range of input levels or automation. See [how to compare with unmodified upstream](README.md#auditing-behavior-changes).

Keep these IDs stable when citing this snapshot. If a later investigation changes an attribution, record the supporting revision and explain the change.

## Resolved attributions

The [first audit](https://github.com/robhanlon22/rsAirwindows/blob/ea21ecc8df913b543c0e2018081ffe1bb6dd475d/validation/provenance.csv) reserved five X IDs. This revision replaces those rows with five distinct findings and links two overlapping reports to existing IDs. The scope still ends at PR #79.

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
