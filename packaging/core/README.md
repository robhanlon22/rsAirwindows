# airwindows-packaging

The rsAirwindows projects share target selection, VST3 bundle paths,
macOS property lists and signing, and archive checks. Each project
supplies its own binaries, identifiers, version, notices, and staging
directory. You can [build any format](../../CONTRIBUTING.md#build-a-format)
without checking out another product.

## Package a selection

The [suite packager](../src/) stages each format separately. It checks
the existing output before replacing files, audits exports and identities,
then passes the chosen format and its documents to
[`archive::write`](src/archive.rs). Staging leaves the host’s plug-in
folders untouched.

Pass only direct child names of the staging directory and mark the
executable paths relative to that directory. The writer visits each
selected directory in sorted order. It rejects symlinks and special files
and reads every member of the temporary ZIP back to check its CRC before
replacing an existing archive. Use trusted local builds as inputs.

## Package a desktop product

Consolidated and Meter supply the product name, build number, full version,
component IDs, permission text, and build paths. The `desktop` feature
adds macOS app packaging with an embedded AUv3 extension.

Choose the Dock icon in `macos::App` or `macos::Desktop` with
[`macos::Icon`](src/macos/icon.rs). The suite uses `Square`,
Consolidated uses `Stack`, and Meter uses `Ring`. During packaging,
`iconutil` compiles the standard and Retina artwork before the app is signed.

![The blue square, plum stack and green ring at 128, 32 and 16 pixels](icons.png)

[`archive::desktop`](src/archive.rs) checks that `INSTALL.txt` starts
with the product name and build number and checks the architecture of
each required binary. Windows and Linux archives include only the files
for the requested architecture. A 32-bit x86 build contains plug-ins
without a standalone app. Linux includes LV2, with `presets.ttl` only
when requested. [VCV Rack 2](src/rack.rs) uses a separate `.vcvplugin`
package.

Run `cargo test --locked -p airwindows-packaging --all-features` to check
layout and archive handling. On macOS the tests also unpack each icon
and check every size. The original app packaging, entitlements layout and desktop
inventory adapt [rsMeter](https://github.com/robhanlon22/rsMeter/tree/47fbe0b/xtask)
under its [MIT license](LICENSE).
