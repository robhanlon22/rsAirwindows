# Individual plug-ins

rsAirwindows is a collection of audio effects for recording and mixing.
Each effect appears separately in your recording software. Put several
on a track to build a chain, change their order, and automate each one
independently.

<h2 id="choose">Choose an effect</h2>

Browse [all 568 effects](https://robhanlon22.github.io/rsAirwindows/)
by sound or control name. Each page explains what to listen for and
lists the controls. Open **Read full entry** for Chris Johnson’s
Airwindopedia article when one is available.

To switch sounds inside one plug-in, use
[Consolidated](https://robhanlon22.github.io/rsAirwindows/consolidated/).
If you already have the plug-ins, try the
[listening tests](https://robhanlon22.github.io/rsAirwindows/start/#listen)
or [mix through Console8](https://robhanlon22.github.io/rsAirwindows/start/#console).

<!-- downloads -->

The command builds [PurestGain](https://robhanlon22.github.io/rsAirwindows/plugins/purestgain/),
a volume control with a separate fade. The word `all` selects CLAP and
VST3, plus AUv2 on macOS. To build one format, replace `all`
with `clap`, `vst3`, or `au`. Keep the effect name to avoid building the
entire catalog.

<h2 id="install">Install a plug-in</h2>

1. Choose a format your recording software supports. For a
   [32-bit x86 host](https://robhanlon22.github.io/rsAirwindows/start/#i686),
   build the i686 version first.
2. Quit your recording software.
3. Look in `dist/` for a native build or `dist/i686/` for a 32-bit x86
   build. Open the folder for the format you chose.
4. Copy the whole file or bundle for the effect you built into the
   matching folder below. Create the folder if needed.

For PurestGain, copy `clap/rsPurestGain.clap` or `vst3/rsPurestGain.vst3`.
On macOS you can also choose `au/rsPurestGain.component`.
For a different effect, look for its name with the `rs` prefix.

<!-- folders -->

To install all the effects at once as Audio Units, use the [AUv3 app](#auv3).

<!-- /folders -->

For LV2, follow the [Linux bundle instructions](#lv2).

<h2 id="check">Check the level</h2>

Reopen your recording software and rescan for plug-ins. Look under
**rsAirwindows** for the effect you built. You can install it alongside
the original Airwindows version.

If you built PurestGain, check it with a level change.

1. Insert **rsPurestGain** on a track. Play a steady signal at 44.1–192 kHz.
2. Leave **Slow Fade** at 100% and set **Gain** to −6 dB.
3. Toggle bypass and watch the meter after the plug-in. With the effect on,
   the level should settle 6 dB below the bypassed signal.

If a VST3 export keeps running after the music stops, set an end time
for the export. Most effects tell the host that sound can continue
indefinitely after the input stops.

<h2 id="more">Build more effects</h2>

Bookmark plug-ins in the
[directory](https://robhanlon22.github.io/rsAirwindows/) and open
[Saved](https://robhanlon22.github.io/rsAirwindows/?category=saved) to copy a
build command for that selection. The LV2, AUv3, and Rack packages each
include the whole catalog.

<!-- i686 -->

<h3 id="lv2">All effects as LV2 on Linux</h3>

One bundle gives you 568 separate effects. The console editors use X11 and
need access to the plug-in instance. You can also use your host’s own
controls.

```sh
cargo xtask package lv2
```

Quit your host and copy the entire `dist/lv2/rsAirwindows.lv2` folder to
`~/.lv2/`. Keep the two `.ttl` files with the library. Reopen your host and
rescan. For a
[32-bit x86 host](https://robhanlon22.github.io/rsAirwindows/start/#i686),
add `--i686` to the command and use the bundle in `dist/i686/lv2/`.

<h3 id="auv3">All effects as AUv3 on macOS</h3>

On macOS 14 or later, one app provides 568 separately selectable Audio Units.
Choose AUv3 if your host supports app extensions. To install just a few Audio
Units, build individual AUv2 components with
`cargo xtask package au rsPurestGain`.

```sh
cargo xtask package auv3
cargo xtask verify auv3
```

Quit your host, copy `dist/auv3/rsAirwindows.app` to Applications, and open it
once. Keep the app there. Restart your host and look for the individual
effects under **rsAirwindows**. AUv2 and AUv3 have separate identities. When a
preset is available, choose the download that matches your plug-in format.

<h3 id="rack">VCV Rack 2</h3>

On Apple silicon or x86-64 Linux, one package adds every effect to the module
browser. The [Rack guide](https://robhanlon22.github.io/rsAirwindows/rack/)
covers the SDK build, installation, CV inputs, and polyphonic routing.

<!-- listening -->
