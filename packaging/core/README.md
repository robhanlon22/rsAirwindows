# airwindows-packaging

The `airwindows-packaging` crate turns compiled binaries into plug-ins
and archives. It selects the target, lays out VST3 bundles, writes
and signs macOS bundles, and checks the archive contents. Each project
supplies its binaries, identifiers, version, notices, and staging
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

Each app supplies its own [drawing](../src/bundle/icon.rs) and dark tile
color through [`macos::Icon`](src/macos/icon.rs). Draw on a 64-unit square.
The square and stacked marks use the same top face and half-size opening.
The suite’s square appears here in both modes.

![Light square](../icon-light.png) ![Dark square](../icon-dark.png)

All builds include standard and Retina icons compiled with `iconutil`.
With Xcode 26 or later selected, the packager also compiles an
[Icon Composer](https://developer.apple.com/icon-composer/) catalog
with `actool` before signing. On macOS 26 or later, this lets the Dock
use the light or dark background chosen in System Settings. If Xcode
reports missing components, finish its first-launch setup.

[`archive::desktop`](src/archive.rs) checks that `INSTALL.txt` starts
with the product name and build number and checks the architecture of
each required binary. Windows and Linux archives include only the files
for the requested architecture. A 32-bit x86 build contains plug-ins
without a standalone app. Linux includes LV2, with `presets.ttl` only
when requested. [VCV Rack 2](src/rack.rs) uses a separate `.vcvplugin`
package.

Run `cargo test --locked -p airwindows-packaging --all-features` to check
layout and archive handling. On macOS the tests also unpack each icon
size and check the available appearances. Run
`cargo test --locked -p airwindows-package the_opening_meets_the_center_seam`
to check the suite artwork’s bounds and center seam.
The original app packaging, entitlements layout and desktop
inventory adapt [rsMeter](https://github.com/robhanlon22/rsMeter/tree/47fbe0b/xtask)
under its [MIT license](LICENSE).
