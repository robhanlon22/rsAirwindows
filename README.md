# rsAirwindows

rsAirwindows is a collection of 568 audio effects for recording and
mixing music. It includes equalizers, compressors, reverbs, tape effects,
and mixing consoles. Each effect appears under its own name in your
recording software’s plug-in list.

Choose the individual plug-ins if you want to build a chain of effects
on a track. You can change their order, automate each one separately,
and save all the settings with your song. If you prefer to try different
effects in one window, [Consolidated](https://github.com/robhanlon22/rsAirwindowsConsolidated)
lets you switch between them in a single plug-in.

This is an experimental, independent Rust port of Chris Johnson’s
[Airwindows](https://github.com/airwindows/airwindows/tree/2b01569fde968f0ff7cd6c8caa0cbb5bea7eff89).
It includes all 565 effects in that macOS catalog and
[three fork variants](#fork-variants).
[Support Chris on Patreon](https://www.patreon.com/airwindows).

[Manual](https://robhanlon22.github.io/rsAirwindows/) ·
[Get started](https://robhanlon22.github.io/rsAirwindows/start/) ·
[Rust API](https://robhanlon22.github.io/rsAirwindows/api/airwindows_processors/) ·
[Changelog](CHANGELOG.md) · [Contributing](CONTRIBUTING.md)

<picture>
  <source media="(prefers-color-scheme: light)" srcset="editor/ConsoleX3-light.png">
  <img alt="ConsoleX3 showing peak and slew above four EQ bands, dynamics, filters, input and fader" src="editor/ConsoleX3.png">
</picture>

## Build

rsAirwindows ships as source code. You can build a single effect to
try it in your recording software. The instructions below use
[PurestGain](https://robhanlon22.github.io/rsAirwindows/plugins/purestgain/),
a volume control with a separate fade.

Download `rsAirwindows-N.tar.gz` from the
[latest source release](https://github.com/robhanlon22/rsAirwindows/releases/latest)
and extract it. `N` is the build number. You can also clone the repository.
A clone or GitHub’s automatic source archive reports build `0`.

Install [rustup](https://rustup.rs/) and the tools for your platform.
[The toolchain file](rust-toolchain.toml) selects Rust 1.101.0.

- **macOS** — [Xcode Command Line Tools](https://developer.apple.com/documentation/xcode/installing-the-command-line-tools/).
  AUv3 requires macOS 14 or later.
- **Windows** — Visual Studio Build Tools with **Desktop development with C++**
  and the Windows SDK.
- **Linux** — a C compiler and the [Linux build dependencies](CONTRIBUTING.md#linux-build-dependencies).

In the folder containing `Cargo.toml`, run the command below. Keep the
effect name at the end. Without it, the command builds all 568 effects
in each selected format.

```sh
cargo xtask package all rsPurestGain
```

Here `all` means CLAP and VST3, plus AUv2 on macOS. These are different
formats for the same plug-in. Cargo downloads the dependencies on the
first build and writes the plug-ins to `dist/`. You choose which to install.

## Install a plug-in

1. Choose a format your recording software supports. Quit the program.
2. Copy `dist/clap/rsPurestGain.clap`, `dist/vst3/rsPurestGain.vst3`,
   or `dist/au/rsPurestGain.component` to the matching folder in
   [INSTALL.txt](INSTALL.txt). Copy the whole bundle.
3. Reopen your recording software and rescan for plug-ins. Look for
   **rsPurestGain** under **rsAirwindows**. The `rs` prefix and separate
   plug-in IDs let you load the Rust and original versions side by side.

### Try one effect

Play a steady signal through **rsPurestGain** at 44.1–192 kHz.
Leave **Slow Fade** at 100%, set **Gain** to −6 dB, and toggle bypass.
With the effect on, the level should settle 6 dB below the bypassed signal.

Most effects use the controls your recording software provides.
[Thirteen consoles](editor/README.md) have their own resizable editors.
Try a narrow channel strip or widen the window to put related controls
side by side. On ConsoleX3, drag **Display** to move between peak level,
the sharpest change between samples, and the time between zero crossings.
Shrink the window further to leave just the meter.

## Build more effects

| Platform | Desktop plug-ins |
| --- | --- |
| macOS | CLAP, VST3, AUv2, and AUv3 (macOS 14 or later) |
| Windows | CLAP and VST3 |
| Linux | CLAP, VST3, and LV2 |

For CLAP, VST3, and AUv2, choose effects in the
[manual](https://robhanlon22.github.io/rsAirwindows/). Bookmark the ones
you want and open **Saved** to copy a build command. To build just one
format, replace `all` with `clap`, `vst3`, or `au`.
See the [build commands](CONTRIBUTING.md#build-a-format) for examples.

### Build for a 32-bit x86 host

On Windows or Linux, use the [i686 build](CONTRIBUTING.md#32-bit-hosts).
Match the host process even when a 64-bit host uses 32-bit samples.

### Install the LV2 catalog

On Linux, run `cargo xtask package lv2`. Copy `dist/lv2/rsAirwindows.lv2`
to `~/.lv2/` and rescan. The bundle contains all 568 effects, each with
its own entry.

### Install the AUv3 catalog

On macOS 14 or later, run `cargo xtask package auv3`. Move
`dist/auv3/rsAirwindows.app` to Applications, open it once, and leave it
there. Rescan Audio Units to find all 568 effects. AUv2 and AUv3 use
different IDs. Choose the preset for the format you loaded.

### Build the Rack modules

For [VCV Rack 2](https://robhanlon22.github.io/rsAirwindows/rack/) on
Apple silicon or x86-64 Linux, [build the Rack package](rack/README.md)
separately. Each effect has its own module and a CV input for each control.

## Fork variants

These have their own entries alongside the originals. Turn down your
monitors before adding drive.

| Plug-in | Based on | What to try |
| --- | --- | --- |
| [rsClipOnly3Mod](plugins/clip_only3_mod/src/lib.rs) | ClipOnly3 | Turn on **Moving Ceiling** to lower the clipping threshold on fast drum hits. |
| [rsMadoggy](plugins/madoggy/src/lib.rs) | Mackity | Raise **Input Trim** and lower **Output Pad** to match levels. Switch **Input Circuit** from **1202** to **Mackity** to compare the bass response. |
| [rsSlew4Mod](plugins/slew4_mod/src/lib.rs) | Slew4 | Try **Slew Reduction** at 50% on hi-hats, then at zero to hear the dry signal with the same delay. |

The **1202** setting approximates the MS1202’s bass response from the
schematic. It hasn’t been measured against hardware. Stop playback before
changing **Oversampling** from its 4× default so your host can update
delay compensation.

## Verify and contribute

You can [use the same effects in a Rust program](processors/README.md)
without a plug-in host. To see what an effect does to peaks and attacks
while you listen, put [rsMeter](https://github.com/robhanlon22/rsMeter)
after it on the track.

Run `cargo xtask verify all rsPurestGain` after the first build to compare
the local plug-ins with the Rust processor. The [porting notes](PORTING.md)
explain sample rates, latency, automation, and saved state. The
[validation record](VALIDATION.md) covers comparisons with the original
C++. See the [contributor guide](CONTRIBUTING.md) for focused tests,
native host checks, and [reporting a bug](https://github.com/robhanlon22/rsAirwindows/issues).

## Credits

Chris Johnson designed the effects and wrote the [Airwindopedia](Airwindopedia.txt)
and [effect summaries](what.txt). Paul Walker brought Airwindows to VCV Rack
and organized the collections used in the manual.

[Airwindows](https://www.airwindows.com/) ·
[YouTube](https://www.youtube.com/user/airwindows) ·
[Bluesky](https://bsky.app/profile/airwindows.com) ·
[GitHub](https://github.com/airwindows) ·
[Bandcamp](https://airwindows.bandcamp.com/)

[MIT license](LICENSE) · [Credits](PORTING.md#code-and-credits) ·
[Dependency notices](THIRD_PARTY.txt)
