# rsAirwindows for VCV Rack 2

The rsAirwindows package adds 568 separate audio effects to the Rack 2
module browser. Every effect parameter has a knob, a depth control,
and a control voltage (CV) input. To switch effects inside one module,
use [Consolidated for Rack](https://robhanlon22.github.io/rsAirwindows/consolidated/rack/).
Panels follow Rack’s light or dark panel preference.

## Install the module

Use the complete `.vcvplugin` file from [your local build](#build).
In Rack, choose **Help → Open user folder**, then quit Rack. Copy the
file into the matching folder and relaunch Rack. Rack unpacks it for you.

| Platform | File ending | Folder inside the Rack user folder |
| --- | --- | --- |
| Apple silicon | `-mac-arm64.vcvplugin` | `plugins-mac-arm64/` |
| x86-64 Linux | `-lin-x64.vcvplugin` | `plugins-lin-x64/` |

## Modulate a gain control

1. Set Rack to 44.1–192 kHz. Turn down your monitors. The module treats
   ±5 V as digital full scale.
2. Add **rsAirwindows → rsPurestGain**. Patch a mono source to **L IN**
   and both outputs to a mixer. The left input feeds both sides until
   you patch **R IN**.
3. Leave **Slow Fade** fully clockwise. Turn **Gain** left to reduce the
   level, then bring it back to the center.
4. Patch a slow bipolar LFO into the CV jack next to **Gain**. Turn the
   depth knob slightly clockwise. The level should rise and fall.
   Move left of center to reverse the modulation.

Right-click the panel for **Routing** and **Block size**. A four-frame
block adds three samples of delay, plus the effect’s own latency.
The [Rack guide](https://robhanlon22.github.io/rsAirwindows/rack/)
covers larger blocks, the six routing modes, polyphonic CV, and MixMaster.

## Build

Start in the [rsAirwindows source folder](https://github.com/robhanlon22/rsAirwindows#build).
Follow the [Rack build requirements](https://github.com/robhanlon22/rsAirwindows/blob/main/CONTRIBUTING.md#vcv-rack-2).
Set `RACK_DIR` to the unpacked Rack 2 SDK directory containing `plugin.mk`,
then run both commands from the workspace root.

```sh
cargo xtask package rack
cargo xtask verify rack
```

The local package is `dist/rsAirwindows-2.N.0-PLATFORM.vcvplugin`.
Rack reserves major version 2. `N` is the suite’s build number, and
`PLATFORM` matches the table above. Verification loads the staged module
with the SDK and leaves your Rack user folder alone.

Chris Johnson wrote the Airwindows processors. Routing and CV handling
draw on Paul Walker’s Airwindows Consolidated for Rack. See the
[dependency notices](../THIRD_PARTY.txt)
for licenses and sources.
