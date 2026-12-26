# Get started

Build
[rsPurestGain](https://robhanlon22.github.io/rsAirwindows/plugins/purestgain/),
put it on a track, and check a 6 dB level change. Already set up? Try the
[listening tests](https://robhanlon22.github.io/rsAirwindows/start/#listen) or [mix through Console8](https://robhanlon22.github.io/rsAirwindows/start/#console).

<!-- downloads -->

Keep the effect name in the command. Without it, you’ll build all 568 effects
in each selected format. `all` builds CLAP and VST3, plus AUv2 on macOS. For
one format, use `clap`, `vst3`, or `au`.

<h2 id="install">Install a plug-in</h2>

Quit your audio host. Copy `dist/clap/rsPurestGain.clap`,
`dist/vst3/rsPurestGain.vst3`, or `dist/au/rsPurestGain.component` to the
matching folder. Create the folder if needed. Copy the whole bundle. For a
[32-bit x86 host](https://robhanlon22.github.io/rsAirwindows/start/#i686), build the i686 version first.

<!-- folders -->

To install all the effects at once as Audio Units, use the [AUv3 app](#auv3).

<!-- /folders -->

For LV2, follow the [Linux bundle instructions](#lv2).

<h2 id="check">Check the level</h2>

1. Reopen your host and rescan. Search for **rsPurestGain** under
   **rsAirwindows**. Its plug-in ID lets you use it alongside the original.
2. Play a steady signal at 44.1–192 kHz. In your host’s controls, leave **Slow
   Fade** at 100% and set **Gain** to −6 dB.
3. Toggle bypass and watch the meter after the plug-in. With the effect on,
   the level should settle 6 dB below the bypassed signal.

Most effects report an infinite tail in VST3. If your host waits for the tail
to finish, set an explicit end time when exporting.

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
rescan. For a [32-bit x86 host](https://robhanlon22.github.io/rsAirwindows/start/#i686), add `--i686` to the command and use
the bundle in `dist/i686/lv2/`.

<h3 id="auv3">All effects as AUv3 on macOS</h3>

On macOS 14 or later, one app provides 568 separately selectable Audio Units.
Choose AUv3 if your host supports app extensions. To install just a few Audio
Units, build individual AUv2 components with `cargo xtask package au
rsPurestGain`.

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
