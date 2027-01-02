# rsAirwindows

Read CONTRIBUTING.md for builds and tests, PORTING.md for the source map, and the airwindows-sync skill for upstream updates.

Preserve Chris’s weirdness unless there’s a demonstrated problem. Preserve physical calibration where intended, not uniformity for its own sake. Read validation/design-rates.csv and the bug provenance in validation/provenance.csv and validation/PROVENANCE.md before changing DSP.

Keep processing allocation-free and lock-free. Share kernels between plug-ins and direct Rust consumers without pulling in UI or host SDKs. Preserve plug-in identities, parameter order and automation compatibility.

Fix the actual problem. Prefer focused existing tests and compare both sample precisions for DSP changes. Record intentional deviations and why they matter. A full catalog build is expensive; test the affected code, then let CI cover the wider matrix.

Write the manual for people using the plug-ins. Explain the controls and behavior from the source rather than inventing listening exercises or restating the implementation.
