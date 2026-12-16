# Fix provenance through PR #79

[Browse the 212 records](provenance.csv) or download the CSV to filter by effect, origin or area.

This snapshot covers the port from [the original C++ tree](https://github.com/robhanlon22/rsAirwindows/tree/6d87013e5091dbc907af7d62ab9451c0afb44b6e) through [PR #79](https://github.com/robhanlon22/rsAirwindows/pull/79). It includes mistakes caught before merge. The counts describe the audit, so they cannot tell us how many defects reached users.

| Origin | Records | What the audit found |
| --- | ---: | --- |
| Upstream (U) | 130 | The failure mechanism appears in the inherited algorithm or implementation. |
| Port (P) | 51 | Fork-specific issues in shared APIs, native adapters, builds and checks. |
| Port · development (D) | 12 | Additional mistakes found in intermediate revisions, including nine processor rewrites. |
| Intentional (I) | 14 | Selected changes to sound, timing, identity or compatibility. |
| Unresolved (X) | 5 | Evidence was insufficient to assign an origin. Some may overlap another record. |

The audit attributes 193 defect families. The 63 port findings span 9 processor rewrites, 9 shared API issues, 27 host integration issues and 18 build or validation issues. The upstream and fork counts cover different kinds of work.

## How to read a record

Each ID groups one mechanism across effects. For example, twelve reverbs advanced the same right-channel delay twice. That counts once. Using the wrong accumulator on the right channel is a separate defect, even in a reverb affected by both. The effects column gives examples where a family is large.

- **PR and Commits** identify the change or the surrounding work. Multiple entries follow the same order. A squash can hide the failing intermediate version. For the initial port, see the [original release notes](https://github.com/robhanlon22/rsAirwindows/blob/f9be3b76c67ad523f55744498fae40e87ee0fefb/CHANGELOG.md).
- **Corrections and Audit** pair one-based row numbers with permanent links to the [C++ correction table at PR #79](https://github.com/robhanlon22/rsAirwindows/blob/617846d469e38c6c4db86421f19870d872e92956/validation/README.md#L103-L232). A row may cover multiple defects. Several rows may describe one defect.
- **Original** links to representative files at the C++ baseline. The reference uses Linux VST processing where available and Mac AU for [27 additional effects](au-only.txt).
- **Evidence** distinguishes corrected references, source and history, development notes, design decisions and open questions. For development findings, the linked merge may preserve only the corrected code.

Of the 130 upstream findings, 108 map to a C++ correction. The remaining 22 rely on original source and historical records. A corrected reference documents a difference but cannot by itself prove an original binary failed. This review did not rerun the audio tests. Some judgments depend on the expected range of input levels or automation. See [how to compare with unmodified upstream](README.md#auditing-behavior-changes).

Keep these IDs stable when citing this snapshot. If a later investigation changes an attribution, record the supporting revision and explain the change.
