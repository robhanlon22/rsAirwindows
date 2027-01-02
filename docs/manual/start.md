# Individual plug-ins

Each upstream Airwindows effect is a separate plug-in. CLAP, VST3 and AUv2 are packaged individually; AUv3, LV2 and Rack package the catalog.

<h2 id="choose">Effect selection</h2>

Select an effect from the [directory](https://robhanlon22.github.io/rsAirwindows/). Each reference page has its own build command, controls, and operating notes. Check the reference for any offline-only restrictions.

<!-- downloads -->

```sh
cargo xtask package all
```

The output is in `dist/`. Replace `all` with `clap`, `vst3`, or `au` for a single format. This command builds the full catalog. For a single effect or a saved selection, use the command from the directory.

<h2 id="install">Install a plug-in</h2>

Copy the complete plug-in bundle from `dist/<format>/` (or `dist/i686/<format>/` for a 32-bit x86 host) to the appropriate directory:

<!-- folders -->

To install all the effects at once as Audio Units, use the [AUv3 app](#auv3).

<!-- /folders -->

For LV2, follow the [Linux bundle instructions](#lv2).

<h2 id="check">Host behavior</h2>

Rescan for plug-ins after installation. Most VST3 effects report an indefinite tail; set an explicit export end time.

<h2 id="more">Build more effects</h2>

Bookmark plug-ins in the
[directory](https://robhanlon22.github.io/rsAirwindows/) and open
[Saved](https://robhanlon22.github.io/rsAirwindows/?category=saved) to copy a
build command for that selection. The LV2, AUv3, and Rack packages each
include the whole catalog.

<!-- i686 -->

```sh
cargo xtask package all --i686
```

<h3 id="lv2">All effects as LV2 on Linux</h3>

One bundle gives you 565 separate effects. The console editors use X11 and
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

On macOS 14 or later, one app provides 565 separately selectable Audio Units.
Choose AUv3 if your host supports app extensions. To install just a few Audio
Units, build individual AUv2 components with
the AUv2 packaging command for your selection.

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
