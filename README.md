# rsAirwindows

rsAirwindows gives you **568 Airwindows effects as individual plug-ins**.
Put **rsPurestGain** on a track to change its level, follow it with
**rsToTape6** for tape saturation, and automate them separately. Each
effect has its own name, controls, and saved state in your host.

You can also [use the processors in Rust](processors/README.md) without a
plug-in host. To browse the same effects inside one plug-in or process a
WAV, use [rsAirwindows Consolidated](https://github.com/robhanlon22/rsAirwindowsConsolidated).
[rsMeter](https://github.com/robhanlon22/rsMeter) shows peaks, slew, and zero crossings.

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

Download `rsAirwindows-N.tar.gz` from the
[latest source release](https://github.com/robhanlon22/rsAirwindows/releases/latest)
and extract it, or clone the repository. `N` is the build number.
A Git checkout or GitHub’s automatic source archive reports build `0`.

Install [rustup](https://rustup.rs/) and the tools for your platform.
[The toolchain file](rust-toolchain.toml) selects Rust 1.101.0.

- **macOS** — [Xcode Command Line Tools](https://developer.apple.com/documentation/xcode/installing-the-command-line-tools/).
  AUv3 requires macOS 14 or later.
- **Windows** — Visual Studio Build Tools with **Desktop development with C++**
  and the Windows SDK.
- **Linux** — a C compiler and the [Linux build dependencies](CONTRIBUTING.md#linux-build-dependencies).

From the folder containing `Cargo.toml`, build one effect.

```sh
cargo xtask package all rsPurestGain
```

The first build fetches the locked dependencies. It writes CLAP and
VST3 plug-ins to `dist/`, plus AUv2 on macOS. Your plug-in folders stay
untouched. Keep the effect name in the command. Omitting it builds
all 568 effects in each selected format.

## Install a plug-in

1. Quit your audio host. Choose a format it supports.
2. Copy `dist/clap/rsPurestGain.clap`, `dist/vst3/rsPurestGain.vst3`,
   or `dist/au/rsPurestGain.component` to the matching folder in
   [INSTALL.txt](INSTALL.txt). Copy the whole bundle.
3. Reopen the host and rescan. Look for **rsPurestGain** under
   **rsAirwindows**. The `rs` prefix and separate plug-in IDs let you
   load the Rust and original versions side by side.

### Try one effect

Play a steady signal through **rsPurestGain** at 44.1–192 kHz.
Leave **Slow Fade** at 100%, set **Gain** to −6 dB, and toggle bypass.
With the effect on, the level should settle 6 dB below the bypassed signal.

Most effects use your host’s controls. [Thirteen consoles](editor/README.md)
also have resizable editors built with [GPUI](https://gpui.rs).
Try a narrow channel strip or widen the window to put related controls
side by side. On ConsoleX3, drag **Display** to blend level, change between
samples and time between zero crossings. Shrink the window further to
leave just the meter.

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
