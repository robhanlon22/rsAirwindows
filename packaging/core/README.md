# Shared packaging

The suite stages each format in its own directory and preflights existing
installations before replacement. It uses the shared ZIP writer, portable
VST3 layout and Mac property-list and signing functions. The format-specific
symbol and identity audits stay in the suite packager.

Desktop products supply their own name, release number, full version,
component identifiers, permission text and build paths. Enable `desktop`
to package a macOS app with a nested AUv3. The icon, entitlements layout
and desktop archive inventory adapt [rsMeter](https://github.com/robhanlon22/rsMeter/tree/47fbe0b/xtask)
under its [MIT license](LICENSE). The LV2 inventory is opt-in on Linux.
The Rack module has its own distribution format and stays outside the ZIP.

Package only trusted local builds. The archive writer accepts direct names
relative to a staging directory, rejects symlinks in its inputs and verifies
the new ZIP before replacing the prior one. Every caller supplies its own
executable paths and version. No product depends on another product to build.
