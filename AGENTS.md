# rsAirwindows

Read CONTRIBUTING.md for architecture, conventions and validation.

- Preserve the sound and character of the original Airwindows processors,
  including intentional quirks.
- Preserve physical calibration across sample rates. Check each processor's
  reference rate in validation/design-rates.csv.
- Keep audio processing allocation-free and lock-free.
- Preserve plug-in identities, parameter ordering and automation compatibility.
- Share DSP kernels between native plug-ins and direct Rust consumers.
  Keep UI and plug-in SDK dependencies out of direct consumers.
- Measure DSP changes in both precisions. Document intentional differences
  in validation/PROVENANCE.md.
- Use the airwindows-sync skill for upstream ports and backports.
- Prefer targeted builds and tests during development. A full catalog
  build produces thousands of binaries.
