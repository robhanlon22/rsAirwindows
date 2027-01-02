# rsAirwindows for VCV Rack 2

565 VCV Rack 2 modules, one per effect. CV input and depth for every parameter; up to 16 stereo voices. [Routing, CV and timing reference](https://robhanlon22.github.io/rsAirwindows/rack/). [Consolidated for Rack](https://robhanlon22.github.io/rsAirwindows/consolidated/rack/) provides a single selectable module.

## Build

Get the [rsAirwindows source and build tools](https://github.com/robhanlon22/rsAirwindows#build)
and the [Rack SDK and dependencies](https://github.com/robhanlon22/rsAirwindows/blob/main/CONTRIBUTING.md#vcv-rack-2).
Run these commands from the workspace root. Adjust the first line to
point to the unpacked Rack 2 SDK folder containing `plugin.mk`.

```sh
export RACK_DIR="$HOME/Rack-SDK"
cargo xtask package rack
cargo xtask verify rack
```

The package is `dist/rsAirwindows-2.N.0-PLATFORM.vcvplugin`. Rack reserves
major version 2. `N` is the suite’s build number, and `PLATFORM` matches
the table below. Verification loads the staged modules with the SDK and
leaves your Rack user folder alone.

## Install the module

In Rack, choose **Help → Open user folder**, then quit Rack. Copy the
complete file from `dist/` into the matching folder below. Rack unpacks
it when you relaunch.

| Platform | File ending | Folder inside the Rack user folder |
| --- | --- | --- |
| Apple silicon | `-mac-arm64.vcvplugin` | `plugins-mac-arm64/` |
| x86-64 Linux | `-lin-x64.vcvplugin` | `plugins-lin-x64/` |

Chris Johnson wrote the Airwindows processors. Routing and CV handling
draw on Paul Walker’s Airwindows Consolidated for Rack. See the
[dependency notices](../THIRD_PARTY.txt) for licenses and sources.
