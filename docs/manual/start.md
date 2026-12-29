# Individual plug-ins

rsAirwindows is a collection of audio effects for recording and mixing.
Each effect appears separately in your recording software. Put several
on a track to build a chain, change their order, and automate each one
independently.

If an older session uses rsClipOnly3Mod, rsMadoggy, or rsSlew4Mod,
[check your format](https://github.com/robhanlon22/rsAirwindows/blob/main/PORTING.md#fork-variants)
before upgrading. These three effects have moved to
[rsAirwindowsPlus](https://github.com/robhanlon22/rsAirwindowsPlus).

<h2 id="choose">Choose an effect</h2>

Start with [TapeDelay2](https://robhanlon22.github.io/rsAirwindows/plugins/tapedelay2/).
It can put a quick slap behind a guitar note or leave a long pause before
the echo. If you already have it, [skip to the echo](#check).

To build a different effect, replace `rsTapeDelay2` in the command
below. Find it by sound or control name in the
[directory](https://robhanlon22.github.io/rsAirwindows/). Read its guide
before listening. **DCVoltage** and **DitherFloat** are for offline
measurements only. Choose **Read full entry** for Chris Johnson’s
Airwindopedia article when one is available.

<!-- downloads -->

```sh
cargo xtask package all rsTapeDelay2
```

This builds TapeDelay2 and puts the plug-ins in `dist/`. The word `all`
selects CLAP and VST3, plus AUv2 on macOS. For a single format, replace
`all` with `clap`, `vst3`, or `au`. Keep the name at the end of the command.
Without it, you’ll build all 565 effects in each selected format.

<h2 id="install">Install a plug-in</h2>

1. Choose a format your recording software supports. For a
   [32-bit x86 host](https://robhanlon22.github.io/rsAirwindows/start/#i686),
   build the i686 version first.
2. Quit your recording software.
3. Look in `dist/` for a native build or `dist/i686/` for a 32-bit x86
   build. Open the folder for the format you chose.
4. Copy the whole file or bundle for the effect you built into the
   matching folder below. Create the folder if needed.

For TapeDelay2, copy `clap/rsTapeDelay2.clap` or `vst3/rsTapeDelay2.vst3`.
On macOS you can also choose `au/rsTapeDelay2.component`.
For a different effect, look for its name with the `rs` prefix.

<!-- folders -->

To install all the effects at once as Audio Units, use the [AUv3 app](#auv3).

<!-- /folders -->

For LV2, follow the [Linux bundle instructions](#lv2).

<h2 id="check">Give a guitar note an echo</h2>

Reopen your recording software and rescan for plug-ins. Look for
**rsTapeDelay2** under **rsAirwindows**. You can install it alongside
the original Airwindows version.

1. Insert **rsTapeDelay2** on a guitar track at 44.1–192 kHz. Play one
   short note and leave a gap. At the default settings you hear only
   the echo.
2. Turn down the signal going into the plug-in. Set **Dry/Wet** to 50%.
   The original note and the echo now both play at full level. The first
   repeat comes about 77 milliseconds after the note.
3. Lower **Time** from 100% to 68% and play the note again. The tape
   slows down, so the repeat arrives later, about a third of a second
   after the note.

Leave **Feedback** at zero for a single echo. Raise it gradually to
hear the repeats trail off.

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

```sh
cargo xtask package all --i686 rsTapeDelay2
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
`cargo xtask package au rsTapeDelay2`.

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
