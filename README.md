# rsAirwindows

rsAirwindows is a collection of 565 audio effects for recording and
mixing music. It includes equalizers, compressors, reverbs, tape effects,
and mixing consoles. Each effect appears under its own name in your
recording software’s plug-in list.

You can put a tape echo before a reverb, swap their order, and automate
each effect separately. Most use your recording software’s controls.
[Thirteen consoles](editor/README.md) have their own resizable editors.
To switch effects in one window, see
[Consolidated](https://github.com/robhanlon22/rsAirwindowsConsolidated).

This is an experimental, independent Rust port of Chris Johnson’s
[Airwindows](https://github.com/airwindows/airwindows/tree/2b01569fde968f0ff7cd6c8caa0cbb5bea7eff89).
It includes all 565 effects in that macOS catalog.
[Support Chris on Patreon](https://www.patreon.com/airwindows).

**Upgrading an existing session?** rsClipOnly3Mod, rsMadoggy, and rsSlew4Mod
have moved to [rsAirwindowsPlus](https://github.com/robhanlon22/rsAirwindowsPlus).
[Check your plug-in format](PORTING.md#fork-variants) before replacing a bundle.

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

| Platform | Build tools | Desktop plug-ins |
| --- | --- | --- |
| macOS | [Xcode Command Line Tools](https://developer.apple.com/documentation/xcode/installing-the-command-line-tools/) | CLAP, VST3, AUv2, AUv3 (14 or later) |
| Windows | Visual Studio Build Tools with **Desktop development with C++** and the Windows SDK | CLAP, VST3 |
| Linux | C compiler and [Linux build dependencies](CONTRIBUTING.md#linux-build-dependencies) | CLAP, VST3, LV2 |

From the folder containing `Cargo.toml`, build
[TapeDelay2](https://robhanlon22.github.io/rsAirwindows/plugins/tapedelay2/)
as CLAP and VST3, plus AUv2 on macOS.

```sh
cargo xtask package all rsTapeDelay2
```

Keep the effect name in the command. Omitting it builds all 565 effects
in each format. To build a selection, bookmark effects in the
[directory](https://robhanlon22.github.io/rsAirwindows/)
and copy the command from [Saved](https://robhanlon22.github.io/rsAirwindows/?category=saved).

## Install a plug-in

Quit your recording software. Copy the whole plug-in from `dist/` to the
folder for its format in [INSTALL.txt](INSTALL.txt). Reopen the program,
rescan, and look for **rsTapeDelay2** under **rsAirwindows**. You can
install it alongside the original Airwindows plug-in.

For all 565 effects in one package, see [AUv3 on macOS](https://robhanlon22.github.io/rsAirwindows/start/#auv3)
or [LV2 on Linux](https://robhanlon22.github.io/rsAirwindows/start/#lv2). Each effect still has its own entry.
See [build commands](CONTRIBUTING.md#build-a-format) for individual formats.

For a **32-bit x86 host** on Windows or Linux, use the
[i686 build](CONTRIBUTING.md#32-bit-hosts). Match the host’s architecture,
regardless of the audio sample format.

For [VCV Rack 2](https://robhanlon22.github.io/rsAirwindows/rack/)
on Apple silicon or x86-64 Linux, [build the Rack package](rack/README.md)
separately.

## Verify and contribute

The [Rust library](processors/README.md) runs the same processors without
a plug-in host. See the [porting notes](PORTING.md) for timing and
control ranges. The [validation record](VALIDATION.md) covers the C++
comparisons. The [unmodified source tests](validation/README.md#compare-intentional-behavior-with-unmodified-upstream)
check specific timing and control responses against the originals.
See [Contributing](CONTRIBUTING.md) for host tests and
[bug reports](https://github.com/robhanlon22/rsAirwindows/issues).

[rsMeter](https://github.com/robhanlon22/rsMeter) shows how effects change
peaks and attacks.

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
