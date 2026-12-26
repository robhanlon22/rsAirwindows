# rsAirwindows for Rack 2

The [Rack guide](https://robhanlon22.github.io/rsAirwindows/rack/) covers installation,
modulation, polyphony and MixMaster routing. Search for **rsAirwindows** in
the module browser. Each effect has its own module and patch identity.

## Try rsPurestGain

1. Set Rack's sample rate between 44.1 and 192 kHz. Turn down the monitors.
   The module treats 5 V as digital full scale.
2. Patch a mono signal to the left input. Connect both outputs to the mixer.
   The left input feeds both channels until you patch the right input.
3. Turn Gain to change the level. Patch a slow bipolar LFO into its blue
   CV jack. Raise the adjacent depth knob a little to hear the modulation.

The right-click menu selects routing and block size. Four samples add three
samples of buffering. The processor can have its own delay as well.

## Build and verify

Use a matching Rack 2 SDK on macOS arm64 or Linux x64. From the repository
root, set `RACK_DIR` to the SDK folder that contains `plugin.mk`.

```sh
export RACK_DIR=/path/to/Rack-SDK
cargo xtask package rack
cargo xtask verify rack
```

The local package is `dist/rsAirwindows-2.N.0-PLATFORM.vcvplugin`. The
SDK reserves major version 2, so N is the suite's build number.
The SDK test host loads the staged module directly.

Chris Johnson wrote the original Airwindows processors. The routing and
CV handling draw on Paul Walker's Airwindows Consolidated for Rack.
See [the notices](../THIRD_PARTY.txt) for licenses and source links.
